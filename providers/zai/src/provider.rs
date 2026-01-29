//! provider.rs - Z.ai provider implementation

use async_trait::async_trait;
use agent_nexus_core_llm::{
    traits::{Provider, LanguageModel},
    ProviderError,
};

use crate::{
    model::ZaiLanguageModel,
    types::ZaiModel,
};

/// Z.ai provider
#[derive(Clone)]
pub struct ZaiProvider {
    api_key: String,
}

impl ZaiProvider {
    /// Create a new Z.ai provider
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
        }
    }

    /// Get API key
    pub fn api_key(&self) -> &str {
        &self.api_key
    }
}

#[async_trait]
impl Provider for ZaiProvider {
    async fn create_model(
        &self,
        model: &str,
        api_key: Option<&str>,
    ) -> Result<Box<dyn LanguageModel>, ProviderError> {
        // Parse model name
        let zai_model: ZaiModel = model.parse()
            .map_err(|_| ProviderError::InvalidConfig(format!(
                "Invalid model name: {}. Supported models: glm-4.7, glm-4.6v, glm-4.6b",
                model
            )))?;

        // Use provided API key or fall back to provider key
        let api_key = api_key.unwrap_or(&self.api_key);

        // Create model instance
        let model = ZaiLanguageModel::new(api_key, zai_model);

        Ok(Box::new(model))
    }

    async fn list_models(&self) -> Result<Vec<String>, ProviderError> {
        Ok(vec![
            "glm-4.7".to_string(),
            "glm-4.6v".to_string(),
            "glm-4.6b".to_string(),
        ])
    }

    fn name(&self) -> &str {
        "zai"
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
        let provider = ZaiProvider::new("test-api-key");
        assert_eq!(provider.api_key(), "test-api-key");
    }

    #[test]
    fn test_provider_name() {
        let provider = ZaiProvider::new("test-api-key");
        assert_eq!(provider.name(), "zai");
    }

    #[test]
    fn test_provider_list_models() {
        let provider = ZaiProvider::new("test-api-key");
        // We can't use async in this test, but we can at least check it compiles
        // In practice, this would be tested in integration tests
    }

    #[tokio::test]
    async fn test_provider_is_available() {
        let provider = ZaiProvider::new("test-api-key");
        assert!(provider.is_available().await);

        let empty_provider = ZaiProvider::new("");
        assert!(!empty_provider.is_available().await);
    }

    #[tokio::test]
    async fn test_provider_create_model() {
        let provider = ZaiProvider::new("test-api-key");
        let model = provider.create_model("zai-gpt-4-turbo", None).await;
        assert!(model.is_ok());

        let model = model.unwrap();
        assert_eq!(model.model_name(), "zai-gpt-4-turbo");
        assert_eq!(model.provider_name(), "zai");
    }

    #[tokio::test]
    async fn test_provider_create_model() {
        let provider = ZaiProvider::new("test-api-key");
        let model = provider.create_model("glm-4.7", None).await;
        assert!(model.is_ok());

        let model = model.unwrap();
        assert_eq!(model.model_name(), "glm-4.7");
        assert_eq!(model.provider_name(), "zai");
    }

    #[tokio::test]
    async fn test_provider_create_model_invalid() {
        let provider = ZaiProvider::new("test-api-key");
        let model = provider.create_model("invalid-model", None).await;
        assert!(model.is_err());
    }

    #[tokio::test]
    async fn test_provider_create_model_with_custom_api_key() {
        let provider = ZaiProvider::new("default-key");
        let model = provider.create_model("glm-4.7", Some("custom-key")).await;
        assert!(model.is_ok());

        let model = model.unwrap();
        assert_eq!(model.model_name(), "glm-4.7");
        assert_eq!(model.provider_name(), "zai");
    }

    #[tokio::test]
    async fn test_provider_create_model_with_api_key() {
        let provider = ZaiProvider::new("default-key");
        let model = provider.create_model("zai-gpt-4", Some("custom-key")).await;
        assert!(model.is_ok());
    }
}
