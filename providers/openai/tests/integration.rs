//! Integration tests for OpenAI provider

use agent_nexus_provider_openai::{OpenAIProvider, OpenAIModel, OpenAILanguageModel};
use agent_nexus_core_llm::{Provider, LanguageModel, LLMConfig};
use agent_nexus_types::{Message, MessagePart, TextPart};
use futures::StreamExt;

#[tokio::test]
async fn test_model_creation() {
    let provider = OpenAIProvider::new("test-api-key");

    // Test GPT-4 Turbo
    let model = provider.create_model("gpt-4-turbo-preview", None).await.unwrap();
    assert_eq!(model.model_name(), "gpt-4-turbo-preview");
    assert_eq!(model.provider_name(), "openai");
    assert!(model.supports_tools());
    assert!(model.supports_streaming());

    // Test GPT-4
    let model = provider.create_model("gpt-4", None).await.unwrap();
    assert_eq!(model.model_name(), "gpt-4");

    // Test GPT-3.5 Turbo
    let model = provider.create_model("gpt-3.5-turbo", None).await.unwrap();
    assert_eq!(model.model_name(), "gpt-3.5-turbo");
}

#[tokio::test]
async fn test_streaming_types() {
    let model = OpenAILanguageModel::new("test-key", OpenAIModel::GPT4Turbo);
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
    let gpt4_turbo = OpenAILanguageModel::new("test-key", OpenAIModel::GPT4Turbo);
    let gpt4 = OpenAILanguageModel::new("test-key", OpenAIModel::GPT4);
    let gpt35 = OpenAILanguageModel::new("test-key", OpenAIModel::GPT35Turbo);

    // All models should support tools
    assert!(gpt4_turbo.supports_tools());
    assert!(gpt4.supports_tools());
    assert!(gpt35.supports_tools());

    // All models should support streaming
    assert!(gpt4_turbo.supports_streaming());
    assert!(gpt4.supports_streaming());
    assert!(gpt35.supports_streaming());
}

#[tokio::test]
async fn test_provider_name() {
    let provider = OpenAIProvider::new("test-api-key");
    assert_eq!(provider.name(), "openai");
}

#[tokio::test]
async fn test_provider_list_models() {
    let provider = OpenAIProvider::new("test-api-key");
    let models = provider.list_models().await.unwrap();

    assert!(models.contains(&"gpt-4-turbo-preview".to_string()));
    assert!(models.contains(&"gpt-4".to_string()));
    assert!(models.contains(&"gpt-3.5-turbo".to_string()));
    assert_eq!(models.len(), 3);
}

#[tokio::test]
async fn test_provider_is_available() {
    let provider = OpenAIProvider::new("test-api-key");
    assert!(provider.is_available().await);

    let empty_provider = OpenAIProvider::new("");
    assert!(!empty_provider.is_available().await);
}

#[tokio::test]
async fn test_provider_create_model_with_custom_api_key() {
    let provider = OpenAIProvider::new("default-key");
    let model = provider.create_model("gpt-4", Some("custom-key")).await.unwrap();
    assert_eq!(model.model_name(), "gpt-4");
    assert_eq!(model.provider_name(), "openai");
}

#[tokio::test]
async fn test_provider_create_model_invalid() {
    let provider = OpenAIProvider::new("test-api-key");
    let result = provider.create_model("invalid-model", None).await;
    assert!(result.is_err());
}

#[test]
fn test_openai_model_as_str() {
    assert_eq!(OpenAIModel::GPT4Turbo.as_str(), "gpt-4-turbo-preview");
    assert_eq!(OpenAIModel::GPT4.as_str(), "gpt-4");
    assert_eq!(OpenAIModel::GPT35Turbo.as_str(), "gpt-3.5-turbo");
}

#[test]
fn test_openai_model_from_str() {
    assert_eq!(
        "gpt-4-turbo-preview".parse::<OpenAIModel>().unwrap(),
        OpenAIModel::GPT4Turbo
    );
    assert_eq!(
        "gpt-4".parse::<OpenAIModel>().unwrap(),
        OpenAIModel::GPT4
    );
    assert_eq!(
        "gpt-3.5-turbo".parse::<OpenAIModel>().unwrap(),
        OpenAIModel::GPT35Turbo
    );
    assert!("invalid-model".parse::<OpenAIModel>().is_err());
}

#[test]
fn test_openai_model_context_window() {
    assert_eq!(OpenAIModel::GPT4Turbo.context_window(), 128_000);
    assert_eq!(OpenAIModel::GPT4.context_window(), 8_192);
    assert_eq!(OpenAIModel::GPT35Turbo.context_window(), 16_385);
}
