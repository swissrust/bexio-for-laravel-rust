use std::fmt;

use laravel::http::client;
use serde_json::Value;

/// What a call to bexio returns.
pub type Result<T> = std::result::Result<T, Error>;

/// Why a call to bexio failed.
#[derive(Debug)]
pub enum Error {
    /// bexio answered with an error.
    Api(Box<ApiError>),
    /// bexio couldn't be reached, or didn't answer in time.
    Transport(Box<client::Error>),
    /// bexio's answer couldn't be read as the type the operation returns. The package's types
    /// follow bexio's documentation; where bexio answers differently, this is what you see.
    /// Call the operation with [`crate::Bexio::get`] and its siblings to read the answer as a
    /// [`serde_json::Value`] meanwhile.
    Decode {
        /// The request, such as `GET /2.0/contact`.
        request: String,
        /// What didn't fit.
        source: serde_json::Error,
    },
    /// The call wasn't sent, because what it was given can't make the request it stands for,
    /// such as `..` for an ID.
    Invalid(String),
    /// The package isn't set up for what was asked, such as a missing token.
    Setup(String),
}

/// An error bexio answered with.
#[derive(Debug, Clone, PartialEq)]
pub struct ApiError {
    /// The request, such as `POST /2.0/contact`.
    pub request: String,
    /// The HTTP status.
    pub status: u16,
    /// bexio's message, such as `Could not save the entity`.
    pub message: String,
    /// The whole answer. For a validation error, it names the fields that were wrong.
    pub body: Value,
}

impl Error {
    /// The HTTP status bexio answered with, if it answered.
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api(error) => Some(error.status),
            _ => None,
        }
    }

    /// Whether the thing asked for doesn't exist (`404`).
    pub fn is_not_found(&self) -> bool {
        self.status() == Some(404)
    }

    /// Whether bexio refused what was sent, such as a required field that was missing (`422`
    /// or `400`). [`ApiError::body`] says which.
    pub fn is_invalid(&self) -> bool {
        matches!(self.status(), Some(400 | 422))
    }

    /// Whether the token is missing, wrong, or expired (`401`).
    pub fn is_unauthorized(&self) -> bool {
        self.status() == Some(401)
    }

    /// Whether the token lacks the scope the operation needs, or the user the right (`403`).
    pub fn is_forbidden(&self) -> bool {
        self.status() == Some(403)
    }

    /// Whether the company used up its requests for this minute, and waiting didn't help
    /// (`429`).
    pub fn is_rate_limited(&self) -> bool {
        self.status() == Some(429)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api(error) => write!(
                formatter,
                "bexio answered {} with status {}: {}",
                error.request, error.status, error.message
            ),
            Self::Transport(error) => write!(formatter, "bexio couldn't be reached: {error}"),
            Self::Decode { request, source } => {
                write!(
                    formatter,
                    "bexio's answer to {request} wasn't what its documentation says: {source}"
                )
            }
            Self::Setup(problem) | Self::Invalid(problem) => formatter.write_str(problem),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Transport(error) => Some(error.as_ref()),
            Self::Decode { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<client::Error> for Error {
    fn from(error: client::Error) -> Self {
        Self::Transport(Box::new(error))
    }
}
