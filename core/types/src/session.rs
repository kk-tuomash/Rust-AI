//! Session types for Agent Nexus
//!
//! Defines structures for managing conversation sessions.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A conversation session
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Session {
    /// Unique session ID
    pub id: String,
    /// Session title
    pub title: String,
    /// Session configuration
    pub config: SessionConfig,
    /// Current session state
    pub state: SessionState,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last updated timestamp
    pub updated_at: DateTime<Utc>,
    /// Optional metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

impl Session {
    /// Create a new session
    pub fn new(title: impl Into<String>, config: SessionConfig) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title: title.into(),
            config,
            state: SessionState::Active,
            created_at: now,
            updated_at: now,
            metadata: None,
        }
    }

    /// Get session ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Update session timestamp
    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }
}

/// Session configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionConfig {
    /// Maximum context window size in tokens
    pub max_tokens: u32,
    /// Enable context compaction
    pub enable_compaction: bool,
    /// Compaction threshold (when to compact)
    pub compaction_threshold: f32,
    /// Enable prompt caching
    pub enable_caching: bool,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            max_tokens: 128000,
            enable_compaction: true,
            compaction_threshold: 0.8,
            enable_caching: true,
        }
    }
}

/// Session state
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "status")]
pub enum SessionState {
    /// Session is active
    Active,
    /// Session is paused
    Paused,
    /// Session is archived
    Archived,
    /// Session is deleted
    Deleted,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_creation() {
        let session = Session::new("Test Session", SessionConfig::default());
        assert_eq!(session.title, "Test Session");
        assert!(!session.id().is_empty());
    }

    #[tokio::test]
    async fn test_session_touch() {
        let mut session = Session::new("Test", SessionConfig::default());
        let before = session.updated_at;
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        session.touch();
        assert!(session.updated_at > before);
    }

    #[test]
    fn test_session_config_default() {
        let config = SessionConfig::default();
        assert_eq!(config.max_tokens, 128000);
        assert!(config.enable_compaction);
    }
}
