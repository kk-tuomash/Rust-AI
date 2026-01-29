//! Message types for Agent Nexus
//!
//! Defines the structure of messages exchanged between users, agents, and tools.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::tool::{ToolCall, ToolResult};

/// A message in a conversation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
pub enum Message {
    /// User message
    User {
        /// Unique message ID
        id: String,
        /// Message parts (text, tool calls, files)
        parts: Vec<MessagePart>,
        /// Creation timestamp
        created_at: DateTime<Utc>,
        /// Optional metadata
        #[serde(skip_serializing_if = "Option::is_none")]
        metadata: Option<serde_json::Value>,
    },
    /// Assistant message
    Assistant {
        /// Unique message ID
        id: String,
        /// Message parts (text, tool results, reasoning)
        parts: Vec<MessagePart>,
        /// Creation timestamp
        created_at: DateTime<Utc>,
        /// Optional metadata
        #[serde(skip_serializing_if = "Option::is_none")]
        metadata: Option<serde_json::Value>,
    },
    /// System message
    System {
        /// Unique message ID
        id: String,
        /// Message content
        content: String,
        /// Creation timestamp
        created_at: DateTime<Utc>,
        /// Optional metadata
        #[serde(skip_serializing_if = "Option::is_none")]
        metadata: Option<serde_json::Value>,
    },
}

impl Message {
    /// Create a new user message
    pub fn user(parts: Vec<MessagePart>) -> Self {
        Message::User {
            id: Uuid::new_v4().to_string(),
            parts,
            created_at: Utc::now(),
            metadata: None,
        }
    }

    /// Create a new assistant message
    pub fn assistant(parts: Vec<MessagePart>) -> Self {
        Message::Assistant {
            id: Uuid::new_v4().to_string(),
            parts,
            created_at: Utc::now(),
            metadata: None,
        }
    }

    /// Create a new system message
    pub fn system(content: String) -> Self {
        Message::System {
            id: Uuid::new_v4().to_string(),
            content,
            created_at: Utc::now(),
            metadata: None,
        }
    }

    /// Get the message ID
    pub fn id(&self) -> &str {
        match self {
            Message::User { id, .. } => id,
            Message::Assistant { id, .. } => id,
            Message::System { id, .. } => id,
        }
    }

    /// Get message role
    pub fn role(&self) -> &str {
        match self {
            Message::User { .. } => "user",
            Message::Assistant { .. } => "assistant",
            Message::System { .. } => "system",
        }
    }
}

/// A part of a message (can be text, tool call, file, or reasoning)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
pub enum MessagePart {
    /// Text content
    Text(TextPart),
    /// Tool call
    Tool(ToolPart),
    /// File attachment
    File(FilePart),
    /// Reasoning/thinking
    Reasoning(ReasoningPart),
}

/// Text part of a message
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TextPart {
    /// Text content
    pub content: String,
    /// Optional annotations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annotations: Option<Vec<serde_json::Value>>,
}

impl TextPart {
    /// Create a new text part
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            annotations: None,
        }
    }
}

/// Tool call part of a message
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolPart {
    /// Tool call details
    pub tool_call: ToolCall,
    /// Optional tool result
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<ToolResult>,
}

impl ToolPart {
    /// Create a new tool part
    pub fn new(tool_call: ToolCall) -> Self {
        Self {
            tool_call,
            result: None,
        }
    }

    /// Create a tool part with result
    pub fn with_result(tool_call: ToolCall, result: ToolResult) -> Self {
        Self {
            tool_call,
            result: Some(result),
        }
    }
}

/// File part of a message
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FilePart {
    /// File path or URL
    pub path: String,
    /// File MIME type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// File size in bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// Optional file content (for small files)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<u8>>,
}

impl FilePart {
    /// Create a new file part
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            mime_type: None,
            size: None,
            content: None,
        }
    }
}

/// Reasoning part of a message (for models that support thinking)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReasoningPart {
    /// Reasoning content
    pub content: String,
    /// Token budget used for reasoning
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_budget: Option<u32>,
}

impl ReasoningPart {
    /// Create a new reasoning part
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            token_budget: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_creation() {
        let text_part = TextPart::new("Hello, world!");
        let message = Message::user(vec![MessagePart::Text(text_part)]);

        assert_eq!(message.role(), "user");
        assert!(!message.id().is_empty());
    }

    #[test]
    fn test_message_serialization() {
        let message = Message::user(vec![MessagePart::Text(TextPart::new("test"))]);
        let json = serde_json::to_string(&message).unwrap();
        assert!(json.contains("\"type\":\"User\""));
    }

    #[test]
    fn test_message_deserialization() {
        let json = r#"{"type":"User","id":"test-id","parts":[],"created_at":"2024-01-01T00:00:00Z"}"#;
        let message: Message = serde_json::from_str(json).unwrap();
        assert_eq!(message.id(), "test-id");
    }

    #[test]
    fn test_text_part() {
        let part = TextPart::new("test content");
        assert_eq!(part.content, "test content");
        assert!(part.annotations.is_none());
    }

    #[test]
    fn test_tool_part() {
        let tool_call = ToolCall {
            id: "call-1".to_string(),
            name: "test_tool".to_string(),
            arguments: serde_json::json!({}),
        };
        let part = ToolPart::new(tool_call.clone());
        assert_eq!(part.tool_call.id, "call-1");
        assert!(part.result.is_none());
    }
}
