//! Core traits for LLM abstraction

use async_trait::async_trait;
use agent_nexus_types::{Message, ToolCall, ToolResult};
use std::pin::Pin;

use super::types::{LLMConfig, LLMResponse, StreamEvent};

/// Language model trait for generating responses from LLM providers
#[async_trait]
pub trait LanguageModel: Send + Sync {
    /// Generate a response from the LLM
    ///
    /// # Arguments
    /// * `messages` - The conversation history
    /// * `config` - Configuration for this generation
    ///
    /// # Returns
    /// The LLM response
    async fn generate(
        &self,
        messages: &[Message],
        config: &LLMConfig,
    ) -> Result<LLMResponse, LLMError>;

    /// Generate a streaming response from the LLM
    ///
    /// # Arguments
    /// * `messages` - The conversation history
    /// * `config` - Configuration for this generation
    ///
    /// # Returns
    /// A stream of events
    fn stream<'a>(
        &'a self,
        messages: &'a [Message],
        config: &'a LLMConfig,
    ) -> Pin<Box<dyn futures::Stream<Item = Result<StreamEvent, LLMError>> + Send + 'a>>;

    /// Get the model name
    fn model_name(&self) -> &str;

    /// Get the provider name
    fn provider_name(&self) -> &str;

    /// Check if the model supports tool calling
    fn supports_tools(&self) -> bool;

    /// Check if the model supports streaming
    fn supports_streaming(&self) -> bool;
}

/// Provider trait for LLM provider implementations
#[async_trait]
pub trait Provider: Send + Sync {
    /// Create a new language model instance
    ///
    /// # Arguments
    /// * `model` - The model name
    /// * `api_key` - Optional API key
    ///
    /// # Returns
    /// A boxed language model
    async fn create_model(
        &self,
        model: &str,
        api_key: Option<&str>,
    ) -> Result<Box<dyn LanguageModel>, ProviderError>;

    /// List available models
    async fn list_models(&self) -> Result<Vec<String>, ProviderError>;

    /// Get provider name
    fn name(&self) -> &str;

    /// Check if provider is available
    async fn is_available(&self) -> bool;
}

/// LLM-specific errors
#[derive(Debug, thiserror::Error)]
pub enum LLMError {
    /// Authentication error
    #[error("Authentication failed: {0}")]
    Authentication(String),

    /// Rate limit error
    #[error("Rate limit exceeded: {0}")]
    RateLimit(String),

    /// Invalid request
    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    /// API error
    #[error("API error: {0}")]
    ApiError(String),

    /// Network error
    #[error("Network error: {0}")]
    Network(String),

    /// Timeout
    #[error("Request timeout")]
    Timeout,

    /// Model not found
    #[error("Model '{0}' not found")]
    ModelNotFound(String),

    /// Context window exceeded
    #[error("Context window exceeded: {0} tokens used, limit is {1}")]
    ContextWindowExceeded(usize, usize),

    /// Unsupported operation
    #[error("Unsupported operation: {0}")]
    Unsupported(String),

    /// Internal error
    #[error("Internal error: {0}")]
    Internal(String),
}

/// Provider-specific errors
#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    /// Provider not registered
    #[error("Provider '{0}' not found")]
    NotFound(String),

    /// Invalid configuration
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    /// Initialization failed
    #[error("Failed to initialize provider: {0}")]
    InitializationFailed(String),

    /// API key missing
    #[error("API key required for provider '{0}'")]
    MissingApiKey(String),

    /// Other errors
    #[error("Provider error: {0}")]
    Other(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_llm_error_display() {
        let err = LLMError::Authentication("Invalid API key".to_string());
        assert!(err.to_string().contains("Authentication failed"));
    }

    #[test]
    fn test_provider_error_display() {
        let err = ProviderError::NotFound("test-provider".to_string());
        assert!(err.to_string().contains("not found"));
    }
}
