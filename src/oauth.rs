//! The OAuth flow, for applications that work with the bexio accounts of their own users.
//!
//! 1. Send the person to [`authorization_url`].
//! 2. bexio sends them back to your redirect URL with a `code`. Give it to [`exchange`].
//! 3. Store the [`Tokens`], and call the API with [`crate::Bexio::with_token`].
//! 4. An access token lasts minutes. When it has run out, [`refresh`] gives you a new one.

use laravel::http::client;
use serde::{Deserialize, Serialize};

use crate::config::BexioConfig;
use crate::error::{ApiError, Error, Result};

/// The tokens bexio issues for one person and company.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    /// The token to call the API with.
    pub access_token: String,
    /// The token to get a new access token with. It is only issued with the `offline_access`
    /// scope, and it changes with every refresh: store the new one each time.
    #[serde(default)]
    pub refresh_token: Option<String>,
    /// Who the person is, as a signed JWT, when the `openid` scope was asked for.
    #[serde(default)]
    pub id_token: Option<String>,
    /// How many seconds the access token is valid for.
    #[serde(default)]
    pub expires_in: Option<u64>,
    /// The scopes that were granted, separated by spaces.
    #[serde(default)]
    pub scope: Option<String>,
}

impl std::fmt::Debug for Tokens {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the tokens: a debug print ends up in a log.
        formatter
            .debug_struct("Tokens")
            .field("expires_in", &self.expires_in)
            .field("scope", &self.scope)
            .finish_non_exhaustive()
    }
}

/// The address to send a person to, so they can allow your application access.
///
/// `scopes` are what you ask for, such as `["contact_show", "kb_invoice_edit"]`; ask for
/// `offline_access` too, or you get no refresh token. `state` is a random value you remember in
/// the person's session and compare when they come back, so nobody else can finish their flow.
///
/// # Errors
///
/// Fails when `BEXIO_CLIENT_ID` or `BEXIO_REDIRECT_URL` isn't set.
pub fn authorization_url(scopes: &[&str], state: &str) -> Result<String> {
    let config = laravel::config::config();
    let config = config.section::<BexioConfig>();
    let query = [
        ("response_type", "code"),
        ("client_id", required(&config.client_id, "BEXIO_CLIENT_ID")?),
        (
            "redirect_uri",
            required(&config.redirect_url, "BEXIO_REDIRECT_URL")?,
        ),
        ("scope", &scopes.join(" ")),
        ("state", state),
    ]
    .iter()
    .map(|(name, value)| format!("{name}={}", encoded(value)))
    .collect::<Vec<_>>()
    .join("&");

    Ok(format!(
        "{}/protocol/openid-connect/auth?{query}",
        config.auth_url.trim_end_matches('/')
    ))
}

/// Exchanges the `code` bexio sent the person back with for tokens.
///
/// # Errors
///
/// Fails when the client isn't configured, or when bexio refuses the code, which it does for a
/// code that was used before or is older than a few minutes.
pub async fn exchange(code: &str) -> Result<Tokens> {
    let config = laravel::config::config().section::<BexioConfig>().clone();
    let redirect_url = required(&config.redirect_url, "BEXIO_REDIRECT_URL")?.to_owned();

    token(
        &config,
        vec![
            ("grant_type", "authorization_code".to_owned()),
            ("code", code.to_owned()),
            ("redirect_uri", redirect_url),
        ],
    )
    .await
}

/// Gets a new access token with a refresh token. The answer holds a new refresh token too:
/// store it in place of the old one.
///
/// # Errors
///
/// Fails when the client isn't configured, or when bexio refuses the refresh token, which it
/// does when the person took the access away, or when the token wasn't used for a year.
pub async fn refresh(refresh_token: &str) -> Result<Tokens> {
    let config = laravel::config::config().section::<BexioConfig>().clone();

    token(
        &config,
        vec![
            ("grant_type", "refresh_token".to_owned()),
            ("refresh_token", refresh_token.to_owned()),
        ],
    )
    .await
}

async fn token(config: &BexioConfig, mut form: Vec<(&'static str, String)>) -> Result<Tokens> {
    form.push((
        "client_id",
        required(&config.client_id, "BEXIO_CLIENT_ID")?.to_owned(),
    ));
    form.push((
        "client_secret",
        required(&config.client_secret, "BEXIO_CLIENT_SECRET")?.to_owned(),
    ));

    let path = "/protocol/openid-connect/token";
    let answer = client::post(format!("{}{path}", config.auth_url.trim_end_matches('/')))
        .form(form)
        .accept_json()
        .await?;

    if !answer.successful() {
        let body: serde_json::Value = answer.json().unwrap_or_default();
        let message = body["error_description"]
            .as_str()
            .or(body["error"].as_str())
            .unwrap_or("The tokens weren't issued.")
            .to_owned();

        return Err(Error::Api(Box::new(ApiError {
            request: format!("POST {path}"),
            status: answer.status().as_u16(),
            message,
            body,
        })));
    }

    // Read from the text, so an answer that doesn't fit is reported without its beginning,
    // which would be the access token.
    serde_json::from_str(&answer.text()).map_err(|source| Error::Decode {
        request: "POST the token".to_owned(),
        source,
    })
}

fn required<'a>(value: &'a Option<String>, variable: &str) -> Result<&'a str> {
    value
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| Error::Setup(format!("{variable} isn't set.")))
}

fn encoded(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(byte).to_string()
            }
            byte => format!("%{byte:02X}"),
        })
        .collect()
}
