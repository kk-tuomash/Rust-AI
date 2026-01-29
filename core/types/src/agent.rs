//! Agent types for Agent Nexus
//!
//! Defines structures for agents and their configurations.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// An AI agent
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Agent {
    /// Unique agent ID
    pub id: String,
    /// Agent name
    pub name: String,
    /// Agent description
    pub description: String,
    /// Agent configuration
    pub config: AgentConfig,
    /// Agent permissions
    pub permissions: AgentPermissions,
    /// Optional metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

impl Agent {
    /// Create a new agent
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        config: AgentConfig,
        permissions: AgentPermissions,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            description: description.into(),
            config,
            permissions,
            metadata: None,
        }
    }

    /// Get agent ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get agent name
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Agent configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentConfig {
    /// System prompt
    pub system_prompt: String,
    /// Model to use
    pub model: String,
    /// Temperature (0.0 to 1.0)
    pub temperature: f32,
    /// Maximum tokens to generate
    pub max_tokens: u32,
    /// Agent mode
    pub mode: AgentMode,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            system_prompt: "You are a helpful AI assistant.".to_string(),
            model: "claude-3.5-sonnet".to_string(),
            temperature: 0.7,
            max_tokens: 4096,
            mode: AgentMode::Primary,
        }
    }
}

/// Agent mode
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AgentMode {
    /// Primary agent
    Primary,
    /// Subagent
    Subagent,
    /// Can act as both primary and subagent
    All,
}

/// Agent permissions
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentPermissions {
    /// Allowed tools (empty means all tools allowed)
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub allowed_tools: Vec<String>,
    /// Denied tools
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub denied_tools: Vec<String>,
    /// Allowed file paths (glob patterns)
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub allowed_paths: Vec<String>,
    /// Denied file paths (glob patterns)
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub denied_paths: Vec<String>,
    /// Allow network access
    #[serde(skip_serializing_if = "std::ops::Not::not", default = "std::default::Default::default")]
    pub allow_network: bool,
    /// Allow remote execution
    #[serde(skip_serializing_if = "std::ops::Not::not", default = "std::default::Default::default")]
    pub allow_remote: bool,
}

impl AgentPermissions {
    /// Create new permissions with defaults (deny all)
    pub fn deny_all() -> Self {
        Self::default()
    }

    /// Create permissions that allow everything
    pub fn allow_all() -> Self {
        Self {
            allowed_tools: vec![],
            denied_tools: vec![],
            allowed_paths: vec![],
            denied_paths: vec![],
            allow_network: true,
            allow_remote: true,
        }
    }

    /// Check if a tool is allowed
    pub fn is_tool_allowed(&self, tool_name: &str) -> bool {
        // Explicit deny
        if self.denied_tools.contains(&tool_name.to_string()) {
            return false;
        }
        // If no explicit allow list, allow everything not denied
        if self.allowed_tools.is_empty() {
            return true;
        }
        // Check explicit allow
        self.allowed_tools.contains(&tool_name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_creation() {
        let agent = Agent::new(
            "Test Agent",
            "Test Description",
            AgentConfig::default(),
            AgentPermissions::deny_all(),
        );
        assert_eq!(agent.name, "Test Agent");
        assert!(!agent.id().is_empty());
    }

    #[test]
    fn test_agent_config_default() {
        let config = AgentConfig::default();
        assert_eq!(config.temperature, 0.7);
        assert_eq!(config.max_tokens, 4096);
    }

    #[test]
    fn test_permissions_deny_all() {
        let perms = AgentPermissions::deny_all();
        assert!(!perms.allow_network);
        assert!(!perms.allow_remote);
    }

    #[test]
    fn test_permissions_allow_all() {
        let perms = AgentPermissions::allow_all();
        assert!(perms.allow_network);
        assert!(perms.allow_remote);
        assert!(perms.is_tool_allowed("any_tool"));
    }

    #[test]
    fn test_permissions_explicit_deny() {
        let mut perms = AgentPermissions::allow_all();
        perms.denied_tools = vec!["dangerous_tool".to_string()];
        assert!(!perms.is_tool_allowed("dangerous_tool"));
        assert!(perms.is_tool_allowed("safe_tool"));
    }

    #[test]
    fn test_permissions_explicit_allow() {
        let mut perms = AgentPermissions::deny_all();
        perms.allowed_tools = vec!["safe_tool".to_string()];
        assert!(perms.is_tool_allowed("safe_tool"));
        assert!(!perms.is_tool_allowed("other_tool"));
    }
}
