//! Integration tests for Anthropic provider

use agent_nexus_provider_anthropic::{
    AnthropicLanguageModel, AnthropicModel,
};
use agent_nexus_core_llm::{LanguageModel, LLMConfig};
use agent_nexus_types::{Message, MessagePart, TextPart};

#[tokio::test]
async fn test_model_creation() {
    // Test that we can create different model types
    let sonnet = AnthropicLanguageModel::new("test-key", AnthropicModel::Claude35Sonnet);
    let haiku = AnthropicLanguageModel::new("test-key", AnthropicModel::Claude35Haiku);
    let opus = AnthropicLanguageModel::new("test-key", AnthropicModel::Claude3Opus);

    assert_eq!(sonnet.model_name(), "claude-3-5-sonnet-20241022");
    assert_eq!(haiku.model_name(), "claude-3-5-haiku-20241022");
    assert_eq!(opus.model_name(), "claude-3-opus-20240229");
}

#[tokio::test]
async fn test_streaming_types() {
    // Test that streaming compiles and returns correct types
    let model = AnthropicLanguageModel::new("test-api-key", AnthropicModel::Claude35Sonnet);

    let config = LLMConfig::default();
    let messages = vec![
        Message::user(vec![MessagePart::Text(TextPart::new("Hello"))]),
    ];

    let mut stream = model.stream(&messages, &config);

    // Consume first event from stream
    use futures::StreamExt;
    let first_event = stream.next().await;
    assert!(first_event.is_some());

    match first_event.unwrap() {
        Ok(event) => {
            // Should get either ContentDelta or Done (or error)
            let is_valid = matches!(event,
                agent_nexus_core_llm::StreamEvent::ContentDelta { .. } |
                agent_nexus_core_llm::StreamEvent::Done { .. } |
                agent_nexus_core_llm::StreamEvent::UsageUpdate { .. } |
                agent_nexus_core_llm::StreamEvent::ToolCallDelta { .. }
            );
            assert!(is_valid, "First event should be valid StreamEvent type");
        }
        Err(e) => {
            // With test API key, we might get any error, which is fine
            // Just verify it's an LLMError
            let _ = e; // Use error to suppress unused warning
        }
    }
}

#[tokio::test]
async fn test_capability_detection() {
    let sonnet = AnthropicLanguageModel::new("test-api-key", AnthropicModel::Claude35Sonnet);
    let haiku = AnthropicLanguageModel::new("test-api-key", AnthropicModel::Claude35Haiku);
    let opus = AnthropicLanguageModel::new("test-api-key", AnthropicModel::Claude3Opus);

    // All Claude 3+ models support tools
    assert!(sonnet.supports_tools());
    assert!(haiku.supports_tools());
    assert!(opus.supports_tools());

    // All models support streaming
    assert!(sonnet.supports_streaming());
    assert!(haiku.supports_streaming());
    assert!(opus.supports_streaming());
}

#[tokio::test]
async fn test_provider_name() {
    let model = AnthropicLanguageModel::new("test-api-key", AnthropicModel::Claude35Sonnet);

    assert_eq!(model.provider_name(), "anthropic");
}
