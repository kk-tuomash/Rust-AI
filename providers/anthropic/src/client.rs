//! client.rs - Anthropic HTTP client

use std::time::Duration;

use reqwest::{Client, StatusCode, Response};
use serde::{Deserialize, Serialize};

use crate::rate_limit::{RateLimiter, ANTHROPIC_RATE_LIMITS};
use crate::retry::{RetryPolicy, RetryConfig};
use crate::types::{
    API_VERSION, API_BASE_URL, AnthropicModel, AnthropicErrorResponse, AnthropicMessage,
    ContentBlock,
};
use agent_nexus_core_llm::{
    LLMConfig, LLMError,
};

/// Error type for HTTP requests
#[derive(Debug)]
pub enum AnthropicRequestError {
    Authentication,
    RateLimit,
    Timeout,
    Network(String),
    ApiError(String),
}

/// SSE Event
#[derive(Debug)]
pub struct SSEEvent {
    pub event_type: String,
    pub index: Option<u32>,
    pub delta: Option<serde_json::Map<String, serde_json::Value>>,
    pub text: Option<String>,
    pub error_message: Option<String>,
    pub usage: Option<SSEUsage>,
}

/// SSE Usage
#[derive(Debug)]
pub struct SSEUsage {
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub cache_read_input_tokens: Option<u32>,
    pub cache_creation_input_tokens: Option<u32>,
}

/// Anthropic client
#[derive(Clone)]
pub struct AnthropicClient {
    /// HTTP client
    client: Client,

    /// API key
    api_key: String,

    /// API base URL
    base_url: String,

    /// Rate limiter
    rate_limiter: RateLimiter,

    /// Retry policy
    retry_policy: RetryPolicy,

    /// Default model
    default_model: AnthropicModel,
}

impl AnthropicClient {
    /// Create a new Anthropic client
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::with_config(api_key, AnthropicConfig::default())
    }

    /// Create a client with custom configuration
    pub fn with_config(api_key: impl Into<String>, config: AnthropicConfig) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout))
            .build()
            .expect("Failed to create HTTP client");

        let api_key = api_key.into();
        let base_url = config
            .base_url
            .unwrap_or_else(|| API_BASE_URL.to_string());

        Self {
            client,
            api_key,
            base_url,
            rate_limiter: RateLimiter::new(ANTHROPIC_RATE_LIMITS),
            retry_policy: config.retry_policy.unwrap_or_default(),
            default_model: config.default_model.unwrap_or(AnthropicModel::Claude35Sonnet),
        }
    }

    /// Get API base URL
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Get API key
    pub fn api_key(&self) -> &str {
        &self.api_key
    }

    /// Get rate limiter
    pub fn rate_limiter(&self) -> &RateLimiter {
        &self.rate_limiter
    }

    /// Get HTTP client
    pub fn http_client(&self) -> &Client {
        &self.client
    }

    /// Check if API is available
    pub async fn is_available(&self) -> bool {
        // Simple health check
        let response = self
            .client
            .get(&format!("{}/v1/models", self.base_url))
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", API_VERSION)
            .send()
            .await;

        matches!(response, Ok(r) if r.status().is_success())
    }

    /// Get retry policy
    pub fn retry_policy(&self) -> &RetryPolicy {
        &self.retry_policy
    }

    /// Make a POST request to Anthropic API
    pub async fn post_request<T: Serialize, R: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        body: &T,
    ) -> Result<R, AnthropicRequestError> {
        // Estimate tokens for rate limiting
        let tokens = estimate_messages_token_count(&body.messages);
        if let Err(_) = self.rate_limiter.acquire(tokens).await {
            return Err(AnthropicRequestError::RateLimit);
        }

        let url = format!("{}{}", self.base_url, path);

        let response = self
            .client
            .post(&url)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", API_VERSION)
            .header("content-type", "application/json")
            .json(body)
            .send()
            .await
            .map_err(|e| AnthropicRequestError::Network(format!("{}", e)))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            match status.as_u16() {
                401 => return Err(AnthropicRequestError::Authentication),
                429 => return Err(AnthropicRequestError::RateLimit),
                _ => return Err(AnthropicRequestError::ApiError(body)),
            }
        }

        response
            .json::<R>()
            .await
            .map_err(|e| AnthropicRequestError::ApiError(format!("{}", e)))
    }

    /// Parse SSE event from chunk
    pub fn parse_sse_event(chunk: &str) -> Result<SSEEvent, String> {
        if chunk.is_empty() {
            return Err("Empty chunk".to_string());
        }

        // Simple SSE parsing - format: "event: {type}\ndata: {json}\n\n"
        let lines: Vec<&str> = chunk.lines().collect();
        
        let mut event_type = String::new();
        let mut data = String::new();
        
        for line in lines {
            if line.starts_with("event:") {
                event_type = line[6..].trim().to_string();
            } else if line.starts_with("data:") {
                data = line[5..].trim().to_string();
            }
        }

        if data.is_empty() {
            return Err("No data in SSE event".to_string());
        }

        // Parse JSON data
        let json_value: serde_json::Value = serde_json::from_str(&data)
            .map_err(|e| format!("Failed to parse SSE JSON: {}", e))?;

        let index = json_value.get("index").and_then(|v| v.as_u64()).map(|v| v as u32);
        
        let delta = json_value.get("delta").and_then(|v| {
            if let serde_json::Value::Object(map) = v {
                Some(map)
            } else {
                None
            }
        });

        let text = delta.and_then(|d| d.get("text").and_then(|t| t.as_str()).map(|s| s.to_string()));
        let error_message = json_value.get("error").and_then(|e| e.as_str()).map(|s| s.to_string());

        let usage = if let Some(usage_val) = json_value.get("usage") {
            if let serde_json::Value::Object(map) = usage_val {
                let input_tokens = map.get("input_tokens").and_then(|v| v.as_u64()).map(|v| v as u32).unwrap_or(0);
                let output_tokens = map.get("output_tokens").and_then(|v| v.as_u64()).map(|v| v as u32).unwrap_or(0);
                let cache_read_input_tokens = map.get("cache_read_input_tokens").and_then(|v| v.as_u64()).map(|v| v as u32);
                let cache_creation_input_tokens = map.get("cache_creation_input_tokens").and_then(|v| v.as_u64()).map(|v| v as u32);
                Some(SSEUsage {
                    input_tokens,
                    output_tokens,
                    cache_read_input_tokens,
                    cache_creation_input_tokens,
                })
            } else {
                None
            }
        } else {
            None
        };

        Ok(SSEEvent {
            event_type,
            index,
            delta,
            text,
            error_message,
            usage,
        })
    }

    /// Estimate token count (rough estimate)
    pub fn estimate_token_count(text: &str) -> u64 {
        // Rough estimate: 1 token ≈ 4 characters
        (text.len() / 4) as u64
    }

    /// Estimate token count for messages
    pub fn estimate_messages_token_count(messages: &[AnthropicMessage]) -> u64 {
        // Rough estimate: 1 token ≈ 4 characters
        let char_count: usize = messages
            .iter()
            .map(|msg| {
                msg.content
                    .iter()
                    .map(|content| match content {
                        ContentBlock::Text { text } => text.len(),
                        ContentBlock::ToolUse { input, .. } => input.to_string().len(),
                        ContentBlock::ToolResult { content, .. } => content.len(),
                        ContentBlock::Image { .. } => 0,
                    })
                    .sum::<usize>()
            })
            .sum();

        (char_count / 4) as u64
    }

    /// Make a streaming POST request to Anthropic API
    pub async fn post_stream<T: Serialize>(
        &self,
        path: &str,
        body: &T,
    ) -> Result<impl futures::Stream<Item = Result<String, LLMError>>, LLMError> {
        use futures::StreamExt;

        // Estimate tokens for rate limiting
        let tokens = estimate_messages_token_count(&body.messages);
        self.rate_limiter.acquire(tokens).await
            .map_err(|_| LLMError::RateLimit("Rate limit exceeded".to_string()))?;

        let url = format!("{}{}", self.base_url, path);

        let response = self
            .client
            .post(&url)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", API_VERSION)
            .header("content-type", "application/json")
            .json(body)
            .send()
            .await
            .map_err(|e| match e {
                reqwest::Error::Status(401) => {
                    LLMError::Authentication("Invalid API key".to_string())
                }
                reqwest::Error::Status(429) => {
                    LLMError::RateLimit("Rate limit exceeded".to_string())
                }
                reqwest::Error::TimedOut => LLMError::Timeout,
                reqwest::Error::Request(req) => {
                    LLMError::Network(format!("Request error: {:?}", req))
                }
                _ => LLMError::ApiError(format!("API error: {}", e)),
            })?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(match status.as_u16() {
                401 => LLMError::Authentication(body),
                429 => LLMError::RateLimit(body),
                _ => LLMError::ApiError(body),
            });
        }

        // Convert to SSE stream (yield chunks as they arrive)
        let byte_stream = response.bytes_stream().map(|byte_result| match byte_result {
            Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).to_string()),
            Err(e) => Err(LLMError::Network(format!("Stream error: {:?}", e))),
        });

        Ok(byte_stream)
    }
}

/// Anthropic client configuration
#[derive(Debug, Clone)]
pub struct AnthropicConfig {
    /// API base URL
    pub base_url: Option<String>,

    /// Request timeout in seconds
    pub timeout: u64,

    /// Retry policy
    pub retry_policy: Option<RetryPolicy>,

    /// Default model
    pub default_model: Option<AnthropicModel>,
}

impl Default for AnthropicConfig {
    fn default() -> Self {
        Self {
            base_url: None,
            timeout: 120,
            retry_policy: Some(RetryConfig::new().build()),
            default_model: Some(AnthropicModel::Claude35Sonnet),
        }
    }
}

/// Handle API errors
pub fn handle_api_error(status: StatusCode, body: String) -> LLMError {
    if let Ok(error_response) = serde_json::from_str::<AnthropicErrorResponse>(&body) {
        match error_response.error_type.as_str() {
            "invalid_request_error" => LLMError::InvalidRequest(error_response.error.message),
            "authentication_error" => LLMError::Authentication(error_response.error.message),
            "rate_limit_error" => LLMError::RateLimit(error_response.error.message),
            "api_error" => LLMError::ApiError(error_response.error.message),
            _ => LLMError::Internal(format!("API error: {}", error_response.error.message)),
        }
    } else {
        LLMError::ApiError(format!("HTTP {}: {}", status.as_u16(), body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_anthropic_config_default() {
        let config = AnthropicConfig::default();
        assert_eq!(config.timeout, 120);
        assert!(config.retry_policy.is_some());
    }

    #[test]
    fn test_estimate_token_count() {
        let tokens = estimate_token_count("Hello, world!");
        // "Hello, world!" is 13 characters, ~3-4 tokens
        assert!(tokens >= 3 && tokens <= 4);
    }

    #[test]
    fn test_parse_sse_event() {
        let chunk = r#"event: content_block_delta
data: {"delta": {"type":"text_delta","text":"Hello"},"index":0}

"#;
        let event = parse_sse_event(chunk).unwrap();
        assert_eq!(event.event_type, "content_block_delta");
        assert_eq!(event.index, Some(0));
        assert_eq!(event.text, Some("Hello".to_string()));
    }

    #[test]
    fn test_parse_sse_event_error() {
        let chunk = r#"event: error
data: {"error": {"type":"error","message":"Invalid request"}}

"#;
        let event = parse_sse_event(chunk).unwrap();
        assert_eq!(event.event_type, "error");
        assert!(event.error_message.is_some());
    }
}
