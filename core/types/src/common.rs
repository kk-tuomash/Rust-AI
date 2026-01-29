//! Common types used across Agent Nexus

use uuid::Uuid;

/// A unique identifier
pub type Id = String;

/// A timestamp
pub type Timestamp = chrono::DateTime<chrono::Utc>;

/// Optional metadata
pub type Metadata = Option<serde_json::Value>;

/// Generate a new unique ID
pub fn generate_id() -> Id {
    Uuid::new_v4().to_string()
}

/// Current timestamp
pub fn now() -> Timestamp {
    chrono::Utc::now()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id() {
        let id1 = generate_id();
        let id2 = generate_id();
        assert_ne!(id1, id2);
        assert_eq!(id1.len(), 36); // UUID length
    }

    #[test]
    fn test_now() {
        let t1 = now();
        std::thread::sleep(std::time::Duration::from_millis(10));
        let t2 = now();
        assert!(t2 > t1);
    }
}
