//! model.rs - Anthropic LanguageModel implementation (Stub)

use std::pin::Pin;
use futures::Stream;

use crate::client::AnthropicClient;
use crate::types::AnthropicModel;

use agent_nexus_core_llm::{
    LanguageModel, LLMConfig, LLMResponse, LLMError, StreamEvent,
};
use agent_nexus_types::{Message};

/// Anthropic language model
#[derive(Clone)]
pub struct AnthropicLanguageModel {
    /// Anthropic client
    client: AnthropicClient,

    /// Model
    model: AnthropicModel,
}

impl AnthropicLanguageModel {
    /// Create a new Anthropic language model
    pub fn new(api_key: impl Into<String>, model: AnthropicModel) -> Self {
        Self {
            client: AnthropicClient::new(api_key),
            model,
        }
    }

    /// Create with custom configuration
    pub fn with_config(
        api_key: impl Into<String>,
        model: AnthropicModel,
        config: crate::client::AnthropicConfig,
    ) -> Self {
        Self {
            client: AnthropicClient::with_config(api_key, config),
            model,
        }
    }

    /// Get the Anthropic client
    pub fn client(&self) -> &AnthropicClient {
        &self.client
    }

    /// Get the model
    pub fn model(&self) -> AnthropicModel {
        self.model
    }
}

#[async_trait::async_trait]
impl LanguageModel for AnthropicLanguageModel {
    async fn generate(
        &self,
        _messages: &[Message],
        _config: &LLMConfig,
    ) -> Result<LLMResponse, LLMError> {
        // Stub implementation - to be completed
        Err(LLMError::Internal("Not yet implemented".to_string()))
    }

    fn stream<'a>(
        &'a self,
        _messages: &'a [Message],
        _config: &'a LLMConfig,
    ) -> Pin<Box<dyn Stream<Item = Result<StreamEvent, LLMError>> + Send + 'a>> {
        Box::pin(async_stream::stream! {
            yield Err(LLMError::Internal("Not yet implemented".to_string()));
        })
    }

    fn model_name(&self) -> &str {
        self.model.as_str()
    }

    fn provider_name(&self) -> &str {
        "anthropic"
    }

    fn supports_tools(&self) -> bool {
        self.model.supports_tools()
    }

    fn supports_streaming(&self) -> bool {
        true
    }
}
