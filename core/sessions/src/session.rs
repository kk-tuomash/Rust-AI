//! Session management

use serde::{Deserialize, Serialize};

/// Session management for Agent Nexus
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// Session ID
    pub id: String,

    /// Session metadata
    pub metadata: SessionMetadata,
}

/// Session metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMetadata {
    /// Creation timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// Last activity timestamp
    pub last_activity: chrono::DateTime<chrono::Utc>,

    /// Session state
    pub state: SessionState,
}

/// Session state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SessionState {
    /// Session is active
    Active,
    /// Session is paused
    Paused,
    /// Session is closed
    Closed,
}

impl Session {
    /// Create a new session
    pub fn new(id: String) -> Self {
        let now = chrono::Utc::now();
        Self {
            id,
            metadata: SessionMetadata {
                created_at: now,
                last_activity: now,
                state: SessionState::Active,
            },
        }
    }

    /// Update session activity
    pub fn update_activity(&mut self) {
        self.metadata.last_activity = chrono::Utc::now();
    }

    /// Close the session
    pub fn close(&mut self) {
        self.metadata.state = SessionState::Closed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_creation() {
        let session = Session::new("test-session".to_string());
        assert_eq!(session.id, "test-session");
        assert!(matches!(session.metadata.state, SessionState::Active));
    }

    #[test]
    fn test_session_activity_update() {
        let mut session = Session::new("test-session".to_string());
        session.update_activity();
        assert!(matches!(session.metadata.state, SessionState::Active));
    }

    #[test]
    fn test_session_close() {
        let mut session = Session::new("test-session".to_string());
        session.close();
        assert!(matches!(session.metadata.state, SessionState::Closed));
    }
}
