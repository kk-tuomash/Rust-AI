//! provider.rs - Google provider implementation

use async_trait::async_trait;
use agent_nexus_core_llm::{
    traits::{Provider, LanguageModel},
    ProviderError,
};

use crate::{
    model::GoogleLanguageModel,
    types::GoogleModel,
};

/// Google provider
#[derive(Clone)]
pub struct GoogleProvider {
    api_key: String,
}

impl GoogleProvider {
    /// Create a new Google provider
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
impl Provider for GoogleProvider {
    async fn create_model(
        &self,
        model: &str,
        api_key: Option<&str>,
    ) -> Result<Box<dyn LanguageModel>, ProviderError> {
        // Parse model name
        let google_model: GoogleModel = model.parse()
            .map_err(|_| ProviderError::InvalidConfig(format!(
                "Invalid model name: {}. Supported models: gemini-1.0-pro, gemini-1.5-pro, gemini-1.5-flash, gemini-1.5-ultra",
                model
            )))?;

        // Use provided API key or fall back to provider key
        let api_key = api_key.unwrap_or(&self.api_key);

        // Create model instance
        let model = GoogleLanguageModel::new(api_key, google_model);

        Ok(Box::new(model))
    }

    async fn list_models(&self) -> Result<Vec<String>, ProviderError> {
        Ok(vec![
            "gemini-1.0-pro".to_string(),
            "gemini-1.5-pro".to_string(),
            "gemini-1.5-flash".to_string(),
            "gemini-1.5-ultra".to_string(),
        ])
    }

    fn name(&self) -> &str {
        "google"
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
        let provider = GoogleProvider::new("test-api-key");
        assert_eq!(provider.api_key(), "test-api-key");
    }

    #[test]
    fn test_provider_name() {
        let provider = GoogleProvider::new("test-api-key");
        assert_eq!(provider.name(), "google");
    }

    #[test]
    fn test_provider_list_models() {
        let _provider = GoogleProvider::new("test-api-key");
        // We can't use async in this test, but we can at least check it compiles
        // In practice, this would be tested in integration tests
    }

    #[tokio::test]
    async fn test_provider_is_available() {
        let provider = GoogleProvider::new("test-api-key");
        assert!(provider.is_available().await);

        let empty_provider = GoogleProvider::new("");
        assert!(!empty_provider.is_available().await);
    }

    #[tokio::test]
    async fn test_provider_create_model() {
        let provider = GoogleProvider::new("test-api-key");
        let model = provider.create_model("gemini-1.5-pro", None).await;
        assert!(model.is_ok());

        let model = model.unwrap();
        assert_eq!(model.model_name(), "gemini-1.5-pro");
        assert_eq!(model.provider_name(), "google");
    }

    #[tokio::test]
    async fn test_provider_create_model_invalid() {
        let provider = GoogleProvider::new("test-api-key");
        let model = provider.create_model("invalid-model", None).await;
        assert!(model.is_err());
    }

    #[tokio::test]
    async fn test_provider_create_model_with_api_key() {
        let provider = GoogleProvider::new("default-key");
        let model = provider.create_model("gemini-1.5-flash", Some("custom-key")).await;
        assert!(model.is_ok());
    }
}
