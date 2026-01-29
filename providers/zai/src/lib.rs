//! Z.ai provider for Agent Nexus
//!
//! This crate provides an OpenAI-compatible provider implementation for Z.ai.
//! It supports chat completions, tool calling, and streaming responses.

pub mod client;
pub mod model;
pub mod provider;
pub mod rate_limit;
pub mod retry;
pub mod types;

pub use client::ZaiClient;
pub use model::ZaiLanguageModel;
pub use provider::ZaiProvider;
pub use types::{ZaiModel, API_BASE_URL, CODING_API_BASE_URL, CHAT_ENDPOINT};

/// Z.ai provider version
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
        assert_eq!(API_BASE_URL, "https://api.z.ai/api/paas/v4");
        assert_eq!(CODING_API_BASE_URL, "https://api.z.ai/api/coding/paas/v4");
        assert_eq!(CHAT_ENDPOINT, "/chat/completions");
    }

    #[test]
    fn test_zai_provider_supports_both_endpoints() {
        // Test that both general and coding endpoints are defined
        assert!(!API_BASE_URL.is_empty());
        assert!(!CODING_API_BASE_URL.is_empty());
        assert!(!CHAT_ENDPOINT.is_empty());
    }
}
