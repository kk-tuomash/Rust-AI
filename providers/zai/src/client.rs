//! client.rs - Z.ai HTTP client with retry and rate limiting

use std::time::Duration;
use agent_nexus_core_llm::LLMError;
use reqwest::StatusCode;
use futures::StreamExt;

use crate::{
    rate_limit::{RateLimiter, ZAI_RATE_LIMITS},
    retry::RetryPolicy,
    types::{
        ZaiModel, ZaiStreamChunk, ZaiErrorResponse,
    },
};

/// Z.ai API client
#[derive(Clone)]
pub struct ZaiClient {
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
    default_model: ZaiModel,
}

/// Z.ai client configuration
#[derive(Debug, Clone)]
pub struct ZaiConfig {
    /// Base URL
    pub base_url: Option<String>,

    /// Use coding endpoint (for coding scenarios)
    pub use_coding_endpoint: bool,

    /// Request timeout in seconds
    pub timeout: u64,

    /// Retry policy
    pub retry_policy: Option<RetryPolicy>,

    /// Default model
    pub default_model: Option<ZaiModel>,
}

impl Default for ZaiConfig {
    fn default() -> Self {
        Self {
            base_url: None,
            use_coding_endpoint: false,
            timeout: 120,
            retry_policy: None,
            default_model: Some(ZaiModel::Glm4_7),
        }
    }
}

impl ZaiClient {
    /// Create a new Z.ai client with default configuration
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::with_config(api_key, ZaiConfig::default())
    }

    /// Create a new Z.ai client with custom configuration
    pub fn with_config(api_key: impl Into<String>, config: ZaiConfig) -> Self {
        let api_key = api_key.into();

        // Create HTTP client with timeout
        let timeout = Duration::from_secs(config.timeout);
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .expect("Failed to create HTTP client");

        // Get base URL (general or coding endpoint)
        let base_url = if let Some(url) = config.base_url {
            url
        } else if config.use_coding_endpoint {
            crate::types::CODING_API_BASE_URL.to_string()
        } else {
            crate::types::API_BASE_URL.to_string()
        };

        // Get retry policy
        let retry_policy = config.retry_policy.unwrap_or_default();

        // Get default model
        let default_model = config.default_model.unwrap_or(ZaiModel::Glm4_7);

        // Create rate limiter
        let rate_limiter = RateLimiter::new(ZAI_RATE_LIMITS);

        Self {
            client,
            api_key,
            base_url,
            rate_limiter,
            retry_policy,
            default_model,
        }
    }

    /// Get API key
    pub fn api_key(&self) -> &str {
        &self.api_key
    }

    /// Get base URL
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Get default model
    pub fn default_model(&self) -> ZaiModel {
        self.default_model
    }

    /// Make a POST request (non-streaming)
    pub async fn post_request<T, R>(
        &self,
        path: &str,
        body: &T,
    ) -> Result<R, ZaiRequestError>
    where
        T: serde::Serialize,
        R: for<'de> serde::Deserialize<'de>,
    {
        // Estimate token count for rate limiting
        let token_count = estimate_token_count(&serde_json::to_string(body).unwrap_or_default());

        // Acquire rate limit
        self.rate_limiter.acquire(token_count).await
            .map_err(|e| ZaiRequestError::RateLimit(format!("Rate limit error: {:?}", e)))?;

        // Build URL
        let url = format!("{}{}", self.base_url, path);

        // Make request with retry
        let response = self
            .make_request_with_retry(&url, body, false)
            .await?;

        // Parse response
        let status = response.status();
        let response_text: String = response.text().await
            .map_err(|e| ZaiRequestError::Network(format!("Failed to read response: {}", e)))?;

        // Check for errors
        if !status.is_success() {
            return Err(self.handle_error(status, &response_text));
        }

        // Parse JSON response
        serde_json::from_str(&response_text)
            .map_err(|e| ZaiRequestError::ApiError(format!("Failed to parse response: {}", e)))
    }

    /// Make a POST request (streaming)
    pub async fn post_stream<T>(
        &self,
        path: &str,
        body: &T,
    ) -> Result<impl futures::Stream<Item = Result<String, LLMError>>, LLMError>
    where
        T: serde::Serialize,
    {
        // Estimate token count for rate limiting
        let token_count = estimate_token_count(&serde_json::to_string(body).unwrap_or_default());

        // Acquire rate limit
        self.rate_limiter.acquire(token_count).await
            .map_err(|e| LLMError::RateLimit(format!("Rate limit error: {:?}", e)))?;

        // Build URL
        let url = format!("{}{}", self.base_url, path);

        // Make streaming request
        let response = self
            .make_request_with_retry(&url, body, true)
            .await
            .map_err(|e| match e {
                ZaiRequestError::Authentication(e) => LLMError::Authentication(e),
                ZaiRequestError::RateLimit(e) => LLMError::RateLimit(e),
                ZaiRequestError::Timeout => LLMError::Timeout,
                ZaiRequestError::Network(e) => LLMError::Network(e),
                ZaiRequestError::ApiError(e) => LLMError::ApiError(e),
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
    ) -> Result<reqwest::Response, ZaiRequestError>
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
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .json(body);

            let response = request_builder
                .send()
                .await
                .map_err(|e| {
                    if e.is_timeout() {
                        ZaiRequestError::Timeout
                    } else if e.is_connect() {
                        ZaiRequestError::Network(format!("Connection error: {}", e))
                    } else if e.is_request() {
                        ZaiRequestError::Network(format!("Request error: {}", e))
                    } else {
                        ZaiRequestError::Network(format!("Network error: {}", e))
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
    fn handle_error(&self, status: StatusCode, response_text: &str) -> ZaiRequestError {
        // Try to parse as Z.ai error
        if let Ok(error_response) = serde_json::from_str::<ZaiErrorResponse>(response_text) {
            return match status.as_u16() {
                401 => ZaiRequestError::Authentication(error_response.error.message),
                429 => ZaiRequestError::RateLimit(error_response.error.message),
                _ => ZaiRequestError::ApiError(error_response.error.message),
            };
        }

        // Fallback to status code based error
        match status.as_u16() {
            401 => ZaiRequestError::Authentication("Invalid API key".to_string()),
            429 => ZaiRequestError::RateLimit("Rate limit exceeded".to_string()),
            _ => ZaiRequestError::ApiError(format!("HTTP {}: {}", status, response_text)),
        }
    }
}

/// Parse SSE event from buffer
pub fn parse_sse_event(chunk: &str) -> Result<Option<ZaiStreamChunk>, LLMError> {
    for line in chunk.lines() {
        if line.starts_with("data: ") {
            let data = line[6..].trim();

            // Check for [DONE] marker
            if data == "[DONE]" {
                return Ok(None);
            }

            // Parse JSON
            return serde_json::from_str(data)
                .map_err(|e| LLMError::ApiError(format!("Failed to parse SSE JSON: {}", e)))
                .map(Some);
        }
    }
    Err(LLMError::ApiError("No data line found".to_string()))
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

/// Estimate token count (rough approximation)
fn estimate_token_count(text: &str) -> u64 {
    // Rough approximation: ~4 characters per token
    // This is not accurate but sufficient for rate limiting
    ((text.len() as f64) / 4.0).ceil() as u64
}

/// Z.ai request error
#[derive(Debug, thiserror::Error)]
pub enum ZaiRequestError {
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

impl From<ZaiRequestError> for LLMError {
    fn from(err: ZaiRequestError) -> Self {
        match err {
            ZaiRequestError::Authentication(e) => LLMError::Authentication(e),
            ZaiRequestError::RateLimit(e) => LLMError::RateLimit(e),
            ZaiRequestError::Timeout => LLMError::Timeout,
            ZaiRequestError::Network(e) => LLMError::Network(e),
            ZaiRequestError::ApiError(e) => LLMError::ApiError(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zai_config_default() {
        let config = ZaiConfig::default();
        assert_eq!(config.timeout, 120);
        assert_eq!(config.base_url, None);
        assert!(config.retry_policy.is_none());
    }

    #[test]
    fn test_estimate_token_count() {
        let text = "This is a test message";
        let count = estimate_token_count(text);
        assert!(count > 0);
        assert!(count <= text.len() as u64);
    }

    #[test]
    fn test_parse_sse_event_done() {
        let chunk = "data: [DONE]";
        let result = parse_sse_event(chunk);
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_parse_sse_event_valid() {
        let chunk = r#"data: {"id":"test","object":"chat.completion.chunk","created":1234567890,"model":"zai-gpt-4","choices":[{"index":0,"delta":{"content":"Hello"},"finish_reason":null}],"usage":null}"#;
        let result = parse_sse_event(chunk);
        assert!(result.is_ok());
        let event = result.unwrap();
        assert!(event.is_some());
        assert_eq!(event.unwrap().id, "test");
    }

    #[test]
    fn test_parse_sse_event_invalid() {
        let chunk = "invalid data";
        let result = parse_sse_event(chunk);
        assert!(result.is_err());
    }
}
