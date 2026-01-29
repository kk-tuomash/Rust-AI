//! Z.ai-specific types for API requests and responses

use serde::{Deserialize, Serialize};

/// Z.ai API base URL (general purpose)
pub const API_BASE_URL: &str = "https://api.z.ai/api/paas/v4";

/// Z.ai coding API endpoint (for coding scenarios only)
pub const CODING_API_BASE_URL: &str = "https://api.z.ai/api/coding/paas/v4";

/// Z.ai chat completions endpoint
pub const CHAT_ENDPOINT: &str = "/chat/completions";

/// Z.ai model identifiers (GLM series)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ZaiModel {
    #[serde(rename = "glm-4.7")]
    Glm4_7,
    #[serde(rename = "glm-4.6v")]
    Glm4_6v,
    #[serde(rename = "glm-4.6b")]
    Glm4_6b,
}

impl ZaiModel {
    /// Get the model name as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            ZaiModel::Glm4_7 => "glm-4.7",
            ZaiModel::Glm4_6v => "glm-4.6v",
            ZaiModel::Glm4_6b => "glm-4.6b",
        }
    }

    /// Check if model supports tool calling
    pub fn supports_tools(&self) -> bool {
        true // All supported models support tools
    }

    /// Get the context window size for model
    pub fn context_window(&self) -> usize {
        match self {
            ZaiModel::Glm4_7 => 128_000,
            ZaiModel::Glm4_6v => 128_000,
            ZaiModel::Glm4_6b => 128_000,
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
            "glm-4.7" => Ok(ZaiModel::Glm4_7),
            "glm-4.6v" => Ok(ZaiModel::Glm4_6v),
            "glm-4.6b" => Ok(ZaiModel::Glm4_6b),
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
        assert_eq!(ZaiModel::Glm4_7.as_str(), "glm-4.7");
        assert_eq!(ZaiModel::Glm4_6v.as_str(), "glm-4.6v");
        assert_eq!(ZaiModel::Glm4_6b.as_str(), "glm-4.6b");
    }

    #[test]
    fn test_model_supports_tools() {
        assert!(ZaiModel::Glm4_7.supports_tools());
        assert!(ZaiModel::Glm4_6v.supports_tools());
        assert!(ZaiModel::Glm4_6b.supports_tools());
    }

    #[test]
    fn test_model_context_window() {
        assert_eq!(ZaiModel::Glm4_7.context_window(), 128_000);
        assert_eq!(ZaiModel::Glm4_6v.context_window(), 128_000);
        assert_eq!(ZaiModel::Glm4_6b.context_window(), 128_000);
    }

    #[test]
    fn test_model_from_str() {
        assert_eq!(
            "glm-4.7".parse::<ZaiModel>().unwrap(),
            ZaiModel::Glm4_7
        );
        assert_eq!("glm-4.6v".parse::<ZaiModel>().unwrap(), ZaiModel::Glm4_6v);
        assert_eq!(
            "glm-4.6b".parse::<ZaiModel>().unwrap(),
            ZaiModel::Glm4_6b
        );
        assert!("invalid-model".parse::<ZaiModel>().is_err());
    }

    #[test]
    fn test_zai_request_serialization() {
        let request = ZaiRequest::new("glm-4.7", vec![]);
        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"model\":\"glm-4.7\""));
    }

    #[test]
    fn test_zai_response_deserialization() {
        let json = r#"{
            "id": "chatcmpl-123",
            "object": "chat.completion",
            "created": 1234567890,
            "model": "glm-4.7",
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
            "model": "glm-4.7",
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
