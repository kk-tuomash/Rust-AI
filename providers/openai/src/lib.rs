//! OpenAI provider for Agent Nexus
//!
//! This crate provides an OpenAI model provider implementation
//! for Agent Nexus LLM abstraction layer.
//!
//! # Features
//!
//! - Support for GPT-4 Turbo, GPT-4, and GPT-3.5 Turbo models
//! - Retry logic with exponential backoff
//! - Rate limiting per OpenAI specifications
//! - Function calling support
//! - Streaming responses
//!
//! # Usage
//!
//! ```no_run
//! use agent_nexus_provider_openai::{OpenAIProvider, OpenAIModel};
//! use agent_nexus_core_llm::Provider;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let provider = OpenAIProvider::new("your-api-key");
//!
//!     // Create a language model instance
//!     let model = provider.create_model("gpt-4-turbo-preview", None).await?;
//!
//!     // Use the model...
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod model;
pub mod provider;
pub mod rate_limit;
pub mod retry;
pub mod types;

pub use client::{OpenAIClient, OpenAIConfig, OpenAIRequestError, parse_sse_event};
pub use model::OpenAILanguageModel;
pub use provider::OpenAIProvider;
pub use types::{
    OpenAIModel,
    OpenAIMessage,
    OpenAIMessageRole,
    OpenAIContent,
    OpenAITool,
    OpenAIFunctionDefinition,
    OpenAIToolCall,
    OpenAIFunctionCall,
    OpenAIRequest,
    OpenAIResponse,
    OpenAIChoice,
    OpenAIResponseMessage,
    OpenAIUsage,
    OpenAIStreamChunk,
    OpenAIStreamChoice,
    OpenAIStreamDelta,
    OpenAIStreamToolCall,
    OpenAIStreamFunction,
    OpenAIErrorResponse,
    OpenAIErrorDetail,
    API_BASE_URL,
    CHAT_ENDPOINT,
};
pub use rate_limit::{RateLimiter, RateLimits, OPENAI_RATE_LIMITS};
pub use retry::{RetryPolicy, RetryConfig, retry_with_backoff};

/// OpenAI provider version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn test_api_constants() {
        assert_eq!(API_BASE_URL, "https://api.openai.com/v1");
        assert_eq!(CHAT_ENDPOINT, "/chat/completions");
    }
}