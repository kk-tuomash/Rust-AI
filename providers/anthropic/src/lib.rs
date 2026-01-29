//! Anthropic provider for Agent Nexus
//!
//! This crate provides an Anthropic Claude model provider implementation
//! for the Agent Nexus LLM abstraction layer.
//!
//! # Features
//!
//! - Support for Claude 3.5 Sonnet, 3.5 Haiku, and Claude 3 models
//! - Retry logic with exponential backoff
//! - Rate limiting per Anthropic specifications
//! - Tool calling support
//! - Prompt caching support
//! - Streaming responses
//! - Thinking tokens support (Claude 3.5 Sonnet)
//!
//! # Usage
//!
//! ```no_run
//! use agent_nexus_provider_anthropic::{AnthropicProvider, AnthropicModel};
//! use agent_nexus_core_llm::Provider;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let provider = AnthropicProvider::new("your-api-key");
//!
//!     // Create a language model instance
//!     let model = provider.create_model("claude-3-5-sonnet-20241022", None).await?;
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

pub use client::{
    AnthropicClient, AnthropicConfig, AnthropicRequestError,
    post_request, parse_sse_event, SSEEvent, SSEUsage,
};
pub use model::AnthropicLanguageModel;
pub use provider::AnthropicProvider;
pub use types::{
    AnthropicModel,
    AnthropicMessage,
    ContentBlock,
    MessageRole,
    ToolDefinition,
    CacheControl,
    Usage,
    StopReason,
    AnthropicResponse,
    AnthropicRequest,
    AnthropicErrorResponse,
    API_VERSION,
    API_BASE_URL,
    StreamDelta,
    StreamDeltaContent,
    StreamMessage,
    ImageSource,
};
pub use agent_nexus_types::MessagePart as NexusMessagePart;
pub use agent_nexus_types::ToolCall as NexusToolCall;
pub use rate_limit::{RateLimiter, RateLimits, ANTHROPIC_RATE_LIMITS};
pub use retry::{RetryPolicy, RetryConfig, retry_with_backoff};

// Re-export common types for convenience

/// Anthropic provider version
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
        assert_eq!(API_VERSION, "2023-06-01");
        assert_eq!(API_BASE_URL, "https://api.anthropic.com");
    }
}
