// Test fixtures for Agent Nexus
// Provides pre-configured test data

use serde_json::json;

/// Sample message fixtures
pub mod messages {
    use crate::core_types::Message;

    pub fn sample_user_message() -> Message {
        Message::User {
            id: "msg-1".to_string(),
            role: "user".to_string(),
            parts: vec![],
            created_at: chrono::Utc::now(),
        }
    }

    pub fn sample_assistant_message() -> Message {
        Message::Assistant {
            id: "msg-2".to_string(),
            role: "assistant".to_string(),
            parts: vec![],
            created_at: chrono::Utc::now(),
        }
    }
}

/// Sample session fixtures
pub mod sessions {
    pub fn sample_session_id() -> String {
        "session-123".to_string()
    }
}

/// Sample tool call fixtures
pub mod tools {
    pub fn sample_tool_call() -> serde_json::Value {
        json!({
            "name": "test_tool",
            "parameters": {"param1": "value1"}
        })
    }
}
