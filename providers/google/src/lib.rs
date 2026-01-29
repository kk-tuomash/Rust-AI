//! Google provider for Agent Nexus
//!
//! This crate provides a Google Gemini model provider implementation
//! for Agent Nexus LLM abstraction layer.
//!
//! # Features
//!
//! - Support for Gemini 1.0 Pro, 1.5 Pro, 1.5 Flash, and 1.5 Ultra models
//! - Retry logic with exponential backoff
//! - Rate limiting per Google specifications
//! - Function calling support
//! - Streaming responses
//!
//! # Usage
//!
//! ```no_run
//! use agent_nexus_provider_google::{GoogleProvider, GoogleModel};
//! use agent_nexus_core_llm::Provider;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let provider = GoogleProvider::new("your-api-key");
//!
//!     // Create a language model instance
//!     let model = provider.create_model("gemini-1.5-pro", None).await?;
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

pub use client::{GoogleClient, GoogleConfig, GoogleRequestError, parse_sse_event};
pub use model::GoogleLanguageModel;
pub use provider::GoogleProvider;
pub use types::{
    GoogleModel,
    GoogleMessage,
    GoogleContent,
    GoogleContentPart,
    GoogleTool,
    GoogleFunctionDeclaration,
    GoogleGenerationConfig,
    GoogleRequest,
    GoogleResponse,
    GoogleCandidate,
    GoogleUsageMetadata,
    GoogleStreamChunk,
    GoogleFunctionCall,
    GoogleFunctionResponse,
    GoogleErrorResponse,
    GoogleErrorDetail,
    API_BASE_URL,
};
pub use rate_limit::{RateLimiter, RateLimits, GOOGLE_RATE_LIMITS};
pub use retry::{RetryPolicy, RetryConfig, retry_with_backoff};

/// Google provider version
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
        assert_eq!(API_BASE_URL, "https://generativelanguage.googleapis.com/v1beta");
    }
}
