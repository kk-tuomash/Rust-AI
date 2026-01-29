//! Provider registry for LLM providers

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

use super::traits::{LanguageModel, Provider, ProviderError};

/// Provider registry for managing multiple LLM providers
#[derive(Clone)]
pub struct ProviderRegistry {
    /// Registered providers
    providers: Arc<RwLock<HashMap<String, Arc<dyn Provider>>>>,

    /// Cached models
    models: Arc<RwLock<HashMap<String, Arc<dyn LanguageModel>>>>,
}

impl ProviderRegistry {
    /// Create a new provider registry
    pub fn new() -> Self {
        Self {
            providers: Arc::new(RwLock::new(HashMap::new())),
            models: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a provider
    pub async fn register(&self, provider: Arc<dyn Provider>) -> Result<(), ProviderError> {
        let name = provider.name().to_string();
        let mut providers = self.providers.write().await;
        providers.insert(name.clone(), provider);
        info!("Registered provider: {}", name);
        Ok(())
    }

    /// Get a provider by name
    pub async fn get_provider(&self, name: &str) -> Result<Arc<dyn Provider>, ProviderError> {
        let providers = self.providers.read().await;
        providers
            .get(name)
            .cloned()
            .ok_or_else(|| ProviderError::NotFound(name.to_string()))
    }

    /// List all registered providers
    pub async fn list_providers(&self) -> Vec<String> {
        let providers = self.providers.read().await;
        providers.keys().cloned().collect()
    }

    /// Create a language model instance
    ///
    /// # Arguments
    /// * `provider_name` - Name of the provider
    /// * `model_name` - Name of the model
    /// * `api_key` - Optional API key
    pub async fn create_model(
        &self,
        provider_name: &str,
        model_name: &str,
        api_key: Option<&str>,
    ) -> Result<Arc<dyn LanguageModel>, ProviderError> {
        let provider = self.get_provider(provider_name).await?;
        let boxed_model = provider.create_model(model_name, api_key).await?;
        // Convert Box<dyn LanguageModel> to Arc<dyn LanguageModel>
        let model: Arc<dyn LanguageModel> = Arc::from(boxed_model);
        Ok(model)
    }

    /// Get or create a model (with caching)
    pub async fn get_or_create_model(
        &self,
        provider_name: &str,
        model_name: &str,
        api_key: Option<&str>,
    ) -> Result<Arc<dyn LanguageModel>, ProviderError> {
        let cache_key = format!("{}:{}", provider_name, model_name);

        // Check cache
        {
            let models = self.models.read().await;
            if let Some(model) = models.get(&cache_key) {
                return Ok(model.clone());
            }
        }

        // Create and cache
        let model = self.create_model(provider_name, model_name, api_key).await?;
        let mut models = self.models.write().await;
        models.insert(cache_key.clone(), model.clone());
        info!("Created and cached model: {}", cache_key);

        Ok(model)
    }

    /// Remove a model from cache
    pub async fn remove_model(&self, provider_name: &str, model_name: &str) {
        let cache_key = format!("{}:{}", provider_name, model_name);
        let mut models = self.models.write().await;
        models.remove(&cache_key);
        info!("Removed model from cache: {}", cache_key);
    }

    /// Clear all cached models
    pub async fn clear_cache(&self) {
        let mut models = self.models.write().await;
        let count = models.len();
        models.clear();
        info!("Cleared {} cached models", count);
    }

    /// Check if a provider is available
    pub async fn is_provider_available(&self, name: &str) -> bool {
        match self.get_provider(name).await {
            Ok(provider) => provider.is_available().await,
            Err(_) => false,
        }
    }

    /// List available models for a provider
    pub async fn list_provider_models(
        &self,
        provider_name: &str,
    ) -> Result<Vec<String>, ProviderError> {
        let provider = self.get_provider(provider_name).await?;
        provider.list_models().await
    }
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_registry_creation() {
        let registry = ProviderRegistry::new();
        assert!(registry.list_providers().await.is_empty());
    }

    #[tokio::test]
    async fn test_provider_not_found() {
        let registry = ProviderRegistry::new();
        let result = registry.get_provider("nonexistent").await;
        assert!(result.is_err());
    }
}
