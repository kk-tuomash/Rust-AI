//! Unified error types for Agent Nexus

use agent_nexus_core_llm::{LLMError, ProviderError};
use agent_nexus_core_tools::ToolError;
use agent_nexus_core_agents::AgentError;
use agent_nexus_core_storage::StorageError;
use thiserror::Error;

/// Unified error type for Agent Nexus
#[derive(Debug, Error)]
pub enum NexusError {
    /// LLM-related error
    #[error("LLM error: {0}")]
    LLM(#[from] LLMError),

    /// Provider error
    #[error("Provider error: {0}")]
    Provider(#[from] ProviderError),

    /// Tool execution error
    #[error("Tool error: {0}")]
    Tool(#[from] ToolError),

    /// Agent error
    #[error("Agent error: {0}")]
    Agent(#[from] AgentError),

    /// Storage error
    #[error("Storage error: {0}")]
    Storage(#[from] StorageError),

    /// Configuration error
    #[error("Configuration error: {0}")]
    Config(String),

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Serialization error
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Deserialization error
    #[error("Deserialization error: {0}")]
    Deserialization(String),

    /// Validation error
    #[error("Validation error: {0}")]
    Validation(String),

    /// Internal error
    #[error("Internal error: {0}")]
    Internal(String),

    /// Other errors
    #[error("Error: {0}")]
    Other(String),
}

impl From<serde_json::Error> for NexusError {
    fn from(err: serde_json::Error) -> Self {
        NexusError::Serialization(err.to_string())
    }
}

/// Result type alias for Agent Nexus
pub type NexusResult<T> = Result<T, NexusError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nexus_error_display() {
        let err = NexusError::Config("test".to_string());
        assert!(err.to_string().contains("Configuration error"));
    }

    #[test]
    fn test_nexus_result() {
        type Result = NexusResult<String>;

        let ok: Result = Ok("success".to_string());
        assert!(ok.is_ok());

        let err: Result = Err(NexusError::Internal("test".to_string()));
        assert!(err.is_err());
    }
}
