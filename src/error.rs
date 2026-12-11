//! The error type every call returns.

use std::fmt;

/// What a call failed on.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The API answered with an HTTP status of 400 or above. `detail` is the
    /// API's `detail` message, or the field errors joined into one line.
    Api { status: u16, detail: String },
    /// The request did not reach the API or the connection failed.
    Http(String),
    /// The answer was not JSON, or not the shape this client expects.
    Decode(String),
    /// The slug is empty or contains `/` or `.`.
    InvalidSlug(String),
    /// The client was built with an empty API key.
    MissingApiKey,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api { status, detail } => {
                write!(f, "iGaming Tools API answered HTTP {status}: {detail}")
            }
            Error::Http(msg) => write!(f, "could not reach the iGaming Tools API: {msg}"),
            Error::Decode(msg) => write!(f, "unexpected answer from the iGaming Tools API: {msg}"),
            Error::InvalidSlug(slug) => write!(
                f,
                "invalid slug {slug:?}: give one slug, such as one returned by a search or list call"
            ),
            Error::MissingApiKey => write!(f, "no iGaming Tools API key is set"),
        }
    }
}

impl std::error::Error for Error {}

/// Convenience alias for results of this crate.
pub type Result<T> = std::result::Result<T, Error>;
