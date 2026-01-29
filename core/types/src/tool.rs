//! Tool types for Agent Nexus
//!
//! Defines structures for tool calls, results, and metadata.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A tool call made by an agent
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolCall {
    /// Unique tool call ID
    pub id: String,
    /// Tool name
    pub name: String,
    /// Tool arguments (JSON object)
    pub arguments: serde_json::Value,
}

impl ToolCall {
    /// Create a new tool call
    pub fn new(name: impl Into<String>, arguments: serde_json::Value) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            arguments,
        }
    }

    /// Get tool call ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get tool name
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Result of executing a tool
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolResult {
    /// Tool call ID this result corresponds to
    pub tool_call_id: String,
    /// Execution success status
    pub success: bool,
    /// Result content (if successful)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Error message (if failed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Execution time in milliseconds
    pub duration_ms: u64,
}

impl ToolResult {
    /// Create a successful result
    pub fn success(tool_call_id: impl Into<String>, content: impl Into<String>, duration_ms: u64) -> Self {
        Self {
            tool_call_id: tool_call_id.into(),
            success: true,
            content: Some(content.into()),
            error: None,
            duration_ms,
        }
    }

    /// Create a failed result
    pub fn error(tool_call_id: impl Into<String>, error: impl Into<String>, duration_ms: u64) -> Self {
        Self {
            tool_call_id: tool_call_id.into(),
            success: false,
            content: None,
            error: Some(error.into()),
            duration_ms,
        }
    }
}

/// Tool metadata
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolMetadata {
    /// Tool name
    pub name: String,
    /// Tool description
    pub description: String,
    /// Tool parameters schema (JSON Schema)
    pub parameters: serde_json::Value,
    /// Tool category
    pub category: String,
}

impl ToolMetadata {
    /// Create new tool metadata
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: serde_json::Value,
        category: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            parameters,
            category: category.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_call_creation() {
        let call = ToolCall::new("test_tool", serde_json::json!({"param": "value"}));
        assert_eq!(call.name(), "test_tool");
        assert!(!call.id().is_empty());
    }

    #[test]
    fn test_tool_result_success() {
        let result = ToolResult::success("call-1", "Success!", 100);
        assert!(result.success);
        assert_eq!(result.content, Some("Success!".to_string()));
        assert!(result.error.is_none());
    }

    #[test]
    fn test_tool_result_error() {
        let result = ToolResult::error("call-1", "Error!", 50);
        assert!(!result.success);
        assert_eq!(result.error, Some("Error!".to_string()));
        assert!(result.content.is_none());
    }

    #[test]
    fn test_tool_metadata() {
        let metadata = ToolMetadata::new(
            "read_file",
            "Read a file",
            serde_json::json!({"type": "object"}),
            "file",
        );
        assert_eq!(metadata.name, "read_file");
        assert_eq!(metadata.category, "file");
    }
}
