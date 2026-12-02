use std::sync::Arc;
use std::time::Duration;

use laravel::cache;
use laravel::http::Method;
use laravel::http::client::{self, Attachment, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;
use tokio::time::Instant;

use crate::config::BexioConfig;
use crate::error::{ApiError, Error, Result};

/// A file to upload.
#[derive(Debug, Clone)]
pub struct Upload {
    /// The file's name, with its extension, which tells bexio what kind of file it is.
    pub name: String,
    /// The file's contents.
    pub contents: Vec<u8>,
}

impl Upload {
    /// A file with a name and its contents.
    pub fn new(name: impl Into<String>, contents: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            contents: contents.into(),
        }
    }
}

/// What bexio answers with when there is nothing to tell but whether it worked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Success {
    /// Whether it worked.
    #[serde(default, deserialize_with = "crate::lenient::boolean")]
    pub success: Option<bool>,
}

/// What a request carries.
pub(crate) enum Payload<'a> {
    None,
    Json(Value),
    File(&'a str, &'a Upload),
}

/// A connection to bexio in the name of one company.
///
/// Every part of the API is a method away: [`Bexio::contacts`], [`Bexio::invoices`],
/// [`Bexio::projects`], and so on. Cloning is cheap, and clones share the rate limit.
#[derive(Clone)]
pub struct Bexio(Arc<Inner>, Freshness);

/// Whether what was read before may be answered with.
#[derive(Clone, Copy, PartialEq)]
enum Freshness {
    Kept,
    Fresh,
}

struct Inner {
    token: String,
    url: String,
    language: Option<String>,
    timeout: Duration,
    max_wait: Duration,
    /// How long what was read is kept, and in which store.
    kept_for: Duration,
    store: Option<String>,
    /// Tells this company's kept answers from another's, without the token itself.
    company: String,
    /// When the next request may be sent. bexio counts requests per company and minute, and
    /// bans clients that keep asking after it said to stop.
    resume_at: Mutex<Instant>,
}

impl std::fmt::Debug for Bexio {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the token: a debug print ends up in a log.
        formatter
            .debug_struct("Bexio")
            .field("url", &self.0.url)
            .finish_non_exhaustive()
    }
}

impl Bexio {
    /// A connection with an access token: a personal access token, or the one a person's OAuth
    /// flow gave you. The rest comes from the configuration.
    pub fn with_token(token: impl Into<String>) -> Self {
        let config = laravel::config::config();

        Self::configured(token, config.section::<BexioConfig>())
    }

    pub(crate) fn configured(token: impl Into<String>, config: &BexioConfig) -> Self {
        let token = token.into();

        Self(
            Arc::new(Inner {
                company: fingerprint(&token),
                kept_for: Duration::from_secs(config.cache_seconds),
                store: config
                    .cache_store
                    .clone()
                    .filter(|store| !store.trim().is_empty()),
                token,
                url: config.url.trim_end_matches('/').to_owned(),
                language: config
                    .language
                    .clone()
                    .filter(|language| !language.trim().is_empty()),
                timeout: Duration::from_secs(config.timeout_seconds.max(1)),
                max_wait: Duration::from_secs(config.max_wait_seconds),
                resume_at: Mutex::new(Instant::now()),
            }),
            Freshness::Kept,
        )
    }

    /// The same connection, but one that always asks bexio, whatever `BEXIO_CACHE_SECONDS`
    /// says. For where an answer from a minute ago won't do, such as before booking a payment.
    pub fn fresh(&self) -> Self {
        Self(Arc::clone(&self.0), Freshness::Fresh)
    }

    /// Sends a `GET` request and reads the answer as any type, such as a
    /// [`serde_json::Value`]. For what the typed methods don't cover yet.
    pub async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(String, String)],
    ) -> Result<T> {
        self.json(Method::GET, path, query, Payload::None).await
    }

    /// Sends a `POST` request with a JSON body.
    pub async fn post<T: DeserializeOwned>(&self, path: &str, body: &impl Serialize) -> Result<T> {
        self.json(Method::POST, path, &[], body_of(body)?).await
    }

    /// Sends a `PUT` request with a JSON body.
    pub async fn put<T: DeserializeOwned>(&self, path: &str, body: &impl Serialize) -> Result<T> {
        self.json(Method::PUT, path, &[], body_of(body)?).await
    }

    /// Sends a `PATCH` request with a JSON body.
    pub async fn patch<T: DeserializeOwned>(&self, path: &str, body: &impl Serialize) -> Result<T> {
        self.json(Method::PATCH, path, &[], body_of(body)?).await
    }

    /// Sends a `DELETE` request.
    pub async fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.json(Method::DELETE, path, &[], Payload::None).await
    }

    /// Sends a request with any method and an optional JSON body.
    pub(crate) async fn send_json<T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        body: &Value,
    ) -> Result<T> {
        let method = Method::from_bytes(method.as_bytes())
            .map_err(|_| Error::Setup(format!("`{method}` isn't an HTTP method.")))?;
        let payload = match body {
            Value::Null => Payload::None,
            body => Payload::Json(body.clone()),
        };

        self.json(method, path, &[], payload).await
    }

    /// Sends a request and reads the JSON it answers with.
    pub(crate) async fn json<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        payload: Payload<'_>,
    ) -> Result<T> {
        let request = format!("{method} {path}");
        let decode = |body: &[u8]| {
            serde_json::from_slice(body).map_err(|source| Error::Decode {
                request: request.clone(),
                source,
            })
        };
        let reads = method == Method::GET;
        let key = match reads && !self.0.kept_for.is_zero() {
            true => Some(self.key(path, query).await),
            false => None,
        };

        if let (Some(key), Freshness::Kept) = (&key, self.1)
            && let Some(kept) = self.kept(key).await
        {
            return decode(kept.as_bytes());
        }

        let answer = self.send(method, path, query, payload).await?;
        // An answer without a body, as a deletion may give, reads as `null`.
        let body = if answer.bytes().is_empty() {
            b"null".as_slice()
        } else {
            answer.bytes()
        };
        let decoded = decode(body)?;

        match key {
            Some(key) => {
                self.keep(&key, &String::from_utf8_lossy(body), self.0.kept_for)
                    .await
            }
            // Something changed, so nothing that was read before is known to be true anymore.
            None if !reads && !self.0.kept_for.is_zero() => self.forget_everything().await,
            None => {}
        }

        Ok(decoded)
    }

    /// The key an answer is kept under. It carries a generation that moves on with every
    /// change, which is how everything kept is discarded at once.
    async fn key(&self, path: &str, query: &[(String, String)]) -> String {
        let generation = self.kept(&self.generation_key()).await.unwrap_or_default();
        let asked = format!("{path}?{query:?}|{:?}", self.0.language);

        format!(
            "bexio:{}:{generation}:{}",
            self.0.company,
            fingerprint(&asked)
        )
    }

    fn generation_key(&self) -> String {
        format!("bexio:{}:generation", self.0.company)
    }

    async fn forget_everything(&self) {
        let generation = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|since| since.as_nanos())
            .unwrap_or_default();

        // The generation has to outlive the answers it discards.
        self.keep(
            &self.generation_key(),
            &generation.to_string(),
            self.0.kept_for * 2,
        )
        .await;
    }

    /// A cache that fails must not fail the request: bexio is asked instead.
    async fn kept(&self, key: &str) -> Option<String> {
        let found = match &self.0.store {
            Some(store) => cache::store(store).ok()?.get::<String>(key).await,
            None => cache::get::<String>(key).await,
        };

        found.ok().flatten()
    }

    async fn keep(&self, key: &str, value: &str, kept_for: Duration) {
        let _ = match &self.0.store {
            Some(store) => match cache::store(store) {
                Ok(store) => store.put(key, value.to_owned(), kept_for).await,
                Err(_) => return,
            },
            None => cache::put(key, value.to_owned(), kept_for).await,
        };
    }

    /// Sends a request and returns the bytes it answers with, for downloads.
    pub(crate) async fn bytes(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        payload: Payload<'_>,
    ) -> Result<Vec<u8>> {
        Ok(self
            .send(method, path, query, payload)
            .await?
            .bytes()
            .to_vec())
    }

    /// Sends a request when the rate limit allows it. A request bexio turns away for the limit
    /// is sent once more after the wait bexio names, and never a third time.
    async fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        payload: Payload<'_>,
    ) -> Result<Response> {
        if !stays_in_place(path) {
            return Err(Error::Invalid(format!(
                "{method} {path} wasn't sent: its path holds an empty part, `.` or `..`, which would make it another request."
            )));
        }

        let mut answer = self.attempt(&method, path, query, &payload).await?;

        if answer.status() == 429 {
            answer = self.attempt(&method, path, query, &payload).await?;
        }
        if answer.successful() {
            return Ok(answer);
        }

        let body: Value = answer.json().unwrap_or(Value::Null);
        let message = body["message"]
            .as_str()
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| answer.text().chars().take(300).collect());

        Err(Error::Api(Box::new(ApiError {
            request: format!("{method} {path}"),
            status: answer.status().as_u16(),
            message,
            body,
        })))
    }

    async fn attempt(
        &self,
        method: &Method,
        path: &str,
        query: &[(String, String)],
        payload: &Payload<'_>,
    ) -> Result<Response> {
        // Held while the request is on its way, so that requests leave one after the other and
        // each sees what the one before it learned about the limit.
        let mut resume_at = self.0.resume_at.lock().await;
        let wait = resume_at.saturating_duration_since(Instant::now());
        if wait > self.0.max_wait {
            return Err(Error::Api(Box::new(ApiError {
                request: format!("{method} {path}"),
                status: 429,
                message: format!(
                    "The rate limit is used up for another {} seconds, which is longer than BEXIO_MAX_WAIT_SECONDS allows waiting.",
                    wait.as_secs()
                ),
                body: Value::Null,
            })));
        }
        tokio::time::sleep(wait).await;

        let mut request = client::request(method.clone(), format!("{}{path}", self.0.url))
            .token(&self.0.token)
            .accept_json()
            .timeout(self.0.timeout);
        if let Some(language) = &self.0.language {
            request = request.header("accept-language", language);
        }
        if !query.is_empty() {
            request = request.query(query.to_vec());
        }
        request = match payload {
            Payload::None => request,
            Payload::Json(body) => request.json(body.clone()),
            Payload::File(field, upload) => request.attach(
                field,
                Attachment::from_data(upload.contents.clone(), upload.name.clone()),
            ),
        };

        let answer = request.await?;

        let header = |name: &str| {
            answer
                .header(name)
                .and_then(|value| value.trim().parse::<u64>().ok())
        };
        let used_up = answer.status() == 429 || header("ratelimit-remaining") == Some(0);
        if used_up {
            let seconds = header("ratelimit-reset")
                .or_else(|| header("retry-after"))
                .unwrap_or(1);
            // Capped, because the answer names the wait: a year would lock the client for good.
            *resume_at = Instant::now() + Duration::from_secs(seconds.min(LONGEST_WAIT));
        }

        Ok(answer)
    }
}

/// SHA-256, so nobody who chooses what is asked can aim at the kept answer of another
/// question, or of another company.
fn fingerprint(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn body_of(body: &impl Serialize) -> Result<Payload<'static>> {
    serde_json::to_value(body)
        .map(Payload::Json)
        .map_err(|error| {
            Error::Setup(format!(
                "The request's body couldn't be written as JSON: {error}"
            ))
        })
}

/// Used by the generated methods.
pub(crate) fn json_payload(body: &impl Serialize) -> Result<Payload<'static>> {
    body_of(body)
}
/// The longest wait an answer of bexio's can ask for, in seconds.
const LONGEST_WAIT: u64 = 3600;

/// Whether a path is the request it looks like. A URL drops an empty segment, `.`, and `..`,
/// so with any of them it is a request for something else. IDs are encoded before they get
/// here, so this only ever catches a whole ID of dots, or a path written by hand.
fn stays_in_place(path: &str) -> bool {
    let path = path.split(['?', '#']).next().unwrap_or_default();

    !path.contains('\\')
        && path.trim_start_matches('/').split('/').all(|segment| {
            !matches!(
                segment.to_ascii_lowercase().as_str(),
                "" | "." | ".." | "%2e" | "%2e%2e" | ".%2e" | "%2e."
            )
        })
}

/// Writes an ID into a path so that it stays one segment, whatever it holds.
pub(crate) fn segment(id: &str) -> String {
    id.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(byte).to_string()
            }
            byte => format!("%{byte:02X}"),
        })
        .collect()
}
