//! types.rs - Anthropic API types

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Anthropic API version
pub const API_VERSION: &str = "2023-06-01";

/// Anthropic API base URL
pub const API_BASE_URL: &str = "https://api.anthropic.com";

/// Anthropic models
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnthropicModel {
    /// Claude 3.5 Sonnet (latest)
    #[serde(rename = "claude-3-5-sonnet-20241022")]
    Claude35Sonnet,

    /// Claude 3.5 Sonnet (original)
    #[serde(rename = "claude-3-5-sonnet-20240620")]
    Claude35SonnetOriginal,

    /// Claude 3.5 Haiku
    #[serde(rename = "claude-3-5-haiku-20241022")]
    Claude35Haiku,

    /// Claude 3 Opus
    #[serde(rename = "claude-3-opus-20240229")]
    Claude3Opus,

    /// Claude 3 Sonnet
    #[serde(rename = "claude-3-sonnet-20240229")]
    Claude3Sonnet,

    /// Claude 3 Haiku
    #[serde(rename = "claude-3-haiku-20240307")]
    Claude3Haiku,
}

impl AnthropicModel {
    /// Get model name string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Claude35Sonnet => "claude-3-5-sonnet-20241022",
            Self::Claude35SonnetOriginal => "claude-3-5-sonnet-20240620",
            Self::Claude35Haiku => "claude-3-5-haiku-20241022",
            Self::Claude3Opus => "claude-3-opus-20240229",
            Self::Claude3Sonnet => "claude-3-sonnet-20240229",
            Self::Claude3Haiku => "claude-3-haiku-20240307",
        }
    }

    /// Check if model supports tool calling
    pub fn supports_tools(&self) -> bool {
        matches!(
            self,
            Self::Claude35Sonnet
                | Self::Claude35SonnetOriginal
                | Self::Claude35Haiku
                | Self::Claude3Opus
                | Self::Claude3Sonnet
        )
    }

    /// Check if model supports prompt caching
    pub fn supports_caching(&self) -> bool {
        matches!(
            self,
            Self::Claude35Sonnet | Self::Claude35SonnetOriginal | Self::Claude3Opus
        )
    }

    /// Check if model supports thinking tokens
    pub fn supports_thinking(&self) -> bool {
        matches!(self, Self::Claude35Sonnet)
    }

    /// Get context window size
    pub fn context_window(&self) -> usize {
        match self {
            Self::Claude35Sonnet | Self::Claude35SonnetOriginal => 200_000,
            Self::Claude35Haiku => 200_000,
            Self::Claude3Opus | Self::Claude3Sonnet => 200_000,
            Self::Claude3Haiku => 200_000,
        }
    }
}

/// Message role
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    User,
    Assistant,
}

/// Content block type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "r#type", rename_all = "snake_case")]
pub enum ContentBlock {
    Text { text: String },
    Image { source: ImageSource },
    ToolUse { id: String, name: String, input: serde_json::Value },
    ToolResult { tool_use_id: String, content: String, is_error: Option<bool> },
}

/// Image source
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImageSource {
    #[serde(rename = "r#type")]
    pub source_type: String,
    pub media_type: String,
    pub data: String,
}

/// Message in Anthropic format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicMessage {
    pub role: MessageRole,
    pub content: Vec<ContentBlock>,
}

/// Tool definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

/// Cache control
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CacheControl {
    Ephemeral,
    #[serde(rename = "{\"type\":\"ephemeral\"}")]
    CacheControlEphemeral,
}

/// Streaming response delta
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StreamDelta {
    #[serde(rename = "type")]
    pub event_type: String,
    pub index: Option<u32>,
    pub delta: Option<StreamDeltaContent>,
    pub message: Option<StreamMessage>,
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StreamDeltaContent {
    #[serde(rename = "type")]
    pub content_type: String,
    pub text: Option<String>,
    pub thinking: Option<bool>,
    pub tool_use_id: Option<String>,
    pub name: Option<String>,
    pub input: Option<serde_json::Value>,
    pub partial_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StreamMessage {
    pub id: String,
    #[serde(rename = "type")]
    pub event_type: String,
    pub role: MessageRole,
    pub content: Vec<ContentBlock>,
    pub model: String,
    pub stop_reason: Option<String>,
    pub stop_sequence: Option<String>,
    pub usage: Option<Usage>,
}

/// Token usage
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Usage {
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub cache_creation_input_tokens: Option<u32>,
    pub cache_read_input_tokens: Option<u32>,
}

impl Usage {
    pub fn total_tokens(&self) -> u32 {
        self.input_tokens + self.output_tokens
    }

    pub fn cache_hit_bytes(&self) -> Option<u32> {
        self.cache_read_input_tokens
    }

    pub fn cache_write_bytes(&self) -> Option<u32> {
        self.cache_creation_input_tokens
    }
}

/// Stop reason
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum StopReason {
    #[serde(rename = "end_turn")]
    EndTurn,
    #[serde(rename = "max_tokens")]
    MaxTokens,
    #[serde(rename = "stop_sequence")]
    StopSequence,
    #[serde(rename = "tool_use")]
    ToolUse,
}

/// API error response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicErrorResponse {
    #[serde(rename = "type")]
    pub error_type: String,
    pub error: AnthropicErrorDetail,
}

/// Error detail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicErrorDetail {
    #[serde(rename = "type")]
    pub detail_type: String,
    pub message: String,
}

/// API request
#[derive(Debug, Clone, Serialize)]

/// API response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicResponse {
    pub id: String,
    #[serde(rename = "type")]
    pub response_type: String,
    pub role: MessageRole,
    pub content: Vec<ContentBlock>,
    pub model: String,
    pub stop_reason: Option<StopReason>,
    pub stop_sequence: Option<String>,
    pub usage: Usage,
}

/// API error response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicErrorResponse {
    #[serde(rename = "type")]
    pub error_type: String,
    pub error: AnthropicErrorDetail,
}

/// Error detail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicErrorDetail {
    #[serde(rename = "type")]
    pub detail_type: String,
    pub message: String,
}

/// API request
#[derive(Debug, Clone, Serialize)]
pub struct AnthropicRequest {
    pub model: String,
    pub max_tokens: u32,
    pub messages: Vec<AnthropicMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ToolDefinition>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_sequences: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

/// API request
#[derive(Debug, Clone, Serialize)]
pub struct AnthropicRequest {
    pub model: String,
    pub max_tokens: u32,
    pub messages: Vec<AnthropicMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ToolDefinition>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_sequences: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_anthropic_model_as_str() {
        assert_eq!(
            AnthropicModel::Claude35Sonnet.as_str(),
            "claude-3-5-sonnet-20241022"
        );
        assert_eq!(
            AnthropicModel::Claude35Haiku.as_str(),
            "claude-3-5-haiku-20241022"
        );
    }

    #[test]
    fn test_model_capabilities() {
        assert!(AnthropicModel::Claude35Sonnet.supports_tools());
        assert!(AnthropicModel::Claude35Sonnet.supports_caching());
        assert!(AnthropicModel::Claude35Sonnet.supports_thinking());

        assert!(AnthropicModel::Claude3Haiku.supports_tools());
        assert!(!AnthropicModel::Claude3Haiku.supports_caching());
        assert!(!AnthropicModel::Claude3Haiku.supports_thinking());
    }

    #[test]
    fn test_usage_calculations() {
        let usage = Usage {
            input_tokens: 100,
            output_tokens: 50,
            cache_creation_input_tokens: Some(20),
            cache_read_input_tokens: Some(30),
        };

        assert_eq!(usage.total_tokens(), 150);
        assert_eq!(usage.cache_hit_bytes(), Some(30));
        assert_eq!(usage.cache_write_bytes(), Some(20));
    }
}
