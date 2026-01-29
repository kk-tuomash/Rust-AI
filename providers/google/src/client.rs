//! client.rs - Google HTTP client with retry and rate limiting

use std::time::Duration;
use agent_nexus_core_llm::LLMError;
use reqwest::StatusCode;
use futures::StreamExt;

use crate::{
    rate_limit::{RateLimiter, GOOGLE_RATE_LIMITS},
    retry::RetryPolicy,
    types::{
        GoogleModel, GoogleStreamChunk, GoogleErrorResponse,
    },
};

/// Google API client
#[derive(Clone)]
pub struct GoogleClient {
    /// HTTP client
    client: reqwest::Client,

    /// API key
    api_key: String,

    /// Base URL
    base_url: String,

    /// Rate limiter
    rate_limiter: RateLimiter,

    /// Retry policy
    retry_policy: RetryPolicy,

    /// Default model
    default_model: GoogleModel,
}

/// Google client configuration
#[derive(Debug, Clone)]
pub struct GoogleConfig {
    /// Base URL
    pub base_url: Option<String>,

    /// Request timeout in seconds
    pub timeout: u64,

    /// Retry policy
    pub retry_policy: Option<RetryPolicy>,

    /// Default model
    pub default_model: Option<GoogleModel>,
}

impl Default for GoogleConfig {
    fn default() -> Self {
        Self {
            base_url: None,
            timeout: 120,
            retry_policy: None,
            default_model: Some(GoogleModel::Gemini15Pro),
        }
    }
}

impl GoogleClient {
    /// Create a new Google client with default configuration
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::with_config(api_key, GoogleConfig::default())
    }

    /// Create a new Google client with custom configuration
    pub fn with_config(api_key: impl Into<String>, config: GoogleConfig) -> Self {
        let api_key = api_key.into();

        // Create HTTP client with timeout
        let timeout = Duration::from_secs(config.timeout);
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .expect("Failed to create HTTP client");

        // Get base URL
        let base_url = config
            .base_url
            .unwrap_or_else(|| "https://generativelanguage.googleapis.com/v1beta".to_string());

        // Get retry policy
        let retry_policy = config.retry_policy.unwrap_or_default();

        // Get default model
        let default_model = config.default_model.unwrap_or(GoogleModel::Gemini15Pro);

        // Create rate limiter
        let rate_limiter = RateLimiter::new(GOOGLE_RATE_LIMITS);

        Self {
            client,
            api_key,
            base_url,
            rate_limiter,
            retry_policy,
            default_model,
        }
    }

    /// Get the API key
    pub fn api_key(&self) -> &str {
        &self.api_key
    }

    /// Get the base URL
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Get the default model
    pub fn default_model(&self) -> GoogleModel {
        self.default_model
    }

    /// Build URL with API key as query parameter
    fn build_url(&self, endpoint: &str) -> String {
        format!("{}{}?key={}", self.base_url, endpoint, self.api_key)
    }

    /// Make a POST request (non-streaming)
    pub async fn post_request<T, R>(
        &self,
        endpoint: &str,
        body: &T,
    ) -> Result<R, GoogleRequestError>
    where
        T: serde::Serialize,
        R: for<'de> serde::Deserialize<'de>,
    {
        // Acquire rate limit
        self.rate_limiter.acquire(1).await
            .map_err(|e| GoogleRequestError::RateLimit(format!("Rate limit error: {:?}", e)))?;

        // Build URL
        let url = self.build_url(endpoint);

        // Make request with retry
        let response = self
            .make_request_with_retry(&url, body, false)
            .await?;

        // Parse response
        let status = response.status();
        let response_text: String = response.text().await
            .map_err(|e| GoogleRequestError::Network(format!("Failed to read response: {}", e)))?;

        // Check for errors
        if !status.is_success() {
            return Err(self.handle_error(status, &response_text));
        }

        // Parse JSON response
        serde_json::from_str(&response_text)
            .map_err(|e| GoogleRequestError::ApiError(format!("Failed to parse response: {}", e)))
    }

    /// Make a POST request (streaming)
    pub async fn post_stream<T>(
        &self,
        endpoint: &str,
        body: &T,
    ) -> Result<impl futures::Stream<Item = Result<String, LLMError>>, LLMError>
    where
        T: serde::Serialize,
    {
        // Acquire rate limit
        self.rate_limiter.acquire(1).await
            .map_err(|e| LLMError::RateLimit(format!("Rate limit error: {:?}", e)))?;

        // Build URL
        let url = self.build_url(endpoint);

        // Make streaming request
        let response = self
            .make_request_with_retry(&url, body, true)
            .await
            .map_err(|e| match e {
                GoogleRequestError::Authentication(e) => LLMError::Authentication(e),
                GoogleRequestError::RateLimit(e) => LLMError::RateLimit(e),
                GoogleRequestError::Timeout => LLMError::Timeout,
                GoogleRequestError::Network(e) => LLMError::Network(e),
                GoogleRequestError::ApiError(e) => LLMError::ApiError(e),
            })?;

        // Check for errors
        if !response.status().is_success() {
            let status = response.status();
            let response_text = response.text().await
                .map_err(|e| LLMError::Network(format!("Failed to read response: {}", e)))?;
            return Err(self.handle_error(status, &response_text).into());
        }

        // Convert to stream of chunks
        Ok(async_stream::try_stream! {
            let mut stream = response.bytes_stream();
            let mut buffer = Vec::new();

            while let Some(chunk_result) = stream.next().await {
                let chunk = chunk_result.map_err(|e: reqwest::Error| LLMError::Network(format!("Stream error: {}", e)))?;
                buffer.extend_from_slice(&chunk);

                // Process complete SSE events
                while let Some(event) = extract_sse_event(&mut buffer) {
                    yield event;
                }
            }

            // Yield any remaining data
            if !buffer.is_empty() {
                let remaining = String::from_utf8_lossy(&buffer);
                yield remaining.to_string();
            }
        })
    }

    /// Make request with retry logic
    async fn make_request_with_retry<T>(
        &self,
        url: &str,
        body: &T,
        _streaming: bool,
    ) -> Result<reqwest::Response, GoogleRequestError>
    where
        T: serde::Serialize,
    {
        let mut attempt = 0;

        loop {
            attempt += 1;

            // Build request
            let request_builder = self
                .client
                .post(url)
                .header("Content-Type", "application/json")
                .json(body);

            let response = request_builder
                .send()
                .await
                .map_err(|e| {
                    if e.is_timeout() {
                        GoogleRequestError::Timeout
                    } else if e.is_connect() {
                        GoogleRequestError::Network(format!("Connection error: {}", e))
                    } else if e.is_request() {
                        GoogleRequestError::Network(format!("Request error: {}", e))
                    } else {
                        GoogleRequestError::Network(format!("Network error: {}", e))
                    }
                })?;

            let status = response.status();

            // Check if we should retry
            if self.retry_policy.should_retry(attempt, Some(status.as_u16())) {
                let backoff = self.retry_policy.backoff_duration(attempt);
                tracing::warn!(
                    "Request failed with status {}, retrying after {:?}",
                    status,
                    backoff
                );
                tokio::time::sleep(backoff).await;
                continue;
            }

            // Don't retry on success or non-retryable errors
            return Ok(response);
        }
    }

    /// Handle error response
    fn handle_error(&self, status: StatusCode, response_text: &str) -> GoogleRequestError {
        // Try to parse as Google error
        if let Ok(error_response) = serde_json::from_str::<GoogleErrorResponse>(response_text) {
            return match status.as_u16() {
                401 => GoogleRequestError::Authentication(error_response.error.message),
                429 => GoogleRequestError::RateLimit(error_response.error.message),
                _ => GoogleRequestError::ApiError(error_response.error.message),
            };
        }

        // Fallback to status code based error
        match status.as_u16() {
            401 => GoogleRequestError::Authentication("Invalid API key".to_string()),
            429 => GoogleRequestError::RateLimit("Rate limit exceeded".to_string()),
            _ => GoogleRequestError::ApiError(format!("HTTP {}: {}", status, response_text)),
        }
    }
}

/// Parse SSE event from buffer
pub fn parse_sse_event(chunk: &str) -> Result<Option<GoogleStreamChunk>, LLMError> {
    // Google SSE format is similar to OpenAI: "data: {...}\n\n"
    if !chunk.starts_with("data: ") {
        return Err(LLMError::ApiError("Invalid SSE format".to_string()));
    }

    let data = chunk[6..].trim();

    // Check for empty data
    if data.is_empty() {
        return Ok(None);
    }

    // Parse JSON
    serde_json::from_str(data)
        .map_err(|e| LLMError::ApiError(format!("Failed to parse SSE JSON: {}", e)))
        .map(Some)
}

/// Extract complete SSE events from buffer
fn extract_sse_event(buffer: &mut Vec<u8>) -> Option<String> {
    let text = String::from_utf8_lossy(buffer);

    // Look for "data: " lines followed by empty line
    if let Some(start) = text.find("data: ") {
        if let Some(end) = text[start..].find("\n\n") {
            let event_text = text[start..start + end + 2].to_string();

            // Remove processed data from buffer
            *buffer = buffer[start + end + 2..].to_vec();

            return Some(event_text);
        }
    }

    None
}

/// Google request error
#[derive(Debug, thiserror::Error)]
pub enum GoogleRequestError {
    #[error("Authentication failed: {0}")]
    Authentication(String),

    #[error("Rate limit exceeded: {0}")]
    RateLimit(String),

    #[error("Timeout")]
    Timeout,

    #[error("Network error: {0}")]
    Network(String),

    #[error("API error: {0}")]
    ApiError(String),
}

impl From<GoogleRequestError> for LLMError {
    fn from(err: GoogleRequestError) -> Self {
        match err {
            GoogleRequestError::Authentication(e) => LLMError::Authentication(e),
            GoogleRequestError::RateLimit(e) => LLMError::RateLimit(e),
            GoogleRequestError::Timeout => LLMError::Timeout,
            GoogleRequestError::Network(e) => LLMError::Network(e),
            GoogleRequestError::ApiError(e) => LLMError::ApiError(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_google_config_default() {
        let config = GoogleConfig::default();
        assert_eq!(config.timeout, 120);
        assert_eq!(config.base_url, None);
        assert!(config.retry_policy.is_none());
    }

    #[test]
    fn test_parse_sse_event_valid() {
        // Google API uses internally tagged enum for content parts
        let chunk = r#"data: {"candidates":[{"content":{"parts":[{"part_type":"text","part_content":{"text":"Hello"}}]},"finishReason":"STOP"}]}"#;
        let result = parse_sse_event(chunk);
        if let Err(e) = &result {
            eprintln!("Parse error: {:?}", e);
        }
        assert!(result.is_ok());
        let event = result.unwrap().unwrap();
        assert!(!event.candidates.is_empty());
    }

    #[test]
    fn test_parse_sse_event_empty() {
        let chunk = "data: ";
        let result = parse_sse_event(chunk);
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_parse_sse_event_invalid() {
        let chunk = "invalid data";
        let result = parse_sse_event(chunk);
        assert!(result.is_err());
    }
}
