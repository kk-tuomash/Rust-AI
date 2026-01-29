//! model.rs - Google LanguageModel implementation

use async_trait::async_trait;
use agent_nexus_core_llm::{
    traits::LanguageModel,
    types::{LLMConfig, LLMResponse, StreamEvent, TokenUsage, FinishReason},
    LLMError,
};
use agent_nexus_types::{Message, MessagePart, ToolCall};
use std::pin::Pin;
use futures::{Stream, StreamExt};
use uuid::Uuid;

use crate::{
    client::GoogleClient,
    types::{
        GoogleModel, GoogleRequest, GoogleResponse, GoogleMessage,
        GoogleContentPart, GoogleTool, GoogleGenerationConfig,
    },
};

/// Google Language Model implementation
pub struct GoogleLanguageModel {
    /// Google HTTP client
    client: GoogleClient,

    /// Model identifier
    model: GoogleModel,
}

impl GoogleLanguageModel {
    /// Create a new Google language model
    pub fn new(api_key: impl Into<String>, model: GoogleModel) -> Self {
        let client = GoogleClient::new(api_key);
        Self { client, model }
    }

    /// Get Google client
    pub fn client(&self) -> &GoogleClient {
        &self.client
    }

    /// Get Google model
    pub fn model(&self) -> GoogleModel {
        self.model
    }

    /// Convert Nexus messages to Google messages
    fn convert_messages(&self, messages: &[Message]) -> Vec<GoogleMessage> {
        messages
            .iter()
            .map(|msg| self.convert_message(msg))
            .collect()
    }

    /// Convert a single Nexus message to Google message
    fn convert_message(&self, message: &Message) -> GoogleMessage {
        let role = message.role();
        let parts = match message {
            Message::System { content, .. } => {
                vec![GoogleContentPart::Text { text: content.clone() }]
            },
            Message::User { parts, .. } => self.convert_parts(parts),
            Message::Assistant { parts, .. } => self.convert_parts(parts),
        };

        GoogleMessage {
            role: role.to_string(),
            parts,
        }
    }

    /// Convert message parts to Google content parts
    fn convert_parts(&self, parts: &[MessagePart]) -> Vec<GoogleContentPart> {
        parts
            .iter()
            .filter_map(|part| {
                match part {
                    MessagePart::Text(text_part) => {
                        Some(GoogleContentPart::Text { text: text_part.content.clone() })
                    },
                    MessagePart::Tool(tool_part) => {
                        // Convert tool result to function response
                        if let Some(ref result) = tool_part.result {
                            Some(GoogleContentPart::FunctionResponse {
                                function_response: crate::types::GoogleFunctionResponse {
                                    name: tool_part.tool_call.name.clone(),
                                    response: serde_json::json!({
                                        "result": result.content,
                                        "success": result.success
                                    }),
                                },
                            })
                        } else {
                            // Convert tool call to function call
                            Some(GoogleContentPart::FunctionCall {
                                function_call: crate::types::GoogleFunctionCall {
                                    name: tool_part.tool_call.name.clone(),
                                    args: Some(tool_part.tool_call.arguments.clone()),
                                },
                            })
                        }
                    }
                    _ => None,
                }
            })
            .collect()
    }

    /// Apply LLMConfig to Google generation config
    fn apply_config(&self, config: &LLMConfig) -> GoogleGenerationConfig {
        GoogleGenerationConfig {
            temperature: config.temperature,
            max_output_tokens: config.max_tokens,
            top_p: config.top_p,
            stop_sequences: config.stop_sequences.clone(),
        }
    }

    /// Convert Nexus tools to Google tools
    fn convert_tools(&self, tools: &[ToolCall]) -> Vec<GoogleTool> {
        tools
            .iter()
            .map(|tool| {
                GoogleTool::new(
                    &tool.name,
                    format!("Tool: {}", tool.name),
                    Some(tool.arguments.clone()),
                )
            })
            .collect()
    }

    /// Convert Google response to LLMResponse
    fn convert_response(&self, google_response: GoogleResponse) -> LLMResponse {
        let candidate = google_response.candidates.first().unwrap();

        // Extract content
        let content: String = candidate
            .content
            .parts
            .iter()
            .filter_map(|part| {
                if let GoogleContentPart::Text { text } = part {
                    Some(text.clone())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join("");

        // Extract tool calls
        let tool_calls: Vec<ToolCall> = candidate
            .content
            .parts
            .iter()
            .filter_map(|part| {
                if let GoogleContentPart::FunctionCall { function_call } = part {
                            Some(ToolCall {
                                id: Uuid::new_v4().to_string(),
                                name: function_call.name.clone(),
                                arguments: function_call.args.clone().unwrap_or(serde_json::json!({})),
                            })
                } else {
                    None
                }
            })
            .collect();

        // Extract usage
        let usage = if let Some(metadata) = &google_response.usage_metadata {
            TokenUsage {
                input_tokens: metadata.prompt_token_count,
                output_tokens: metadata.candidates_token_count,
                cache_read_tokens: None,
                cache_write_tokens: None,
                total_tokens: metadata.total_token_count,
            }
        } else {
            TokenUsage {
                input_tokens: 0,
                output_tokens: 0,
                cache_read_tokens: None,
                cache_write_tokens: None,
                total_tokens: 0,
            }
        };

        // Convert finish reason
        let finish_reason = if let Some(reason) = &candidate.finish_reason {
            match reason.as_str() {
                "STOP" => FinishReason::Stop,
                "MAX_TOKENS" => FinishReason::Length,
                "SAFETY" => FinishReason::ContentFilter,
                _ => FinishReason::Error,
            }
        } else {
            FinishReason::Stop
        };

        LLMResponse {
            content,
            tool_calls,
            usage,
            finish_reason,
            model: self.model.as_str().to_string(),
            request_id: Uuid::new_v4().to_string(),
        }
    }
}

#[async_trait]
impl LanguageModel for GoogleLanguageModel {
    async fn generate(
        &self,
        messages: &[Message],
        config: &LLMConfig,
    ) -> Result<LLMResponse, LLMError> {
        // Convert messages
        let google_messages = self.convert_messages(messages);

        // Build request
        let mut request = GoogleRequest::new(google_messages);

        // Add tools if enabled
        if config.enable_tools && !config.tools.is_empty() {
            let google_tools = self.convert_tools(&config.tools);
            request = request.with_tools(google_tools);
        }

        // Apply config
        let gen_config = self.apply_config(config);
        request = request.with_config(gen_config);

        // Make request
        let endpoint = self.model.endpoint();
        let google_response: GoogleResponse = self
            .client
            .post_request(&endpoint, &request)
            .await?;

        // Convert response
        Ok(self.convert_response(google_response))
    }

    fn stream<'a>(
        &'a self,
        messages: &'a [Message],
        config: &'a LLMConfig,
    ) -> Pin<Box<dyn Stream<Item = Result<StreamEvent, LLMError>> + Send + 'a>> {
        Box::pin(async_stream::stream! {
            // Convert messages
            let google_messages = self.convert_messages(messages);

            // Build request with streaming enabled
            let mut request = GoogleRequest::new(google_messages);

            // Add tools if enabled
            if config.enable_tools && !config.tools.is_empty() {
                let google_tools = self.convert_tools(&config.tools);
                request = request.with_tools(google_tools);
            }

            // Apply config
            let gen_config = self.apply_config(config);
            request = request.with_config(gen_config);

            // Track accumulated state
            let mut content = String::new();
            let mut tool_calls: Vec<ToolCall> = Vec::new();
            let mut current_tool_call: Option<(String, serde_json::Value)> = None;
            let mut usage: Option<TokenUsage> = None;

            // Make streaming request
            let endpoint = self.model.endpoint();
            match self.client.post_stream(&endpoint, &request).await {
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
                                // Empty event - skip
                                continue;
                            }
                            Err(e) => {
                                yield Err(e);
                                return;
                            }
                        };

                        // Extract first candidate
                        let candidate = event.candidates.first();
                        if candidate.is_none() {
                            continue;
                        }
                        let candidate = candidate.unwrap();

                        // Check for usage
                        if let Some(metadata) = &event.usage_metadata {
                            usage = Some(TokenUsage {
                                input_tokens: metadata.prompt_token_count,
                                output_tokens: metadata.candidates_token_count,
                                cache_read_tokens: None,
                                cache_write_tokens: None,
                                total_tokens: metadata.total_token_count,
                            });

                            yield Ok(StreamEvent::UsageUpdate {
                                usage: usage.clone().unwrap(),
                            });
                        }

                        // Check for content delta
                        for part in &candidate.content.parts {
                            if let GoogleContentPart::Text { text } = part {
                                content.push_str(text);
                                yield Ok(StreamEvent::ContentDelta {
                                    delta: text.clone(),
                                    index: 0,
                                });
                            }
                        }

                        // Check for tool calls
                        for part in &candidate.content.parts {
                            if let GoogleContentPart::FunctionCall { function_call } = part {
                                let name = function_call.name.clone();
                                let args = function_call.args.clone().unwrap_or(serde_json::json!({}));

                                // Accumulate arguments across chunks
                                if let Some((ref existing_name, ref mut existing_args)) = current_tool_call {
                                    if existing_name == &name {
                                        // Merge arguments
                                        if let (Some(existing), Some(new)) = (existing_args.as_object_mut(), args.as_object()) {
                                            for (k, v) in new {
                                                existing.insert(k.clone(), v.clone());
                                            }
                                        }
                                    }
                                } else {
                                    current_tool_call = Some((name.clone(), args.clone()));
                                    tool_calls.push(ToolCall {
                                        id: Uuid::new_v4().to_string(),
                                        name: name.clone(),
                                        arguments: args.clone(),
                                    });
                                }

                                // Yield tool call delta
                                yield Ok(StreamEvent::ToolCallDelta {
                                    id: tool_calls.last().unwrap().id.clone(),
                                    name: name.clone(),
                                    arguments: serde_json::to_string(&args).unwrap_or_default(),
                                    index: tool_calls.len() as u32 - 1,
                                });
                            }
                        }

                        // Check for finish reason
                        if let Some(finish_reason) = &candidate.finish_reason {
                            // Convert finish reason
                            let nexus_finish_reason = match finish_reason.as_str() {
                                "STOP" => FinishReason::Stop,
                                "MAX_TOKENS" => FinishReason::Length,
                                "SAFETY" => FinishReason::ContentFilter,
                                _ => FinishReason::Error,
                            };

                            let usage = usage.unwrap_or_else(|| TokenUsage {
                                input_tokens: 0,
                                output_tokens: 0,
                                cache_read_tokens: None,
                                cache_write_tokens: None,
                                total_tokens: 0,
                            });

                            let response = LLMResponse {
                                content,
                                tool_calls,
                                usage,
                                finish_reason: nexus_finish_reason,
                                model: self.model.as_str().to_string(),
                                request_id: uuid::Uuid::new_v4().to_string(),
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
        "google"
    }

    fn supports_tools(&self) -> bool {
        self.model.supports_tools()
    }

    fn supports_streaming(&self) -> bool {
        true
    }
}

// Safety: GoogleClient is Send + Sync (from Clone), GoogleModel is Copy
unsafe impl Send for GoogleLanguageModel {}
unsafe impl Sync for GoogleLanguageModel {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_creation() {
        let model = GoogleLanguageModel::new("test-api-key", GoogleModel::Gemini15Pro);
        assert_eq!(model.model(), GoogleModel::Gemini15Pro);
    }

    #[test]
    fn test_model_name() {
        let model = GoogleLanguageModel::new("test-api-key", GoogleModel::Gemini10Pro);
        assert_eq!(model.model_name(), "gemini-1.0-pro");
    }

    #[test]
    fn test_provider_name() {
        let model = GoogleLanguageModel::new("test-api-key", GoogleModel::Gemini15Flash);
        assert_eq!(model.provider_name(), "google");
    }

    #[test]
    fn test_supports_tools() {
        let model = GoogleLanguageModel::new("test-api-key", GoogleModel::Gemini15Pro);
        assert!(model.supports_tools());
    }

    #[test]
    fn test_supports_streaming() {
        let model = GoogleLanguageModel::new("test-api-key", GoogleModel::Gemini15Pro);
        assert!(model.supports_streaming());
    }

    #[tokio::test]
    async fn test_generate_with_message_conversion() {
        let model = GoogleLanguageModel::new("test-api-key", GoogleModel::Gemini15Pro);

        let messages = vec![
            Message::system("You are a helpful assistant".to_string()),
            Message::user(vec![MessagePart::Text(agent_nexus_types::TextPart::new("Hello"))]),
        ];

        let google_messages = model.convert_messages(&messages);
        assert_eq!(google_messages.len(), 2);
        assert_eq!(google_messages[0].role, "system");
        assert_eq!(google_messages[1].role, "user");
    }
}
