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
    LLMConfig as NexusLLMConfig, LLMError,
};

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

    /// Get the API base URL
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Get the API key
    pub fn api_key(&self) -> &str {
        &self.api_key
    }

    /// Get the rate limiter
    pub fn rate_limiter(&self) -> &RateLimiter {
        &self.rate_limiter
    }

    /// Get the HTTP client
    pub fn http_client(&self) -> &Client {
        &self.client
    }

    /// Check if the API is available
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
}
