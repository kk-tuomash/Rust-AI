//! Core LLM abstraction layer
//!
//! This crate provides traits and types for interacting with various LLM providers
//! (OpenAI, Anthropic, Google, etc.) in a provider-agnostic way.

pub mod traits;
pub mod types;
pub mod registry;
pub mod transform;
pub mod stream;

pub use traits::{LanguageModel, Provider};
pub use types::*;
pub use registry::ProviderRegistry;
pub use transform::MessageTransformer;
pub use stream::{StreamEvent, StreamResult};
