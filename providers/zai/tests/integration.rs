//! Integration tests for Z.ai provider

use agent_nexus_provider_zai::{
    ZaiProvider, ZaiClient, ZaiModel,
    types::{ZaiMessage, ZaiMessageRole, ZaiContent},
};
use agent_nexus_core_llm::traits::Provider;

#[tokio::test]
async fn test_zai_model_from_str() {
    assert_eq!(
        "glm-4.7".parse::<ZaiModel>().unwrap(),
        ZaiModel::Glm4_7
    );
    assert_eq!("glm-4.6v".parse::<ZaiModel>().unwrap(), ZaiModel::Glm4_6v);
    assert_eq!(
        "glm-4.6b".parse::<ZaiModel>().unwrap(),
        ZaiModel::Glm4_6b
    );
}

#[tokio::test]
async fn test_zai_model_as_str() {
    assert_eq!(ZaiModel::Glm4_7.as_str(), "glm-4.7");
    assert_eq!(ZaiModel::Glm4_6v.as_str(), "glm-4.6v");
    assert_eq!(ZaiModel::Glm4_6b.as_str(), "glm-4.6b");
}

#[tokio::test]
async fn test_zai_model_context_window() {
    assert_eq!(ZaiModel::Glm4_7.context_window(), 128_000);
    assert_eq!(ZaiModel::Glm4_6v.context_window(), 128_000);
    assert_eq!(ZaiModel::Glm4_6b.context_window(), 128_000);
}

#[tokio::test]
async fn test_zai_model_as_str() {
    assert_eq!(ZaiModel::Glm4_7.as_str(), "glm-4.7");
    assert_eq!(ZaiModel::Glm4_6v.as_str(), "glm-4.6v");
    assert_eq!(ZaiModel::Glm4_6b.as_str(), "glm-4.6b");
}

#[tokio::test]
async fn test_zai_model_context_window() {
    assert_eq!(ZaiModel::Glm4_7.context_window(), 128_000);
    assert_eq!(ZaiModel::Glm4_6v.context_window(), 128_000);
    assert_eq!(ZaiModel::Glm4_6b.context_window(), 128_000);
}

#[tokio::test]
async fn test_provider_list_models() {
    let provider = ZaiProvider::new("test-api-key");
    let models = provider.list_models().await.unwrap();

    assert!(models.contains(&"glm-4.7".to_string()));
    assert!(models.contains(&"glm-4.6v".to_string()));
    assert!(models.contains(&"glm-4.6b".to_string()));
}

#[tokio::test]
async fn test_provider_name() {
    let provider = ZaiProvider::new("test-api-key");
    assert_eq!(provider.name(), "zai");
}

#[tokio::test]
async fn test_provider_is_available() {
    let provider = ZaiProvider::new("test-api-key");
    assert!(provider.is_available().await);

    let empty_provider = ZaiProvider::new("");
    assert!(!empty_provider.is_available().await);
}

#[tokio::test]
async fn test_provider_create_model_invalid() {
    let provider = ZaiProvider::new("test-api-key");
    let result = provider.create_model("invalid-model", None).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_provider_create_model_with_custom_api_key() {
    let provider = ZaiProvider::new("default-key");
    let result = provider.create_model("glm-4.7", Some("custom-key")).await;
    assert!(result.is_ok());

    let model = result.unwrap();
    assert_eq!(model.model_name(), "glm-4.7");
    assert_eq!(model.provider_name(), "zai");
}

#[tokio::test]
async fn test_capability_detection() {
    let provider = ZaiProvider::new("test-api-key");
    let model = provider.create_model("glm-4.7", None).await.unwrap();

    assert!(model.supports_tools());
    assert!(model.supports_streaming());
}

#[tokio::test]
async fn test_model_creation() {
    let provider = ZaiProvider::new("test-api-key");
    let model = provider.create_model("glm-4.7", None).await.unwrap();

    assert_eq!(model.model_name(), "glm-4.7");
    assert_eq!(model.provider_name(), "zai");
}

#[tokio::test]
async fn test_streaming_types() {
    // Test that streaming types compile correctly
    let _ = ZaiMessage {
        role: ZaiMessageRole::User,
        content: ZaiContent::String("test".to_string()),
        tool_calls: None,
        tool_call_id: None,
    };
}
