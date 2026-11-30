use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use http::Extensions;
use reqwest::{Request, Response};
use reqwest_middleware::{Middleware, Next, Result};

use crate::error::{ApiError, RateLimited};

tokio::task_local! {
    pub(crate) static SCOPED_IDEMPOTENCY_KEY: String;
}

const RETRYABLE_STATUS: [u16; 3] = [502, 503, 504];
const MAX_RETRY_AFTER_SECONDS: u64 = 60;

fn warned() -> &'static Mutex<HashSet<String>> {
    static WARNED: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    WARNED.get_or_init(|| Mutex::new(HashSet::new()))
}

fn without_ids(path: &str) -> String {
    path.split('/').map(|segment| if uuid::Uuid::parse_str(segment).is_ok() { "{id}" } else { segment }).collect::<Vec<_>>().join("/")
}

/// The single HTTP path of the SDK: adds key and metadata, retries what the API reserves for retries (429 with
/// Retry-After, 502/503/504, no response at all) and warns once per deprecated operation. Error answers stay answers;
/// [`crate::Error`] turns them into typed errors. Every write carries an Idempotency-Key (the caller's or a new one) that
/// stays the same across the retries, so a retry never acts twice.
pub(crate) struct SdkMiddleware {
    pub api_key: String,
    pub user_agent: String,
    pub sdk_header: String,
    pub max_retries: u32,
    pub deprecation_warnings: bool,
    pub logger: Arc<dyn Fn(&str) + Send + Sync>,
}

#[async_trait::async_trait]
impl Middleware for SdkMiddleware {
    async fn handle(&self, mut request: Request, extensions: &mut Extensions, next: Next<'_>) -> Result<Response> {
        let headers = request.headers_mut();
        headers.insert(http::header::AUTHORIZATION, format!("Bearer {}", self.api_key).parse().expect("api key is a valid header"));
        headers.insert(http::header::USER_AGENT, self.user_agent.parse().expect("user agent is a valid header"));
        headers.insert("TrustComponent-Sdk", self.sdk_header.parse().expect("sdk header is valid"));
        let is_write = matches!(*request.method(), http::Method::POST | http::Method::PUT | http::Method::PATCH | http::Method::DELETE);
        if is_write && !request.headers().contains_key("Idempotency-Key") {
            let key = SCOPED_IDEMPOTENCY_KEY.try_with(|key| key.clone()).unwrap_or_else(|_| uuid::Uuid::new_v4().to_string());
            let value = http::HeaderValue::from_str(&key).map_err(|_| reqwest_middleware::Error::middleware(InvalidIdempotencyKey))?;
            request.headers_mut().insert("Idempotency-Key", value);
        }
        let mut attempt = 0;
        loop {
            let this_try = request.try_clone().expect("SDK requests have cloneable bodies");
            match next.clone().run(this_try, extensions).await {
                Err(error) => {
                    if attempt >= self.max_retries {
                        return Err(error);
                    }
                    tokio::time::sleep(backoff(attempt)).await;
                }
                Ok(response) if response.status().is_success() => {
                    self.warn_if_deprecated(&request, &response);
                    // read here, so a connection lost in the middle of the answer is retried like one lost before it
                    let mut answer = http::Response::builder().status(response.status()).version(response.version());
                    if let Some(headers) = answer.headers_mut() {
                        *headers = response.headers().clone();
                    }
                    match response.bytes().await {
                        Ok(body) => return Ok(answer.body(body).expect("status and headers come from a response").into()),
                        Err(error) if attempt >= self.max_retries => return Err(error.into()),
                        Err(_) => tokio::time::sleep(backoff(attempt)).await,
                    }
                }
                Ok(response) => {
                    self.warn_if_deprecated(&request, &response);
                    let status = response.status().as_u16();
                    let retry_after = retry_after_seconds(&response);
                    let retryable = RETRYABLE_STATUS.contains(&status) || (status == 429 && retry_after.is_some());
                    if !retryable || attempt >= self.max_retries || retry_after.unwrap_or(0) > MAX_RETRY_AFTER_SECONDS {
                        if status == 429 {
                            let body = response.text().await.unwrap_or_default();
                            return Err(reqwest_middleware::Error::middleware(RateLimited(ApiError::of(status, &body, retry_after))));
                        }
                        return Ok(response);
                    }
                    tokio::time::sleep(retry_after.map(Duration::from_secs).unwrap_or_else(|| backoff(attempt))).await;
                }
            }
            attempt += 1;
        }
    }
}

impl SdkMiddleware {
    fn warn_if_deprecated(&self, request: &Request, response: &Response) {
        if !self.deprecation_warnings || !response.headers().contains_key("Deprecation") {
            return;
        }
        let operation = format!("{} {}", request.method(), without_ids(request.url().path()));
        if !warned().lock().map(|mut w| w.insert(operation.clone())).unwrap_or(false) {
            return;
        }
        let sunset = response.headers().get("Sunset").and_then(|v| v.to_str().ok()).map(|s| format!(" and will be switched off on {s}")).unwrap_or_default();
        (self.logger)(&format!("TrustComponent: {operation} is deprecated{sunset}. Update the TrustComponent SDK."));
    }
}

#[derive(Debug)]
struct InvalidIdempotencyKey;

impl std::fmt::Display for InvalidIdempotencyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "the Idempotency-Key must be visible ASCII, e.g. your order number") }
}

impl std::error::Error for InvalidIdempotencyKey {}

fn backoff(attempt: u32) -> Duration {
    Duration::from_millis((500u64 << attempt).min(8000) + (uuid::Uuid::new_v4().as_u128() % 250) as u64)
}

fn retry_after_seconds(response: &Response) -> Option<u64> {
    let value = response.headers().get("Retry-After")?.to_str().ok()?.trim().to_owned();
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(seconds);
    }
    let date = httpdate::parse_http_date(&value).ok()?;
    Some(date.duration_since(SystemTime::now()).map(|d| d.as_secs()).unwrap_or(0))
}
