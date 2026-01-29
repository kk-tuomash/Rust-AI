//! Agent trait and lifecycle management

use async_trait::async_trait;
use agent_nexus_types::{Agent, AgentConfig, AgentPermissions, Message};
use std::pin::Pin;
use futures::Stream;

/// Agent trait for defining agent behavior
#[async_trait]
pub trait AgentTrait: Send + Sync {
    /// Get agent ID
    fn id(&self) -> &str;

    /// Get agent name
    fn name(&self) -> &str;

    /// Get agent configuration
    fn config(&self) -> &AgentConfig;

    /// Get agent permissions
    fn permissions(&self) -> &AgentPermissions;

    /// Generate a response to a message
    ///
    /// # Arguments
    /// * `messages` - Conversation history
    ///
    /// # Returns
    /// The generated message
    async fn respond(&self, messages: &[Message]) -> Result<Message, AgentError>;

    /// Generate a streaming response
    ///
    /// # Arguments
    /// * `messages` - Conversation history
    ///
    /// # Returns
    /// A stream of message parts
    fn stream_response<'a>(
        &'a self,
        messages: &'a [Message],
    ) -> Pin<Box<dyn futures::Stream<Item = Result<agent_nexus_types::MessagePart, AgentError>> + Send + 'a>>;

    /// Update agent configuration
    async fn update_config(&mut self, config: AgentConfig) -> Result<(), AgentError>;

    /// Update agent permissions
    async fn update_permissions(&mut self, permissions: AgentPermissions) -> Result<(), AgentError>;
}

/// Agent-specific errors
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    /// Configuration error
    #[error("Configuration error: {0}")]
    ConfigError(String),

    /// Permission denied
    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    /// LLM error
    #[error("LLM error: {0}")]
    LLMError(String),

    /// Not found
    #[error("Not found: {0}")]
    NotFound(String),

    /// Invalid state
    #[error("Invalid state: {0}")]
    InvalidState(String),

    /// Internal error
    #[error("Internal error: {0}")]
    Internal(String),

    /// Other errors
    #[error("Agent error: {0}")]
    Other(String),
}

/// Simple agent implementation
pub struct SimpleAgent {
    agent: Agent,
}

impl SimpleAgent {
    /// Create a new simple agent
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        config: AgentConfig,
        permissions: AgentPermissions,
    ) -> Self {
        Self {
            agent: Agent::new(name, description, config, permissions),
        }
    }

    /// Get the underlying agent struct
    pub fn agent(&self) -> &Agent {
        &self.agent
    }

    /// Mutably get the underlying agent struct
    pub fn agent_mut(&mut self) -> &mut Agent {
        &mut self.agent
    }
}

#[async_trait]
impl AgentTrait for SimpleAgent {
    fn id(&self) -> &str {
        self.agent.id()
    }

    fn name(&self) -> &str {
        self.agent.name()
    }

    fn config(&self) -> &AgentConfig {
        &self.agent.config
    }

    fn permissions(&self) -> &AgentPermissions {
        &self.agent.permissions
    }

    async fn respond(&self, _messages: &[Message]) -> Result<Message, AgentError> {
        // This is a stub - real implementation would use LLM
        Err(AgentError::Internal("Not implemented".to_string()))
    }

    fn stream_response<'a>(
        &'a self,
        _messages: &'a [Message],
    ) -> Pin<Box<dyn futures::Stream<Item = Result<agent_nexus_types::MessagePart, AgentError>> + Send + 'a>> {
        // This is a stub - real implementation would use LLM streaming
        Box::pin(futures::stream::empty())
    }

    async fn update_config(&mut self, config: AgentConfig) -> Result<(), AgentError> {
        self.agent.config = config;
        Ok(())
    }

    async fn update_permissions(&mut self, permissions: AgentPermissions) -> Result<(), AgentError> {
        self.agent.permissions = permissions;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_creation() {
        let agent = SimpleAgent::new(
            "Test Agent",
            "Test Description",
            AgentConfig::default(),
            AgentPermissions::allow_all(),
        );
        assert_eq!(agent.name(), "Test Agent");
    }

    #[test]
    fn test_agent_error_display() {
        let err = AgentError::ConfigError("test".to_string());
        assert!(err.to_string().contains("Configuration error"));
    }
}
