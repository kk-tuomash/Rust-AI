//! model.rs - Z.ai LanguageModel implementation

use async_trait::async_trait;
use agent_nexus_core_llm::{
    traits::LanguageModel,
    types::{LLMConfig, LLMResponse, StreamEvent, TokenUsage, FinishReason},
    LLMError,
};
use agent_nexus_types::{Message, MessagePart, ToolCall};
use std::pin::Pin;
use futures::{Stream, StreamExt};

use crate::{
    client::ZaiClient,
    types::{
        ZaiModel, ZaiRequest, ZaiResponse, ZaiMessage,
        ZaiMessageRole, ZaiContent, ZaiTool,
    },
};

/// Z.ai Language Model implementation
pub struct ZaiLanguageModel {
    /// Z.ai HTTP client
    client: ZaiClient,

    /// Model identifier
    model: ZaiModel,
}

impl ZaiLanguageModel {
    /// Create a new Z.ai language model
    pub fn new(api_key: impl Into<String>, model: ZaiModel) -> Self {
        let client = ZaiClient::new(api_key);
        Self { client, model }
    }

    /// Get Z.ai client
    pub fn client(&self) -> &ZaiClient {
        &self.client
    }

    /// Get Z.ai model
    pub fn model(&self) -> ZaiModel {
        self.model
    }

    /// Convert Nexus messages to Z.ai messages
    fn convert_messages(&self, messages: &[Message]) -> Vec<ZaiMessage> {
        messages
            .iter()
            .map(|msg| self.convert_message(msg))
            .collect()
    }

    /// Convert a single Nexus message to Z.ai message
    fn convert_message(&self, message: &Message) -> ZaiMessage {
        match message {
            Message::System { content, .. } => ZaiMessage {
                role: ZaiMessageRole::System,
                content: ZaiContent::String(content.clone()),
                tool_calls: None,
                tool_call_id: None,
            },
            Message::User { parts, .. } => self.convert_parts_to_message(ZaiMessageRole::User, parts),
            Message::Assistant { parts, .. } => self.convert_parts_to_message(ZaiMessageRole::Assistant, parts),
        }
    }

    /// Convert message parts to Z.ai message
    fn convert_parts_to_message(&self, role: ZaiMessageRole, parts: &[MessagePart]) -> ZaiMessage {
        // Extract text content
        let content: Vec<String> = parts
            .iter()
            .filter_map(|part| {
                if let MessagePart::Text(text_part) = part {
                    Some(text_part.content.clone())
                } else {
                    None
                }
            })
            .collect();

        let content = content.join("\n");

        // Extract tool calls (for assistant messages)
        let tool_calls = if role == ZaiMessageRole::Assistant {
            parts
                .iter()
                .filter_map(|part| {
                    if let MessagePart::Tool(tool_part) = part {
                        Some(convert_tool_call(&tool_part.tool_call))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        } else {
            vec![]
        };

        ZaiMessage {
            role,
            content: ZaiContent::String(content),
            tool_calls: if tool_calls.is_empty() { None } else { Some(tool_calls) },
            tool_call_id: None,
        }
    }

    /// Apply LLMConfig to Z.ai request
    fn apply_config(&self, mut request: ZaiRequest, config: &LLMConfig) -> ZaiRequest {
        if let Some(temp) = config.temperature {
            request.temperature = Some(temp);
        }
        if let Some(max_tokens) = config.max_tokens {
            request.max_tokens = Some(max_tokens);
        }
        if let Some(top_p) = config.top_p {
            request.top_p = Some(top_p);
        }
        if !config.stop_sequences.is_empty() {
            request.stop = config.stop_sequences.clone();
        }

        request
    }

    /// Convert Nexus tools to Z.ai tools
    fn convert_tools(&self, tools: &[ToolCall]) -> Vec<ZaiTool> {
        // Note: This is a simplified conversion
        // In a full implementation, you'd need ToolMetadata to properly convert
        // For now, we create basic tool definitions
        tools
            .iter()
            .map(|tool| {
                ZaiTool::new(
                    &tool.name,
                    format!("Tool: {}", tool.name),
                    tool.arguments.clone(),
                )
            })
            .collect()
    }

    /// Convert Z.ai response to LLMResponse
    fn convert_response(&self, zai_response: ZaiResponse) -> LLMResponse {
        let choice = zai_response.choices.first().unwrap();

        LLMResponse {
            content: choice.message.content.clone().unwrap_or_default(),
            tool_calls: choice
                .message
                .tool_calls
                .as_ref()
                .map(|calls| {
                    calls.iter()
                        .filter_map(|call| convert_zai_tool_call(call))
                        .collect()
                })
                .unwrap_or_default(),
            usage: TokenUsage {
                input_tokens: zai_response.usage.prompt_tokens,
                output_tokens: zai_response.usage.completion_tokens,
                cache_read_tokens: None,
                cache_write_tokens: None,
                total_tokens: zai_response.usage.total_tokens,
            },
            finish_reason: convert_finish_reason(&choice.finish_reason),
            model: zai_response.model,
            request_id: zai_response.id,
        }
    }
}

/// Convert Nexus ToolCall to Z.ai tool call
fn convert_tool_call(tool_call: &ToolCall) -> crate::types::ZaiToolCall {
    crate::types::ZaiToolCall {
        id: tool_call.id.clone(),
        call_type: "function".to_string(),
        function: crate::types::ZaiFunctionCall {
            name: tool_call.name.clone(),
            arguments: serde_json::to_string(&tool_call.arguments).unwrap_or_default(),
        },
    }
}

/// Convert Z.ai tool call to Nexus ToolCall
fn convert_zai_tool_call(zai_call: &crate::types::ZaiToolCall) -> Option<ToolCall> {
    let arguments = serde_json::from_str(&zai_call.function.arguments).ok()?;
    Some(ToolCall {
        id: zai_call.id.clone(),
        name: zai_call.function.name.clone(),
        arguments,
    })
}

/// Convert Z.ai finish reason to Nexus finish reason
fn convert_finish_reason(reason: &str) -> FinishReason {
    match reason {
        "stop" => FinishReason::Stop,
        "length" => FinishReason::Length,
        "content_filter" => FinishReason::ContentFilter,
        "tool_calls" => FinishReason::ToolCalls,
        _ => FinishReason::Error,
    }
}

#[async_trait]
impl LanguageModel for ZaiLanguageModel {
    async fn generate(
        &self,
        messages: &[Message],
        config: &LLMConfig,
    ) -> Result<LLMResponse, LLMError> {
        // Convert messages
        let zai_messages = self.convert_messages(messages);

        // Build request
        let mut request = ZaiRequest::new(self.model.as_str(), zai_messages);

        // Add tools if enabled
        if config.enable_tools && !config.tools.is_empty() {
            let zai_tools = self.convert_tools(&config.tools);
            request = request.with_tools(zai_tools);
        }

        // Apply config
        request = self.apply_config(request, config);

        // Make request
        let zai_response: ZaiResponse = self
            .client
            .post_request(crate::types::CHAT_ENDPOINT, &request)
            .await?;

        // Convert response
        Ok(self.convert_response(zai_response))
    }

    fn stream<'a>(
        &'a self,
        messages: &'a [Message],
        config: &'a LLMConfig,
    ) -> Pin<Box<dyn Stream<Item = Result<StreamEvent, LLMError>> + Send + 'a>> {
        Box::pin(async_stream::stream! {
            // Convert messages
            let zai_messages = self.convert_messages(messages);

            // Build request with streaming enabled
            let mut request = ZaiRequest::new(self.model.as_str(), zai_messages);

            // Add tools if enabled
            if config.enable_tools && !config.tools.is_empty() {
                let zai_tools = self.convert_tools(&config.tools);
                request = request.with_tools(zai_tools);
            }

            // Apply config
            request = self.apply_config(request, config);

            // Enable streaming
            request = request.with_streaming();

            // Track accumulated state
            let mut content = String::new();
            let mut tool_calls: std::collections::HashMap<u32, (String, String, String)> = std::collections::HashMap::new(); // (id, name, args)
            let mut usage: Option<TokenUsage> = None;

            // Make streaming request
            match self.client.post_stream(crate::types::CHAT_ENDPOINT, &request).await {
                Ok(stream) => {
                    futures::pin_mut!(stream);
                    while let Some(chunk_result) = stream.next().await {
                        let chunk = match chunk_result {
                            Ok(c) => c,
                            Err(e) => {
                                yield Err(e);
                                return;
                            }
                        };

                        // Parse SSE event
                        let event = match crate::client::parse_sse_event(&chunk) {
                            Ok(Some(e)) => e,
                            Ok(None) => {
                                // [DONE] marker - stream complete
                                break;
                            }
                            Err(e) => {
                                yield Err(e);
                                return;
                            }
                        };

                        // Extract first choice
                        let choice = event.choices.first();
                        if choice.is_none() {
                            continue;
                        }
                        let choice = choice.unwrap();

                        // Check for usage
                        if let Some(zai_usage) = &event.usage {
                            usage = Some(TokenUsage {
                                input_tokens: zai_usage.prompt_tokens,
                                output_tokens: zai_usage.completion_tokens,
                                cache_read_tokens: None,
                                cache_write_tokens: None,
                                total_tokens: zai_usage.total_tokens,
                            });

                            yield Ok(StreamEvent::UsageUpdate {
                                usage: usage.clone().unwrap(),
                            });
                        }

                        // Check for content delta
                        if let Some(content_delta) = &choice.delta.content {
                            content.push_str(content_delta);
                            yield Ok(StreamEvent::ContentDelta {
                                delta: content_delta.clone(),
                                index: choice.index,
                            });
                        }

                        // Check for tool calls
                        if let Some(tool_call_deltas) = &choice.delta.tool_calls {
                            for tool_call_delta in tool_call_deltas {
                                let index = tool_call_delta.index;

                                // Get or create tool call entry
                                let entry = tool_calls.entry(index).or_insert_with(|| {
                                    (
                                        tool_call_delta.id.clone().unwrap_or_default(),
                                        tool_call_delta.function.as_ref().and_then(|f| f.name.clone()).unwrap_or_default(),
                                        String::new(),
                                    )
                                });

                                // Update fields
                                if let Some(id) = &tool_call_delta.id {
                                    entry.0 = id.clone();
                                }
                                if let Some(function) = &tool_call_delta.function {
                                    if let Some(name) = &function.name {
                                        entry.1 = name.clone();
                                    }
                                    if let Some(args) = &function.arguments {
                                        entry.2.push_str(args);
                                    }
                                }

                                // Yield tool call delta
                                if let (Some(id), Some(function)) = (&tool_call_delta.id, &tool_call_delta.function) {
                                    let empty_args = String::new();
                                    let args_delta = function.arguments.as_ref().unwrap_or(&empty_args);
                                    yield Ok(StreamEvent::ToolCallDelta {
                                        id: id.clone(),
                                        name: function.name.clone().unwrap_or_default(),
                                        arguments: args_delta.clone(),
                                        index: tool_call_delta.index,
                                    });
                                }
                            }
                        }

                        // Check for finish reason
                        if let Some(finish_reason) = &choice.finish_reason {
                            // Build final response
                            let tool_calls_vec = tool_calls
                                .into_iter()
                                .filter_map(|(_, (id, name, args))| {
                                    let arguments = serde_json::from_str(&args).ok()?;
                                    Some(ToolCall { id, name, arguments })
                                })
                                .collect();

                            let usage = usage.unwrap_or_else(|| TokenUsage {
                                input_tokens: 0,
                                output_tokens: 0,
                                cache_read_tokens: None,
                                cache_write_tokens: None,
                                total_tokens: 0,
                            });

                            let response = LLMResponse {
                                content,
                                tool_calls: tool_calls_vec,
                                usage,
                                finish_reason: convert_finish_reason(finish_reason),
                                model: self.model.as_str().to_string(),
                                request_id: event.id,
                            };

                            yield Ok(StreamEvent::Done { response });
                            return;
                        }
                    }
                }
                Err(e) => {
                    yield Err(e);
                    return;
                }
            }
        })
    }

    fn model_name(&self) -> &str {
        self.model.as_str()
    }

    fn provider_name(&self) -> &str {
        "zai"
    }

    fn supports_tools(&self) -> bool {
        self.model.supports_tools()
    }

    fn supports_streaming(&self) -> bool {
        true
    }
}

// Safety: ZaiClient is Send + Sync, ZaiModel is Copy
unsafe impl Send for ZaiLanguageModel {}
unsafe impl Sync for ZaiLanguageModel {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_creation() {
        let model = ZaiLanguageModel::new("test-api-key", ZaiModel::ZaiGPT4Turbo);
        assert_eq!(model.model(), ZaiModel::ZaiGPT4Turbo);
    }

    #[test]
    fn test_model_name() {
        let model = ZaiLanguageModel::new("test-api-key", ZaiModel::ZaiGPT4);
        assert_eq!(model.model_name(), "zai-gpt-4");
    }

    #[test]
    fn test_provider_name() {
        let model = ZaiLanguageModel::new("test-api-key", ZaiModel::ZaiGPT35Turbo);
        assert_eq!(model.provider_name(), "zai");
    }

    #[test]
    fn test_supports_tools() {
        let model = ZaiLanguageModel::new("test-api-key", ZaiModel::ZaiGPT4Turbo);
        assert!(model.supports_tools());
    }

    #[test]
    fn test_supports_streaming() {
        let model = ZaiLanguageModel::new("test-api-key", ZaiModel::ZaiGPT4Turbo);
        assert!(model.supports_streaming());
    }

    #[test]
    fn test_convert_tool_call() {
        let tool_call = ToolCall::new("test_tool", serde_json::json!({"param": "value"}));
        let zai_call = convert_tool_call(&tool_call);
        assert_eq!(zai_call.function.name, "test_tool");
    }

    #[test]
    fn test_convert_finish_reason() {
        assert_eq!(convert_finish_reason("stop"), FinishReason::Stop);
        assert_eq!(convert_finish_reason("length"), FinishReason::Length);
        assert_eq!(convert_finish_reason("content_filter"), FinishReason::ContentFilter);
        assert_eq!(convert_finish_reason("tool_calls"), FinishReason::ToolCalls);
        assert_eq!(convert_finish_reason("unknown"), FinishReason::Error);
    }

    #[tokio::test]
    async fn test_generate_with_message_conversion() {
        let model = ZaiLanguageModel::new("test-api-key", ZaiModel::ZaiGPT4Turbo);

        let messages = vec![
            Message::system("You are a helpful assistant".to_string()),
            Message::user(vec![MessagePart::Text(agent_nexus_types::TextPart::new("Hello"))]),
        ];

        let zai_messages = model.convert_messages(&messages);
        assert_eq!(zai_messages.len(), 2);
        assert_eq!(zai_messages[0].role, ZaiMessageRole::System);
        assert_eq!(zai_messages[1].role, ZaiMessageRole::User);
    }
}
