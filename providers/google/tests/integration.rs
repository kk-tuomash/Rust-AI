//! Integration tests for Google provider

use agent_nexus_provider_google::{GoogleProvider, GoogleModel, GoogleLanguageModel};
use agent_nexus_core_llm::{Provider, LanguageModel, LLMConfig};
use agent_nexus_types::{Message, MessagePart, TextPart};
use futures::StreamExt;

#[tokio::test]
async fn test_model_creation() {
    let provider = GoogleProvider::new("test-api-key");

    // Test Gemini 1.5 Pro
    let model = provider.create_model("gemini-1.5-pro", None).await.unwrap();
    assert_eq!(model.model_name(), "gemini-1.5-pro");
    assert_eq!(model.provider_name(), "google");
    assert!(model.supports_tools());
    assert!(model.supports_streaming());

    // Test Gemini 1.0 Pro
    let model = provider.create_model("gemini-1.0-pro", None).await.unwrap();
    assert_eq!(model.model_name(), "gemini-1.0-pro");

    // Test Gemini 1.5 Flash
    let model = provider.create_model("gemini-1.5-flash", None).await.unwrap();
    assert_eq!(model.model_name(), "gemini-1.5-flash");

    // Test Gemini 1.5 Ultra
    let model = provider.create_model("gemini-1.5-ultra", None).await.unwrap();
    assert_eq!(model.model_name(), "gemini-1.5-ultra");
}

#[tokio::test]
async fn test_streaming_types() {
    let model = GoogleLanguageModel::new("test-key", GoogleModel::Gemini15Pro);
    let config = LLMConfig::default();
    let messages = vec![
        Message::user(vec![MessagePart::Text(TextPart::new("Hello, world!"))])
    ];

    // Get stream
    let mut stream = model.stream(&messages, &config);

    // We can't test actual streaming without a real API key,
    // but we can verify that stream can be created
    let first_event = stream.next().await;
    assert!(first_event.is_some());
}

#[tokio::test]
async fn test_capability_detection() {
    let gemini_15_pro = GoogleLanguageModel::new("test-key", GoogleModel::Gemini15Pro);
    let gemini_10_pro = GoogleLanguageModel::new("test-key", GoogleModel::Gemini10Pro);
    let gemini_15_flash = GoogleLanguageModel::new("test-key", GoogleModel::Gemini15Flash);
    let gemini_15_ultra = GoogleLanguageModel::new("test-key", GoogleModel::Gemini15Ultra);

    // All models should support tools
    assert!(gemini_15_pro.supports_tools());
    assert!(gemini_10_pro.supports_tools());
    assert!(gemini_15_flash.supports_tools());
    assert!(gemini_15_ultra.supports_tools());

    // All models should support streaming
    assert!(gemini_15_pro.supports_streaming());
    assert!(gemini_10_pro.supports_streaming());
    assert!(gemini_15_flash.supports_streaming());
    assert!(gemini_15_ultra.supports_streaming());
}

#[tokio::test]
async fn test_provider_name() {
    let provider = GoogleProvider::new("test-api-key");
    assert_eq!(provider.name(), "google");
}

#[tokio::test]
async fn test_provider_list_models() {
    let provider = GoogleProvider::new("test-api-key");
    let models = provider.list_models().await.unwrap();

    assert!(models.contains(&"gemini-1.0-pro".to_string()));
    assert!(models.contains(&"gemini-1.5-pro".to_string()));
    assert!(models.contains(&"gemini-1.5-flash".to_string()));
    assert!(models.contains(&"gemini-1.5-ultra".to_string()));
    assert_eq!(models.len(), 4);
}

#[tokio::test]
async fn test_provider_is_available() {
    let provider = GoogleProvider::new("test-api-key");
    assert!(provider.is_available().await);

    let empty_provider = GoogleProvider::new("");
    assert!(!empty_provider.is_available().await);
}

#[tokio::test]
async fn test_provider_create_model_with_custom_api_key() {
    let provider = GoogleProvider::new("default-key");
    let model = provider.create_model("gemini-1.5-flash", Some("custom-key")).await.unwrap();
    assert_eq!(model.model_name(), "gemini-1.5-flash");
    assert_eq!(model.provider_name(), "google");
}

#[tokio::test]
async fn test_provider_create_model_invalid() {
    let provider = GoogleProvider::new("test-api-key");
    let result = provider.create_model("invalid-model", None).await;
    assert!(result.is_err());
}

#[test]
fn test_google_model_as_str() {
    assert_eq!(GoogleModel::Gemini10Pro.as_str(), "gemini-1.0-pro");
    assert_eq!(GoogleModel::Gemini15Pro.as_str(), "gemini-1.5-pro");
    assert_eq!(GoogleModel::Gemini15Flash.as_str(), "gemini-1.5-flash");
    assert_eq!(GoogleModel::Gemini15Ultra.as_str(), "gemini-1.5-ultra");
}

#[test]
fn test_google_model_from_str() {
    assert_eq!(
        "gemini-1.0-pro".parse::<GoogleModel>().unwrap(),
        GoogleModel::Gemini10Pro
    );
    assert_eq!(
        "gemini-1.5-pro".parse::<GoogleModel>().unwrap(),
        GoogleModel::Gemini15Pro
    );
    assert_eq!(
        "gemini-1.5-flash".parse::<GoogleModel>().unwrap(),
        GoogleModel::Gemini15Flash
    );
    assert_eq!(
        "gemini-1.5-ultra".parse::<GoogleModel>().unwrap(),
        GoogleModel::Gemini15Ultra
    );
    assert!("invalid-model".parse::<GoogleModel>().is_err());
}

#[test]
fn test_google_model_context_window() {
    assert_eq!(GoogleModel::Gemini10Pro.context_window(), 32_768);
    assert_eq!(GoogleModel::Gemini15Pro.context_window(), 1_000_000);
    assert_eq!(GoogleModel::Gemini15Flash.context_window(), 1_000_000);
    assert_eq!(GoogleModel::Gemini15Ultra.context_window(), 1_000_000);
}
