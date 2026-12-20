#[cfg(feature = "markup")]
use crate::markup::RenderError;
use std::collections::HashMap;
use std::time::Duration;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("API error ({status}): {message}")]
    Api {
        status: u16,
        message: String,
        code: Option<String>,
        fields: HashMap<String, Vec<String>>,
        retry_after: Option<u64>,
        details: Option<serde_json::Value>,
        response_body: serde_json::Value,
    },

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Request timeout after {}ms", .0.as_millis())]
    Timeout(Duration),

    #[error("{0}")]
    InvalidArgument(&'static str),

    #[cfg(feature = "markup")]
    #[error("{0}")]
    Markup(#[from] RenderError),
}

impl Error {
    pub fn is_not_found(&self) -> bool {
        matches!(self, Error::Api { status: 404, .. })
    }

    pub fn is_auth_error(&self) -> bool {
        matches!(self, Error::Api { status: 401, .. })
    }

    pub fn is_validation_error(&self) -> bool {
        matches!(self, Error::Api { status: 422, .. })
    }

    pub fn is_rate_limited(&self) -> bool {
        matches!(self, Error::Api { status: 429, .. })
    }

    pub fn is_server_error(&self) -> bool {
        matches!(self, Error::Api { status, .. } if *status >= 500)
    }

    pub fn fields(&self) -> Option<&HashMap<String, Vec<String>>> {
        match self {
            Error::Api { fields, .. } if !fields.is_empty() => Some(fields),
            _ => None,
        }
    }

    pub fn retry_after(&self) -> Option<u64> {
        match self {
            Error::Api { retry_after, .. } => *retry_after,
            _ => None,
        }
    }

    pub fn code(&self) -> Option<&str> {
        match self {
            Error::Api { code, .. } => code.as_deref(),
            Error::Json(_) => Some("SERIALIZATION_ERROR"),
            Error::Timeout(_) => Some("TIMEOUT"),
            Error::Request(error) if error.is_timeout() => Some("TIMEOUT"),
            Error::Request(_) => Some("NETWORK_ERROR"),
            Error::InvalidArgument(_) => Some("ARGUMENT_ERROR"),
            #[cfg(feature = "markup")]
            Error::Markup(_) => None,
        }
    }

    pub fn details(&self) -> Option<&serde_json::Value> {
        match self {
            Error::Api { details, .. } => details.as_ref(),
            _ => None,
        }
    }

    pub fn response_body(&self) -> Option<&serde_json::Value> {
        match self {
            Error::Api { response_body, .. } => Some(response_body),
            _ => None,
        }
    }

    pub fn status_code(&self) -> Option<u16> {
        match self {
            Error::Api { status, .. } => Some(*status),
            _ => None,
        }
    }
}
