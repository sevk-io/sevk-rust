use crate::error::Error;
use crate::resources::SendOptions;
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use reqwest::{Client as HttpClient, Method, Response};
use serde::{de::DeserializeOwned, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::time::Duration;

fn json_value_to_string(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn parse_api_error(response_status: u16, retry_after: Option<u64>, text: String) -> Error {
    let parsed: Option<serde_json::Value> = serde_json::from_str(&text).ok();
    let payload = parsed.as_ref();
    let message = payload
        .and_then(|value| value.get("message"))
        .and_then(|value| value.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| {
            if text.is_empty() {
                format!("HTTP {response_status}")
            } else {
                text.clone()
            }
        });
    let status = response_status;
    let code = payload
        .and_then(|value| value.get("code"))
        .and_then(|value| value.as_str())
        .unwrap_or("UNKNOWN_ERROR")
        .to_string();
    let fields = payload
        .and_then(|value| value.get("fields"))
        .and_then(|value| value.as_object())
        .map(|object| {
            object
                .iter()
                .map(|(key, value)| {
                    let values = match value {
                        serde_json::Value::Array(items) => {
                            items.iter().map(json_value_to_string).collect()
                        }
                        _ => vec![json_value_to_string(value)],
                    };
                    (key.clone(), values)
                })
                .collect()
        })
        .unwrap_or_default();
    let details = payload.and_then(|value| value.get("details")).cloned();
    let response_body = parsed.unwrap_or(serde_json::Value::String(text));

    Error::Api {
        status,
        message,
        code: Some(code),
        fields,
        retry_after,
        details,
        response_body,
    }
}

fn invalid_success_response(status: u16, response_body: serde_json::Value) -> Error {
    Error::Api {
        status,
        message: "Expected a JSON object response body but received empty or malformed JSON"
            .to_string(),
        code: Some("INVALID_RESPONSE".to_string()),
        fields: HashMap::new(),
        retry_after: None,
        details: None,
        response_body,
    }
}

fn absolute_http_base_url(raw: &str) -> bool {
    if raw
        .chars()
        .any(|character| character.is_whitespace() || character == '?' || character == '#')
    {
        return false;
    }

    reqwest::Url::parse(raw).is_ok_and(|url| {
        matches!(url.scheme(), "http" | "https")
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none()
    })
}

fn parse_retry_after(raw: &str) -> Option<u64> {
    let value = raw.trim();
    if value.is_empty() || !value.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }

    value
        .parse::<u64>()
        .ok()
        .filter(|seconds| *seconds <= i32::MAX as u64)
}

#[derive(Debug, Clone)]
pub struct SevkOptions {
    pub base_url: String,
    pub timeout: Duration,
}

impl Default for SevkOptions {
    fn default() -> Self {
        Self {
            base_url: "https://api.sevk.io".to_string(),
            timeout: Duration::from_secs(30),
        }
    }
}

#[derive(Clone)]
pub struct Client {
    api_key: String,
    base_url: String,
    http_client: HttpClient,
    timeout: Duration,
}

impl fmt::Debug for Client {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Client")
            .field("api_key", &"[REDACTED]")
            .field("base_url", &self.base_url)
            .field("http_client", &self.http_client)
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl Client {
    const UNRESERVED: &'static AsciiSet = &NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'_')
        .remove(b'.')
        .remove(b'~');

    pub fn new(api_key: &str, options: SevkOptions) -> Self {
        let base_url = options.base_url.trim_end_matches('/').to_string();
        assert!(
            absolute_http_base_url(&base_url),
            "Base URL must be an absolute http or https URL"
        );

        let http_client = HttpClient::builder()
            .user_agent(concat!("sevk-rust/", env!("CARGO_PKG_VERSION")))
            .timeout(options.timeout)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("tls backend or resolver could not be initialised for the sevk http client");

        Self {
            api_key: api_key.to_string(),
            base_url,
            http_client,
            timeout: options.timeout,
        }
    }

    fn encode(value: &str) -> String {
        utf8_percent_encode(value, Self::UNRESERVED).to_string()
    }

    fn url(&self, segments: &[&str]) -> Result<String, Error> {
        let mut url = self.base_url.clone();
        for segment in segments {
            if segment.is_empty() {
                return Err(Error::InvalidArgument("Path parameter must not be empty"));
            }
            url.push('/');
            url.push_str(&Self::encode(segment));
        }
        Ok(url)
    }

    fn transport_error(&self, error: reqwest::Error) -> Error {
        if error.is_timeout() {
            Error::Timeout(self.timeout)
        } else {
            Error::Request(error)
        }
    }

    async fn handle_response<T: DeserializeOwned>(&self, response: Response) -> Result<T, Error> {
        let status = response.status().as_u16();

        if !response.status().is_success() {
            let retry_after = response
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(parse_retry_after);
            let text = response
                .text()
                .await
                .map_err(|error| self.transport_error(error))?;
            return Err(parse_api_error(status, retry_after, text));
        }

        let text = response
            .text()
            .await
            .map_err(|error| self.transport_error(error))?;
        let response_body = match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(value) if value.is_object() => value,
            _ => {
                return Err(invalid_success_response(
                    status,
                    serde_json::Value::String(text),
                ))
            }
        };
        T::deserialize(&response_body).map_err(|_| invalid_success_response(status, response_body))
    }

    async fn request<T: DeserializeOwned>(
        &self,
        method: Method,
        url: String,
        body: Option<impl Serialize>,
    ) -> Result<T, Error> {
        self.request_with_headers(method, url, body, &[]).await
    }

    async fn request_with_headers<T: DeserializeOwned>(
        &self,
        method: Method,
        url: String,
        body: Option<impl Serialize>,
        extra_headers: &[(&str, &str)],
    ) -> Result<T, Error> {
        let mut request = self
            .http_client
            .request(method, url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json");

        for (k, v) in extra_headers {
            request = request.header(*k, *v);
        }

        if let Some(body) = body {
            let payload = serde_json::to_vec(&body)?;
            if payload != b"null" {
                request = request.body(payload);
            }
        }

        let response = request
            .send()
            .await
            .map_err(|error| self.transport_error(error))?;
        self.handle_response(response).await
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &[&str]) -> Result<T, Error> {
        self.request::<T>(Method::GET, self.url(path)?, None::<()>)
            .await
    }

    pub async fn get_with_params<T: DeserializeOwned>(
        &self,
        path: &[&str],
        params: &[(&str, String)],
    ) -> Result<T, Error> {
        let mut url = self.url(path)?;
        for (index, (name, value)) in params.iter().enumerate() {
            url.push(if index == 0 { '?' } else { '&' });
            url.push_str(&Self::encode(name));
            url.push('=');
            url.push_str(&Self::encode(value));
        }

        self.request::<T>(Method::GET, url, None::<()>).await
    }

    pub async fn post<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &[&str],
        body: &B,
    ) -> Result<T, Error> {
        self.request(Method::POST, self.url(path)?, Some(body))
            .await
    }

    pub async fn post_with_headers<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &[&str],
        body: &B,
        headers: &[(&str, &str)],
    ) -> Result<T, Error> {
        self.request_with_headers(Method::POST, self.url(path)?, Some(body), headers)
            .await
    }

    pub(crate) async fn post_with_options<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &[&str],
        body: &B,
        options: &SendOptions,
    ) -> Result<T, Error> {
        let headers: Vec<(&str, &str)> = options
            .idempotency_key
            .as_deref()
            .map(|key| ("Idempotency-Key", key))
            .into_iter()
            .collect();

        self.post_with_headers(path, body, &headers).await
    }

    pub async fn put<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &[&str],
        body: &B,
    ) -> Result<T, Error> {
        self.request(Method::PUT, self.url(path)?, Some(body)).await
    }

    pub async fn delete<T: DeserializeOwned>(&self, path: &[&str]) -> Result<T, Error> {
        self.request::<T>(Method::DELETE, self.url(path)?, None::<()>)
            .await
    }
}
