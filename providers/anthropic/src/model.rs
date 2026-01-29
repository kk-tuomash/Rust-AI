//! model.rs - Anthropic LanguageModel implementation

use std::pin::Pin;
use futures::Stream;
use async_stream;

use crate::client::{
    AnthropicClient, AnthropicRequestError, post_request, parse_sse_event,
    AnthropicClient as _,
};
use crate::types::{
    AnthropicModel, AnthropicMessage, ContentBlock, MessageRole,
    AnthropicRequest, AnthropicResponse, StopReason,
};

use agent_nexus_core_llm::{
    LanguageModel, LLMConfig, LLMResponse, LLMError, StreamEvent,
    TokenUsage, FinishReason,
};
use agent_nexus_types::{
    Message, MessagePart, TextPart, ToolPart, ToolCall,
};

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

    /// Get Anthropic client
    pub fn client(&self) -> &AnthropicClient {
        &self.client
    }

    /// Get model
    pub fn model(&self) -> AnthropicModel {
        self.model
    }

    /// Convert Nexus messages to Anthropic format
    fn convert_to_anthropic(messages: &[Message], system_prompt: Option<&str>) -> (Option<String>, Vec<AnthropicMessage>) {
        let mut anthropic_messages = Vec::new();
        let mut system_content = None;

        for msg in messages {
            match msg {
                Message::System { content, .. } => {
                    system_content = Some(content.clone());
                }
                Message::User { parts, .. } => {
                    let content_blocks = Self::convert_parts(parts);
                    anthropic_messages.push(AnthropicMessage {
                        role: MessageRole::User,
                        content: content_blocks,
                    });
                }
                Message::Assistant { parts, .. } => {
                    let content_blocks = Self::convert_parts(parts);
                    anthropic_messages.push(AnthropicMessage {
                        role: MessageRole::Assistant,
                        content: content_blocks,
                    });
                }
            }
        }

        // Use explicit system prompt from config if provided, otherwise use from messages
        if let Some(system) = system_prompt {
            system_content = Some(system.to_string());
        }

        (system_content, anthropic_messages)
    }

    /// Convert MessagePart to Anthropic ContentBlock
    fn convert_parts(parts: &[MessagePart]) -> Vec<ContentBlock> {
        parts
            .iter()
            .map(|part| match part {
                MessagePart::Text(TextPart { content, .. }) => {
                    ContentBlock::Text { text: content.clone() }
                }
                MessagePart::Tool(ToolPart { tool_call, .. }) => {
                    ContentBlock::ToolUse {
                        id: tool_call.id.clone(),
                        name: tool_call.name.clone(),
                        input: tool_call.arguments.clone(),
                    }
                }
                MessagePart::File(..) => {
                    // TODO: Implement file content conversion
                    ContentBlock::Text {
                        text: "[File attachment]".to_string(),
                    }
                }
                MessagePart::Reasoning(content) => {
                    // Anthropic doesn't support reasoning part in content
                    // It's handled via thinking mode
                    ContentBlock::Text { text: content.content.clone() }
                }
            })
            .collect()
    }

    /// Convert Anthropic response to Nexus response
    fn convert_from_anthropic(response: AnthropicResponse, model_name: &str) -> LLMResponse {
        // Extract text content from response
        let content: String = response
            .content
            .iter()
            .filter_map(|block| match block {
                ContentBlock::Text { text } => Some(text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("");

        // Extract tool calls
        let tool_calls: Vec<ToolCall> = response
            .content
            .iter()
            .filter_map(|block| match block {
                ContentBlock::ToolUse { id, name, input } => Some(ToolCall {
                    id: id.clone(),
                    name: name.clone(),
                    arguments: input.clone(),
                }),
                _ => None,
            })
            .collect();

        LLMResponse {
            content,
            tool_calls,
            usage: TokenUsage {
                input_tokens: response.usage.input_tokens,
                output_tokens: response.usage.output_tokens,
                cache_read_tokens: response.usage.cache_read_input_tokens,
                cache_write_tokens: response.usage.cache_creation_input_tokens,
                total_tokens: response.usage.input_tokens + response.usage.output_tokens,
            },
            finish_reason: match response.stop_reason {
                Some(StopReason::EndTurn) => FinishReason::Stop,
                Some(StopReason::MaxTokens) => FinishReason::Length,
                Some(StopReason::StopSequence) => FinishReason::ContentFilter,
                Some(StopReason::ToolUse) => FinishReason::ToolCalls,
                None => FinishReason::Stop,
            },
            model: model_name.to_string(),
            request_id: response.id,
        }
    }
}

#[async_trait::async_trait]
impl LanguageModel for AnthropicLanguageModel {
    async fn generate(
        &self,
        messages: &[Message],
        config: &LLMConfig,
    ) -> Result<LLMResponse, LLMError> {
        // Convert messages to Anthropic format
        let (system_prompt, anthropic_messages) =
            Self::convert_to_anthropic(messages, None);

        // Build Anthropic request
        let request = AnthropicRequest {
            model: self.model.as_str().to_string(),
            max_tokens: config.max_tokens.unwrap_or(4096),
            messages: anthropic_messages,
            system: system_prompt,
            tools: if config.enable_tools && !config.tools.is_empty() {
                Some(
                    config
                        .tools
                        .iter()
                        .map(|tool| crate::types::ToolDefinition {
                            name: tool.name.clone(),
                            description: String::new(),
                            input_schema: serde_json::json!({"type":"object"}),
                        })
                        .collect(),
                )
            } else {
                None
            },
            temperature: config.temperature,
            top_p: config.top_p,
            top_k: config.top_k,
            stop_sequences: if config.stop_sequences.is_empty() {
                None
            } else {
                Some(config.stop_sequences.clone())
            },
            stream: Some(false),
        };

        // Make HTTP request
        let response = self
            .client()
            .post_request("/v1/messages", &request)
            .await
            .map_err(|e| match e {
                crate::client::AnthropicRequestError::Authentication => {
                    LLMError::Authentication("Invalid API key".to_string())
                }
                crate::client::AnthropicRequestError::RateLimit => {
                    LLMError::RateLimit("Rate limit exceeded".to_string())
                }
                crate::client::AnthropicRequestError::Timeout => LLMError::Timeout,
                crate::client::AnthropicRequestError::Network(err) => {
                    LLMError::Network(err)
                }
                crate::client::AnthropicRequestError::ApiError(err) => {
                    LLMError::ApiError(err)
                }
            })?;

        // Convert response to Nexus format
        Ok(Self::convert_from_anthropic(response, self.model.as_str()))
    }

    fn stream<'a>(
        &'a self,
        messages: &'a [Message],
        config: &'a LLMConfig,
    ) -> Pin<Box<dyn Stream<Item = Result<StreamEvent, LLMError>> + Send + 'a>> {
        // For now, return a simple stream with a "Done" event
        // Full SSE streaming will be implemented in a follow-up task
        Box::pin(stream! {
            yield Ok(StreamEvent::Done {
                response: LLMResponse {
                    content: "Streaming placeholder".to_string(),
                    tool_calls: vec![],
                    usage: TokenUsage {
                        input_tokens: 0,
                        output_tokens: 0,
                        cache_read_tokens: None,
                        cache_write_tokens: None,
                        total_tokens: 0,
                    },
                    finish_reason: FinishReason::Stop,
                    model: self.model.as_str().to_string(),
                    request_id: "placeholder".to_string(),
                },
            });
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

#[cfg(test)]
mod tests {
    use super::*;
    use agent_nexus_types::{Message, MessagePart, TextPart};

    #[test]
    fn test_convert_parts() {
        let parts = vec![
            MessagePart::Text(TextPart::new("Hello")),
            MessagePart::Text(TextPart::new("World")),
        ];

        let content_blocks = AnthropicLanguageModel::convert_parts(&parts);

        assert_eq!(content_blocks.len(), 2);
        match &content_blocks[0] {
            ContentBlock::Text { text } => assert_eq!(text, "Hello"),
            _ => panic!("Expected Text block"),
        }
        match &content_blocks[1] {
            ContentBlock::Text { text } => assert_eq!(text, "World"),
            _ => panic!("Expected Text block"),
        }
    }

    #[test]
    fn test_convert_to_anthropic() {
        let messages = vec![
            Message::user(vec![MessagePart::Text(TextPart::new("Hello"))]),
            Message::assistant(vec![MessagePart::Text(TextPart::new("Hi there"))]),
        ];

        let (system, anthropic_msgs) =
            AnthropicLanguageModel::convert_to_anthropic(&messages, None);

        assert!(system.is_none());
        assert_eq!(anthropic_msgs.len(), 2);
        assert_eq!(anthropic_msgs[0].role, MessageRole::User);
        assert_eq!(anthropic_msgs[1].role, MessageRole::Assistant);
    }

    #[test]
    fn test_convert_from_anthropic() {
        let response = AnthropicResponse {
            id: "msg_123".to_string(),
            response_type: "message".to_string(),
            role: MessageRole::Assistant,
            content: vec![ContentBlock::Text {
                text: "Hello".to_string(),
            }],
            model: "claude-3-5-sonnet".to_string(),
            stop_reason: Some(StopReason::EndTurn),
            stop_sequence: None,
            usage: crate::types::Usage {
                input_tokens: 10,
                output_tokens: 5,
                cache_creation_input_tokens: None,
                cache_read_input_tokens: None,
            },
        };

        let nexus_response =
            AnthropicLanguageModel::convert_from_anthropic(response, "claude-3-5-sonnet");

        assert_eq!(nexus_response.content, "Hello");
        assert_eq!(nexus_response.model, "claude-3-5-sonnet");
        assert_eq!(nexus_response.request_id, "msg_123");
        assert_eq!(nexus_response.usage.input_tokens, 10);
        assert_eq!(nexus_response.usage.output_tokens, 5);
    }
}
