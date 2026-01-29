//! provider.rs - Anthropic Provider trait implementation

use std::sync::Arc;

use crate::model::AnthropicLanguageModel;
use crate::types::AnthropicModel;

use agent_nexus_core_llm::{Provider, ProviderError, LanguageModel};

/// Anthropic provider
#[derive(Clone)]
pub struct AnthropicProvider {
    /// API key
    api_key: String,
}

impl AnthropicProvider {
    /// Create a new Anthropic provider
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
        }
    }

    /// Get the API key
    pub fn api_key(&self) -> &str {
        &self.api_key
    }
}

#[async_trait::async_trait]
impl Provider for AnthropicProvider {
    async fn create_model(
        &self,
        model: &str,
        api_key: Option<&str>,
    ) -> Result<Box<dyn LanguageModel>, ProviderError> {
        // Parse model name
        let anthropic_model = AnthropicModel::from_str(model)
            .ok_or_else(|| ProviderError::InvalidConfig(format!("Unknown model: {}", model)))?;

        // Use provided API key or fall back to provider key
        let key = api_key.unwrap_or(&self.api_key);

        // Create the model
        let model = AnthropicLanguageModel::new(key, anthropic_model);

        Ok(Box::new(model))
    }

    async fn list_models(&self) -> Result<Vec<String>, ProviderError> {
        // Return all supported Anthropic models
        Ok(vec![
            AnthropicModel::Claude35Sonnet.as_str().to_string(),
            AnthropicModel::Claude35SonnetOriginal.as_str().to_string(),
            AnthropicModel::Claude35Haiku.as_str().to_string(),
            AnthropicModel::Claude3Opus.as_str().to_string(),
            AnthropicModel::Claude3Sonnet.as_str().to_string(),
            AnthropicModel::Claude3Haiku.as_str().to_string(),
        ])
    }

    fn name(&self) -> &str {
        "anthropic"
    }

    async fn is_available(&self) -> bool {
        // Check if API key is set
        !self.api_key.is_empty()
    }
}

impl AnthropicModel {
    /// Parse model name from string
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "claude-3-5-sonnet-20241022" => Some(Self::Claude35Sonnet),
            "claude-3-5-sonnet-20240620" => Some(Self::Claude35SonnetOriginal),
            "claude-3-5-haiku-20241022" => Some(Self::Claude35Haiku),
            "claude-3-opus-20240229" => Some(Self::Claude3Opus),
            "claude-3-sonnet-20240229" => Some(Self::Claude3Sonnet),
            "claude-3-haiku-20240307" => Some(Self::Claude3Haiku),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_anthropic_provider_creation() {
        let provider = AnthropicProvider::new("test-api-key");
        assert_eq!(provider.api_key(), "test-api-key");
        assert_eq!(provider.name(), "anthropic");
    }

    #[test]
    fn test_anthropic_model_from_str() {
        assert_eq!(
            AnthropicModel::from_str("claude-3-5-sonnet-20241022"),
            Some(AnthropicModel::Claude35Sonnet)
        );
        assert_eq!(
            AnthropicModel::from_str("claude-3-5-haiku-20241022"),
            Some(AnthropicModel::Claude35Haiku)
        );
        assert_eq!(
            AnthropicModel::from_str("unknown-model"),
            None
        );
    }

    #[tokio::test]
    async fn test_provider_is_available() {
        let provider = AnthropicProvider::new("test-api-key");
        assert!(provider.is_available().await);

        let empty_provider = AnthropicProvider::new("");
        assert!(!empty_provider.is_available().await);
    }

    #[tokio::test]
    async fn test_provider_list_models() {
        let provider = AnthropicProvider::new("test-api-key");
        let models = provider.list_models().await.unwrap();

        assert!(models.len() >= 6);
        assert!(models.contains(&"claude-3-5-sonnet-20241022".to_string()));
        assert!(models.contains(&"claude-3-5-haiku-20241022".to_string()));
    }

    #[tokio::test]
    async fn test_provider_create_model() {
        let provider = AnthropicProvider::new("test-api-key");
        let model_result = provider.create_model("claude-3-5-sonnet-20241022", None).await;

        assert!(model_result.is_ok());
        let model = model_result.unwrap();
        assert_eq!(model.model_name(), "claude-3-5-sonnet-20241022");
        assert_eq!(model.provider_name(), "anthropic");
    }

    #[tokio::test]
    async fn test_provider_create_model_invalid() {
        let provider = AnthropicProvider::new("test-api-key");
        let model_result = provider.create_model("unknown-model", None).await;

        assert!(model_result.is_err());
        assert!(matches!(
            model_result,
            Err(ProviderError::InvalidConfig(_))
        ));
    }
}
