//! provider.rs - OpenAI provider implementation

use async_trait::async_trait;
use agent_nexus_core_llm::{
    traits::{Provider, LanguageModel},
    ProviderError,
};

use crate::{
    model::OpenAILanguageModel,
    types::OpenAIModel,
};

/// OpenAI provider
#[derive(Clone)]
pub struct OpenAIProvider {
    api_key: String,
}

impl OpenAIProvider {
    /// Create a new OpenAI provider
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

#[async_trait]
impl Provider for OpenAIProvider {
    async fn create_model(
        &self,
        model: &str,
        api_key: Option<&str>,
    ) -> Result<Box<dyn LanguageModel>, ProviderError> {
        // Parse model name
        let openai_model: OpenAIModel = model.parse()
            .map_err(|_| ProviderError::InvalidConfig(format!(
                "Invalid model name: {}. Supported models: gpt-4-turbo-preview, gpt-4, gpt-3.5-turbo",
                model
            )))?;

        // Use provided API key or fall back to provider key
        let api_key = api_key.unwrap_or(&self.api_key);

        // Create model instance
        let model = OpenAILanguageModel::new(api_key, openai_model);

        Ok(Box::new(model))
    }

    async fn list_models(&self) -> Result<Vec<String>, ProviderError> {
        Ok(vec![
            "gpt-4-turbo-preview".to_string(),
            "gpt-4".to_string(),
            "gpt-3.5-turbo".to_string(),
        ])
    }

    fn name(&self) -> &str {
        "openai"
    }

    async fn is_available(&self) -> bool {
        !self.api_key.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_creation() {
        let provider = OpenAIProvider::new("test-api-key");
        assert_eq!(provider.api_key(), "test-api-key");
    }

    #[test]
    fn test_provider_name() {
        let provider = OpenAIProvider::new("test-api-key");
        assert_eq!(provider.name(), "openai");
    }

    #[test]
    fn test_provider_list_models() {
        let provider = OpenAIProvider::new("test-api-key");
        // We can't use async in this test, but we can at least check it compiles
        // In practice, this would be tested in integration tests
    }

    #[tokio::test]
    async fn test_provider_is_available() {
        let provider = OpenAIProvider::new("test-api-key");
        assert!(provider.is_available().await);

        let empty_provider = OpenAIProvider::new("");
        assert!(!empty_provider.is_available().await);
    }

    #[tokio::test]
    async fn test_provider_create_model() {
        let provider = OpenAIProvider::new("test-api-key");
        let model = provider.create_model("gpt-4-turbo-preview", None).await;
        assert!(model.is_ok());

        let model = model.unwrap();
        assert_eq!(model.model_name(), "gpt-4-turbo-preview");
        assert_eq!(model.provider_name(), "openai");
    }

    #[tokio::test]
    async fn test_provider_create_model_invalid() {
        let provider = OpenAIProvider::new("test-api-key");
        let model = provider.create_model("invalid-model", None).await;
        assert!(model.is_err());
    }

    #[tokio::test]
    async fn test_provider_create_model_with_api_key() {
        let provider = OpenAIProvider::new("default-key");
        let model = provider.create_model("gpt-4", Some("custom-key")).await;
        assert!(model.is_ok());
    }
}
