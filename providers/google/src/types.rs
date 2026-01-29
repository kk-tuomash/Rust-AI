//! Google-specific types for API requests and responses

use serde::{Deserialize, Serialize};

/// Google API base URL
pub const API_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";

/// Google model identifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GoogleModel {
    #[serde(rename = "gemini-1.0-pro")]
    Gemini10Pro,
    #[serde(rename = "gemini-1.5-pro")]
    Gemini15Pro,
    #[serde(rename = "gemini-1.5-flash")]
    Gemini15Flash,
    #[serde(rename = "gemini-1.5-ultra")]
    Gemini15Ultra,
}

impl GoogleModel {
    /// Get the model name as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            GoogleModel::Gemini10Pro => "gemini-1.0-pro",
            GoogleModel::Gemini15Pro => "gemini-1.5-pro",
            GoogleModel::Gemini15Flash => "gemini-1.5-flash",
            GoogleModel::Gemini15Ultra => "gemini-1.5-ultra",
        }
    }

    /// Get the API endpoint path
    pub fn endpoint(&self) -> String {
        format!("{}/models/{}:generateContent", API_BASE_URL, self.as_str())
    }

    /// Check if the model supports tool calling
    pub fn supports_tools(&self) -> bool {
        true // All Gemini models support tools
    }

    /// Get the context window size for the model
    pub fn context_window(&self) -> usize {
        match self {
            GoogleModel::Gemini10Pro => 32_768,
            GoogleModel::Gemini15Pro => 1_000_000,
            GoogleModel::Gemini15Flash => 1_000_000,
            GoogleModel::Gemini15Ultra => 1_000_000,
        }
    }
}

impl std::fmt::Display for GoogleModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for GoogleModel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "gemini-1.0-pro" => Ok(GoogleModel::Gemini10Pro),
            "gemini-1.5-pro" => Ok(GoogleModel::Gemini15Pro),
            "gemini-1.5-flash" => Ok(GoogleModel::Gemini15Flash),
            "gemini-1.5-ultra" => Ok(GoogleModel::Gemini15Ultra),
            _ => Err(format!("Unknown Google model: {}", s)),
        }
    }
}

/// Google content part
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "part_type", content = "part_content")]
pub enum GoogleContentPart {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "function_call")]
    FunctionCall { function_call: GoogleFunctionCall },
    #[serde(rename = "function_response")]
    FunctionResponse { function_response: GoogleFunctionResponse },
}

impl From<String> for GoogleContentPart {
    fn from(s: String) -> Self {
        GoogleContentPart::Text { text: s }
    }
}

impl From<&str> for GoogleContentPart {
    fn from(s: &str) -> Self {
        GoogleContentPart::Text { text: s.to_string() }
    }
}

/// Google content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleContent {
    pub parts: Vec<GoogleContentPart>,
}

/// Google message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleMessage {
    pub role: String,
    pub parts: Vec<GoogleContentPart>,
}

/// Google function declaration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleFunctionDeclaration {
    pub name: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<serde_json::Value>,
}

/// Google tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleTool {
    pub function_declarations: Vec<GoogleFunctionDeclaration>,
}

impl GoogleTool {
    /// Create a new Google tool from name, description, and parameters
    pub fn new(name: impl Into<String>, description: impl Into<String>, parameters: Option<serde_json::Value>) -> Self {
        Self {
            function_declarations: vec![GoogleFunctionDeclaration {
                name: name.into(),
                description: description.into(),
                parameters,
            }],
        }
    }
}

/// Google function call
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleFunctionCall {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
}

/// Google function response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleFunctionResponse {
    pub name: String,
    pub response: serde_json::Value,
}

/// Google generation config
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleGenerationConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub stop_sequences: Vec<String>,
}

impl Default for GoogleGenerationConfig {
    fn default() -> Self {
        Self {
            temperature: None,
            max_output_tokens: None,
            top_p: None,
            stop_sequences: Vec::new(),
        }
    }
}

/// Google generation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleRequest {
    pub contents: Vec<GoogleMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<GoogleTool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation_config: Option<GoogleGenerationConfig>,
}

impl GoogleRequest {
    /// Create a new Google request
    pub fn new(contents: Vec<GoogleMessage>) -> Self {
        Self {
            contents,
            tools: None,
            generation_config: Some(GoogleGenerationConfig::default()),
        }
    }

    /// Set tools for function calling
    pub fn with_tools(mut self, tools: Vec<GoogleTool>) -> Self {
        if !tools.is_empty() {
            self.tools = Some(tools);
        }
        self
    }

    /// Set generation config
    pub fn with_config(mut self, config: GoogleGenerationConfig) -> Self {
        self.generation_config = Some(config);
        self
    }
}

/// Google candidate response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleCandidate {
    pub content: GoogleContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<String>,
}

/// Google usage metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleUsageMetadata {
    pub prompt_token_count: u32,
    pub candidates_token_count: u32,
    pub total_token_count: u32,
}

/// Google generation response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleResponse {
    pub candidates: Vec<GoogleCandidate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_metadata: Option<GoogleUsageMetadata>,
}

/// Google streaming chunk
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleStreamChunk {
    pub candidates: Vec<GoogleCandidate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_metadata: Option<GoogleUsageMetadata>,
}

/// Google error response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleErrorResponse {
    pub error: GoogleErrorDetail,
}

/// Google error detail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleErrorDetail {
    pub code: i32,
    pub message: String,
    pub status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_google_model_as_str() {
        assert_eq!(GoogleModel::Gemini10Pro.as_str(), "gemini-1.0-pro");
        assert_eq!(GoogleModel::Gemini15Pro.as_str(), "gemini-1.5-pro");
        assert_eq!(GoogleModel::Gemini15Flash.as_str(), "gemini-1.5-flash");
        assert_eq!(GoogleModel::Gemini15Ultra.as_str(), "gemini-1.5-ultra");
    }

    #[test]
    fn test_model_supports_tools() {
        assert!(GoogleModel::Gemini10Pro.supports_tools());
        assert!(GoogleModel::Gemini15Pro.supports_tools());
        assert!(GoogleModel::Gemini15Flash.supports_tools());
        assert!(GoogleModel::Gemini15Ultra.supports_tools());
    }

    #[test]
    fn test_model_context_window() {
        assert_eq!(GoogleModel::Gemini10Pro.context_window(), 32_768);
        assert_eq!(GoogleModel::Gemini15Pro.context_window(), 1_000_000);
        assert_eq!(GoogleModel::Gemini15Flash.context_window(), 1_000_000);
        assert_eq!(GoogleModel::Gemini15Ultra.context_window(), 1_000_000);
    }

    #[test]
    fn test_model_from_str() {
        assert_eq!(
            "gemini-1.0-pro".parse::<GoogleModel>().unwrap(),
            GoogleModel::Gemini10Pro
        );
        assert_eq!(
            "gemini-1.5-pro".parse::<GoogleModel>().unwrap(),
            GoogleModel::Gemini15Pro
        );
        assert_eq!(
            "gemini-1.5-flash".parse::<GoogleModel>().unwrap(),
            GoogleModel::Gemini15Flash
        );
        assert_eq!(
            "gemini-1.5-ultra".parse::<GoogleModel>().unwrap(),
            GoogleModel::Gemini15Ultra
        );
        assert!("invalid-model".parse::<GoogleModel>().is_err());
    }

    #[test]
    fn test_google_content_part_from_string() {
        let part: GoogleContentPart = "Hello".to_string().into();
        match part {
            GoogleContentPart::Text { text } => {
                assert_eq!(text, "Hello");
            }
            _ => panic!("Expected Text variant"),
        }
    }
}
