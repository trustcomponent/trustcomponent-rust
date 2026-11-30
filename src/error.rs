use std::fmt;

use crate::apis;

/// Every error the SDK returns. Match on it, or ask [`Error::api`] for the answer of the API.
#[derive(Debug)]
pub enum Error {
    /// The API answered with an error status.
    Api(ApiError),
    /// No usable response arrived: timeout, DNS, connection refused, TLS failure, or an answer that is not one of the API
    /// (e.g. the page of a proxy). The original error is its [`std::error::Error::source`].
    Connection(ConnectionError),
    /// The string is not a token of the TrustCaptcha widget.
    VerificationTokenInvalid,
    /// Anything else, e.g. a client built with an invalid setting.
    Other(String),
}

/// Why no usable response arrived; the original error is its [`std::error::Error::source`].
#[derive(Debug)]
pub struct ConnectionError {
    message: String,
    source: Box<dyn std::error::Error + Send + Sync>,
}

impl ConnectionError {
    fn not_reachable(source: impl std::error::Error + Send + Sync + 'static) -> Self {
        ConnectionError { message: format!("TrustComponent API not reachable: {source}"), source: Box::new(source) }
    }

    fn unreadable(source: impl std::error::Error + Send + Sync + 'static) -> Self {
        ConnectionError { message: format!("TrustComponent API answer could not be read: {source}"), source: Box::new(source) }
    }
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.message) }
}

impl std::error::Error for ConnectionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { Some(self.source.as_ref()) }
}

/// An error answer of the API. `code` is the stable reason the API names.
#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: u16,
    pub code: Option<String>,
    pub detail: Option<String>,
    /// Seconds the API asks to wait before the next call (`Retry-After` of a 429).
    pub retry_after_seconds: Option<u64>,
}

impl ApiError {
    pub fn is_invalid_request(&self) -> bool { self.status == 400 || self.status == 422 }
    pub fn is_authentication(&self) -> bool { self.status == 401 }
    pub fn is_payment_required(&self) -> bool { self.status == 402 }
    pub fn is_permission(&self) -> bool { self.status == 403 }
    pub fn is_not_found(&self) -> bool { self.status == 404 }
    pub fn is_conflict(&self) -> bool { matches!(self.status, 409 | 412) }
    pub fn is_locked(&self) -> bool { self.status == 423 }
    pub fn is_gone(&self) -> bool { self.status == 410 && !self.is_operation_retired() }
    pub fn is_rate_limit(&self) -> bool { self.status == 429 }
    pub fn is_server(&self) -> bool { self.status >= 500 }
    /// The operation was switched off after its sunset; a newer SDK calls its successor.
    pub fn is_operation_retired(&self) -> bool { self.status == 410 && self.code.as_deref() == Some("operation_retired") }

    pub(crate) fn of(status: u16, content: &str, retry_after_seconds: Option<u64>) -> Self {
        let problem: serde_json::Value = serde_json::from_str(content).unwrap_or(serde_json::Value::Null);
        let text = |key: &str| problem.get(key).and_then(|v| v.as_str()).map(str::to_owned);
        ApiError { status, code: text("code"), detail: text("detail"), retry_after_seconds }
    }
}

impl Error {
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Error::Api(e) => Some(e),
            _ => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api(e) if e.status == 407 => write!(f, "The proxy answered 407 Proxy Authentication Required: check the proxy credentials"),
            Error::Api(e) => {
                write!(f, "TrustComponent API answered {}", e.status)?;
                if let Some(code) = &e.code { write!(f, " ({code})")?; }
                if let Some(detail) = &e.detail { write!(f, ": {detail}")?; }
                if e.is_operation_retired() { write!(f, ". Update the TrustComponent SDK.")?; }
                Ok(())
            }
            Error::Connection(e) => write!(f, "{e}"),
            Error::VerificationTokenInvalid => write!(f, "The verification token is not a TrustCaptcha token"),
            Error::Other(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Connection(e) => Some(e),
            _ => None,
        }
    }
}

impl<T> From<apis::Error<T>> for Error {
    fn from(error: apis::Error<T>) -> Self {
        match error {
            apis::Error::ResponseError(content) => Error::Api(ApiError::of(content.status.as_u16(), &content.content, None)),
            apis::Error::ReqwestMiddleware(reqwest_middleware::Error::Middleware(e)) if e.downcast_ref::<RateLimited>().is_some() => {
                Error::Api(e.downcast::<RateLimited>().expect("checked above").0)
            }
            apis::Error::Reqwest(e) | apis::Error::ReqwestMiddleware(reqwest_middleware::Error::Reqwest(e)) if e.is_decode() => Error::Connection(ConnectionError::unreadable(e)),
            apis::Error::Reqwest(e) | apis::Error::ReqwestMiddleware(reqwest_middleware::Error::Reqwest(e)) if !e.is_builder() => Error::Connection(ConnectionError::not_reachable(e)),
            apis::Error::Serde(e) => Error::Connection(ConnectionError::unreadable(e)),
            apis::Error::Io(e) => Error::Connection(ConnectionError::unreadable(e)),
            other => Error::Other(other.to_string()),
        }
    }
}

/// A final 429 travels as a middleware error, because the generated code keeps no response headers and `Retry-After` would be lost.
#[derive(Debug)]
pub(crate) struct RateLimited(pub ApiError);

impl fmt::Display for RateLimited {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "TrustComponent API answered 429") }
}

impl std::error::Error for RateLimited {}
