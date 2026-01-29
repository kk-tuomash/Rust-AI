//! Z.ai-specific types for API requests and responses

use serde::{Deserialize, Serialize};

/// Z.ai API base URL
pub const API_BASE_URL: &str = "https://api.z.ai/v1";

/// Z.ai chat completions endpoint
pub const CHAT_ENDPOINT: &str = "/chat/completions";

/// Z.ai model identifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ZaiModel {
    #[serde(rename = "zai-gpt-4-turbo")]
    ZaiGPT4Turbo,
    #[serde(rename = "zai-gpt-4")]
    ZaiGPT4,
    #[serde(rename = "zai-gpt-3.5-turbo")]
    ZaiGPT35Turbo,
}

impl ZaiModel {
    /// Get the model name as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            ZaiModel::ZaiGPT4Turbo => "zai-gpt-4-turbo",
            ZaiModel::ZaiGPT4 => "zai-gpt-4",
            ZaiModel::ZaiGPT35Turbo => "zai-gpt-3.5-turbo",
        }
    }

    /// Check if the model supports tool calling
    pub fn supports_tools(&self) -> bool {
        true // All supported models support tools
    }

    /// Get the context window size for the model
    pub fn context_window(&self) -> usize {
        match self {
            ZaiModel::ZaiGPT4Turbo => 128_000,
            ZaiModel::ZaiGPT4 => 8_192,
            ZaiModel::ZaiGPT35Turbo => 16_385,
        }
    }
}

impl std::fmt::Display for ZaiModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for ZaiModel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "zai-gpt-4-turbo" => Ok(ZaiModel::ZaiGPT4Turbo),
            "zai-gpt-4" => Ok(ZaiModel::ZaiGPT4),
            "zai-gpt-3.5-turbo" => Ok(ZaiModel::ZaiGPT35Turbo),
            _ => Err(format!("Unknown Z.ai model: {}", s)),
        }
    }
}

/// Z.ai message role
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ZaiMessageRole {
    System,
    User,
    Assistant,
    Tool,
}

/// Z.ai message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiMessage {
    pub role: ZaiMessageRole,
    pub content: ZaiContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ZaiToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

/// Z.ai content (can be string or array)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ZaiContent {
    String(String),
    Array(Vec<ZaiContentPart>),
}

impl From<String> for ZaiContent {
    fn from(s: String) -> Self {
        ZaiContent::String(s)
    }
}

impl From<&str> for ZaiContent {
    fn from(s: &str) -> Self {
        ZaiContent::String(s.to_string())
    }
}

/// Z.ai content part (for multimodal content)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiContentPart {
    #[serde(rename = "type")]
    pub part_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Z.ai tool definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiTool {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: ZaiFunctionDefinition,
}

impl ZaiTool {
    /// Create a new Z.ai tool from name, description, and parameters
    pub fn new(name: impl Into<String>, description: impl Into<String>, parameters: serde_json::Value) -> Self {
        Self {
            tool_type: "function".to_string(),
            function: ZaiFunctionDefinition {
                name: name.into(),
                description: description.into(),
                parameters,
            },
        }
    }
}

/// Z.ai function definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiFunctionDefinition {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

/// Z.ai tool call (in request/response)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub call_type: String,
    pub function: ZaiFunctionCall,
}

/// Z.ai function call
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiFunctionCall {
    pub name: String,
    pub arguments: String,
}

/// Z.ai chat completion request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiRequest {
    pub model: String,
    pub messages: Vec<ZaiMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ZaiTool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub stop: Vec<String>,
}

impl ZaiRequest {
    /// Create a new Z.ai request
    pub fn new(model: impl Into<String>, messages: Vec<ZaiMessage>) -> Self {
        Self {
            model: model.into(),
            messages,
            tools: None,
            tool_choice: None,
            stream: None,
            temperature: None,
            max_tokens: None,
            top_p: None,
            stop: Vec::new(),
        }
    }

    /// Set tools for function calling
    pub fn with_tools(mut self, tools: Vec<ZaiTool>) -> Self {
        if !tools.is_empty() {
            self.tools = Some(tools);
            self.tool_choice = Some(serde_json::json!("auto"));
        }
        self
    }

    /// Enable streaming
    pub fn with_streaming(mut self) -> Self {
        self.stream = Some(true);
        self
    }
}

/// Z.ai chat completion response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<ZaiChoice>,
    pub usage: ZaiUsage,
}

/// Z.ai choice in response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiChoice {
    pub index: u32,
    pub message: ZaiResponseMessage,
    pub finish_reason: String,
}

/// Z.ai response message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiResponseMessage {
    pub role: ZaiMessageRole,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ZaiToolCall>>,
}

/// Z.ai token usage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// Z.ai streaming chunk
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiStreamChunk {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<ZaiStreamChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<ZaiUsage>,
}

/// Z.ai streaming choice
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiStreamChoice {
    pub index: u32,
    pub delta: ZaiStreamDelta,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<String>,
}

/// Z.ai streaming delta
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiStreamDelta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ZaiStreamToolCall>>,
}

/// Z.ai streaming tool call
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiStreamToolCall {
    pub index: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub function: Option<ZaiStreamFunction>,
}

/// Z.ai streaming function
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiStreamFunction {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<String>,
}

/// Z.ai error response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiErrorResponse {
    pub error: ZaiErrorDetail,
}

/// Z.ai error detail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZaiErrorDetail {
    pub message: String,
    #[serde(rename = "type")]
    pub error_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zai_model_as_str() {
        assert_eq!(ZaiModel::ZaiGPT4Turbo.as_str(), "zai-gpt-4-turbo");
        assert_eq!(ZaiModel::ZaiGPT4.as_str(), "zai-gpt-4");
        assert_eq!(ZaiModel::ZaiGPT35Turbo.as_str(), "zai-gpt-3.5-turbo");
    }

    #[test]
    fn test_model_supports_tools() {
        assert!(ZaiModel::ZaiGPT4Turbo.supports_tools());
        assert!(ZaiModel::ZaiGPT4.supports_tools());
        assert!(ZaiModel::ZaiGPT35Turbo.supports_tools());
    }

    #[test]
    fn test_model_context_window() {
        assert_eq!(ZaiModel::ZaiGPT4Turbo.context_window(), 128_000);
        assert_eq!(ZaiModel::ZaiGPT4.context_window(), 8_192);
        assert_eq!(ZaiModel::ZaiGPT35Turbo.context_window(), 16_385);
    }

    #[test]
    fn test_model_from_str() {
        assert_eq!(
            "zai-gpt-4-turbo".parse::<ZaiModel>().unwrap(),
            ZaiModel::ZaiGPT4Turbo
        );
        assert_eq!("zai-gpt-4".parse::<ZaiModel>().unwrap(), ZaiModel::ZaiGPT4);
        assert_eq!(
            "zai-gpt-3.5-turbo".parse::<ZaiModel>().unwrap(),
            ZaiModel::ZaiGPT35Turbo
        );
        assert!("invalid-model".parse::<ZaiModel>().is_err());
    }

    #[test]
    fn test_zai_request_serialization() {
        let request = ZaiRequest::new("zai-gpt-4", vec![]);
        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"model\":\"zai-gpt-4\""));
    }

    #[test]
    fn test_zai_response_deserialization() {
        let json = r#"{
            "id": "chatcmpl-123",
            "object": "chat.completion",
            "created": 1234567890,
            "model": "zai-gpt-4",
            "choices": [{
                "index": 0,
                "message": {
                    "role": "assistant",
                    "content": "Hello!"
                },
                "finish_reason": "stop"
            }],
            "usage": {
                "prompt_tokens": 10,
                "completion_tokens": 5,
                "total_tokens": 15
            }
        }"#;
        let response: ZaiResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.id, "chatcmpl-123");
        assert_eq!(response.usage.total_tokens, 15);
    }

    #[test]
    fn test_zai_stream_chunk_deserialization() {
        let json = r#"{
            "id": "chatcmpl-123",
            "object": "chat.completion.chunk",
            "created": 1234567890,
            "model": "zai-gpt-4",
            "choices": [{
                "index": 0,
                "delta": {"content": "Hello"},
                "finish_reason": null
            }],
            "usage": null
        }"#;
        let chunk: ZaiStreamChunk = serde_json::from_str(json).unwrap();
        assert_eq!(chunk.choices[0].delta.content, Some("Hello".to_string()));
    }
}
