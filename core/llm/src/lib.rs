//! Core LLM abstraction layer
//!
//! This crate provides traits and types for interacting with various LLM providers
//! (OpenAI, Anthropic, Google, etc.) in a provider-agnostic way.

pub mod traits;
pub mod types;
pub mod registry;
pub mod transform;
pub mod stream;
pub mod features;

pub use traits::{LanguageModel, Provider, LLMError, ProviderError};
pub use types::{LLMConfig, LLMResponse, TokenUsage, FinishReason, StreamEvent};
pub use registry::ProviderRegistry;
pub use transform::MessageTransformer;
pub use stream::StreamResult;
pub use features::{ProviderFeature, ProviderFeatures, FeatureDetection, anthropic_features, openai_features, google_features, zai_features};

// Re-export types from the types crate
pub use agent_nexus_types::{Message, MessagePart, ToolCall, ToolResult};
