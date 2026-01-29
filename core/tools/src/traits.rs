//! Core tool abstraction

use async_trait::async_trait;
use agent_nexus_types::{ToolCall, ToolMetadata, ToolResult};

/// Tool execution context
#[derive(Debug, Clone)]
pub struct ToolContext {
    /// Session ID
    pub session_id: Option<String>,

    /// Agent ID
    pub agent_id: Option<String>,

    /// Message history
    pub message_history: Vec<agent_nexus_types::Message>,

    /// Abort signal
    #[cfg(feature = "tokio")]
    pub abort: Option<tokio_util::sync::CancellationToken>,
}

impl ToolContext {
    /// Create a new tool context
    pub fn new(
        session_id: Option<String>,
        agent_id: Option<String>,
        message_history: Vec<agent_nexus_types::Message>,
    ) -> Self {
        Self {
            session_id,
            agent_id,
            message_history,
            #[cfg(feature = "tokio")]
            abort: None,
        }
    }
}

/// Tool trait for defining executable tools
#[async_trait]
pub trait Tool: Send + Sync {
    /// Get tool metadata
    fn metadata(&self) -> &ToolMetadata;

    /// Execute the tool
    ///
    /// # Arguments
    /// * `call` - The tool call to execute
    /// * `context` - Execution context
    ///
    /// # Returns
    /// The result of tool execution
    async fn execute(
        &self,
        call: &ToolCall,
        context: &ToolContext,
    ) -> Result<ToolResult, ToolError>;

    /// Validate tool arguments
    ///
    /// # Arguments
    /// * `arguments` - Tool arguments to validate
    ///
    /// # Returns
    /// Ok if valid, Error if invalid
    fn validate_arguments(&self, arguments: &serde_json::Value) -> Result<(), ToolError> {
        // Default implementation does basic JSON validation
        if !arguments.is_object() {
            return Err(ToolError::InvalidArguments(
                "Arguments must be a JSON object".to_string(),
            ));
        }
        Ok(())
    }

    /// Get tool name
    fn name(&self) -> &str {
        &self.metadata().name
    }

    /// Get tool description
    fn description(&self) -> &str {
        &self.metadata().description
    }

    /// Get tool category
    fn category(&self) -> &str {
        &self.metadata().category
    }

    /// Check if tool is async
    fn is_async(&self) -> bool {
        true
    }
}

/// Tool-specific errors
#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    /// Invalid arguments
    #[error("Invalid arguments: {0}")]
    InvalidArguments(String),

    /// Execution failed
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),

    /// Permission denied
    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    /// Not found
    #[error("Not found: {0}")]
    NotFound(String),

    /// Timeout
    #[error("Tool execution timed out")]
    Timeout,

    /// Canceled
    #[error("Tool execution was canceled")]
    Canceled,

    /// Internal error
    #[error("Internal error: {0}")]
    Internal(String),

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Serialization error
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Other errors
    #[error("Tool error: {0}")]
    Other(String),
}

impl From<serde_json::Error> for ToolError {
    fn from(err: serde_json::Error) -> Self {
        ToolError::Serialization(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_error_display() {
        let err = ToolError::InvalidArguments("test".to_string());
        assert!(err.to_string().contains("Invalid arguments"));
    }

    #[test]
    fn test_tool_context_creation() {
        let context = ToolContext::new(None, None, vec![]);
        assert!(context.session_id.is_none());
        assert!(context.agent_id.is_none());
        assert!(context.message_history.is_empty());
    }
}
