//! LLM-specific types

use agent_nexus_types::{Message, MessagePart, ToolCall, ToolResult};
use serde::{Deserialize, Serialize};

/// Configuration for LLM generation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LLMConfig {
    /// Temperature (0.0 to 1.0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,

    /// Maximum tokens to generate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,

    /// Top-p sampling (0.0 to 1.0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,

    /// Top-k sampling
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,

    /// Stop sequences
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub stop_sequences: Vec<String>,

    /// Enable tool calling
    #[serde(skip_serializing_if = "std::ops::Not::not", default = "std::default::Default::default")]
    pub enable_tools: bool,

    /// Available tools
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub tools: Vec<ToolCall>,

    /// Enable prompt caching
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_caching: Option<bool>,

    /// Stream response
    #[serde(skip_serializing_if = "std::ops::Not::not", default = "std::default::Default::default")]
    pub stream: bool,
}

impl Default for LLMConfig {
    fn default() -> Self {
        Self {
            temperature: Some(0.7),
            max_tokens: Some(4096),
            top_p: Some(0.95),
            top_k: None,
            stop_sequences: vec![],
            enable_tools: false,
            tools: vec![],
            enable_caching: None,
            stream: false,
        }
    }
}

/// Response from LLM
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LLMResponse {
    /// Response content
    pub content: String,

    /// Tool calls made by the model
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub tool_calls: Vec<ToolCall>,

    /// Token usage
    pub usage: TokenUsage,

    /// Finish reason
    pub finish_reason: FinishReason,

    /// Model used
    pub model: String,

    /// Request ID for debugging
    pub request_id: String,
}

/// Token usage information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenUsage {
    /// Input tokens
    pub input_tokens: u32,

    /// Output tokens
    pub output_tokens: u32,

    /// Cache read tokens (for prompt caching)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_read_tokens: Option<u32>,

    /// Cache write tokens (for prompt caching)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<u32>,

    /// Total tokens
    pub total_tokens: u32,
}

impl TokenUsage {
    /// Calculate total tokens
    pub fn total(&self) -> u32 {
        self.input_tokens + self.output_tokens
    }
}

/// Reason for finishing generation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FinishReason {
    /// Natural completion
    Stop,

    /// Token limit reached
    Length,

    /// Content filter triggered
    ContentFilter,

    /// Tool call made
    ToolCalls,

    /// Error occurred
    Error,
}

/// Stream event types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "event_type")]
pub enum StreamEvent {
    /// Content delta (partial text)
    ContentDelta {
        /// Partial text
        delta: String,
        /// Index in message
        index: u32,
    },

    /// Tool call delta
    ToolCallDelta {
        /// Tool call ID
        id: String,
        /// Tool name
        name: String,
        /// Arguments delta (JSON string fragment)
        arguments: String,
        /// Index
        index: u32,
    },

    /// Usage update
    UsageUpdate {
        /// Token usage so far
        usage: TokenUsage,
    },

    /// Done
    Done {
        /// Final response
        response: LLMResponse,
    },
}

impl StreamEvent {
    /// Check if stream is done
    pub fn is_done(&self) -> bool {
        matches!(self, StreamEvent::Done { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_llm_config_default() {
        let config = LLMConfig::default();
        assert_eq!(config.temperature, Some(0.7));
        assert_eq!(config.max_tokens, Some(4096));
        assert!(!config.enable_tools);
    }

    #[test]
    fn test_token_usage_total() {
        let usage = TokenUsage {
            input_tokens: 100,
            output_tokens: 50,
            cache_read_tokens: None,
            cache_write_tokens: None,
            total_tokens: 150,
        };
        assert_eq!(usage.total(), 150);
    }

    #[test]
    fn test_stream_event_is_done() {
        let done_event = StreamEvent::Done {
            response: LLMResponse {
                content: String::new(),
                tool_calls: vec![],
                usage: TokenUsage {
                    input_tokens: 0,
                    output_tokens: 0,
                    cache_read_tokens: None,
                    cache_write_tokens: None,
                    total_tokens: 0,
                },
                finish_reason: FinishReason::Stop,
                model: "test".to_string(),
                request_id: "test".to_string(),
            },
        };
        assert!(done_event.is_done());

        let content_event = StreamEvent::ContentDelta {
            delta: "test".to_string(),
            index: 0,
        };
        assert!(!content_event.is_done());
    }
}
