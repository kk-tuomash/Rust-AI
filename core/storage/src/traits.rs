//! Storage abstraction for Agent Nexus

use async_trait::async_trait;
use agent_nexus_types::{Message, Session};

/// Storage trait for abstracting storage backends
#[async_trait]
pub trait Storage: Send + Sync {
    /// Create a new item
    async fn create<T>(&self, item: &T) -> Result<(), StorageError>
    where
        T: Storable;

    /// Read an item by ID
    async fn read<T>(&self, id: &str) -> Result<Option<T>, StorageError>
    where
        T: Storable;

    /// Update an existing item
    async fn update<T>(&self, item: &T) -> Result<(), StorageError>
    where
        T: Storable;

    /// Delete an item by ID
    async fn delete<T>(&self, id: &str) -> Result<(), StorageError>
    where
        T: Storable;

    /// List all items of a type
    async fn list<T>(&self) -> Result<Vec<T>, StorageError>
    where
        T: Storable;

    /// Query items with filters
    async fn query<T>(&self, filters: &QueryFilters) -> Result<Vec<T>, StorageError>
    where
        T: Storable;

    /// Check if an item exists
    async fn exists<T>(&self, id: &str) -> Result<bool, StorageError>
    where
        T: Storable;
}

/// Trait for types that can be stored
pub trait Storable: Send + Sync {
    /// Get the unique ID for this item
    fn id(&self) -> &str;

    /// Get the collection name for this type
    fn collection_name() -> &'static str;
}

/// Query filters for storage queries
#[derive(Debug, Clone, Default)]
pub struct QueryFilters {
    /// Filter by ID
    pub id: Option<String>,

    /// Filter by field values
    pub field_filters: Vec<FieldFilter>,

    /// Limit results
    pub limit: Option<usize>,

    /// Offset results
    pub offset: Option<usize>,

    /// Sort order
    pub sort: Option<SortOrder>,
}

/// Field filter
#[derive(Debug, Clone)]
pub struct FieldFilter {
    /// Field name
    pub field: String,

    /// Filter operation
    pub op: FilterOp,

    /// Value to compare against
    pub value: serde_json::Value,
}

/// Filter operation
#[derive(Debug, Clone, PartialEq)]
pub enum FilterOp {
    /// Equal
    Eq,

    /// Not equal
    Ne,

    /// Greater than
    Gt,

    /// Greater than or equal
    Gte,

    /// Less than
    Lt,

    /// Less than or equal
    Lte,

    /// Contains (for strings/arrays)
    Contains,

    /// In array
    In,

    /// Not in array
    NotIn,
}

/// Sort order
#[derive(Debug, Clone)]
pub struct SortOrder {
    /// Field to sort by
    pub field: String,

    /// Sort direction
    pub direction: SortDirection,
}

/// Sort direction
#[derive(Debug, Clone, PartialEq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// Storage-specific errors
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    /// Not found
    #[error("Not found: {0}")]
    NotFound(String),

    /// Already exists
    #[error("Already exists: {0}")]
    AlreadyExists(String),

    /// Invalid data
    #[error("Invalid data: {0}")]
    InvalidData(String),

    /// Constraint violation
    #[error("Constraint violation: {0}")]
    ConstraintViolation(String),

    /// Transaction error
    #[error("Transaction error: {0}")]
    TransactionError(String),

    /// Connection error
    #[error("Connection error: {0}")]
    ConnectionError(String),

    /// Serialization error
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Deserialization error
    #[error("Deserialization error: {0}")]
    Deserialization(String),

    /// Internal error
    #[error("Internal error: {0}")]
    Internal(String),

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<serde_json::Error> for StorageError {
    fn from(err: serde_json::Error) -> Self {
        StorageError::Serialization(err.to_string())
    }
}

/// Implement Storable for Session
impl Storable for Session {
    fn id(&self) -> &str {
        &self.id
    }

    fn collection_name() -> &'static str {
        "sessions"
    }
}

/// Implement Storable for Message
impl Storable for Message {
    fn id(&self) -> &str {
        match self {
            Message::User { id, .. } => id,
            Message::Assistant { id, .. } => id,
            Message::System { id, .. } => id,
        }
    }

    fn collection_name() -> &'static str {
        "messages"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_error_display() {
        let err = StorageError::NotFound("test".to_string());
        assert!(err.to_string().contains("Not found"));
    }

    #[test]
    fn test_storable_session() {
        let session = Session::new("test", agent_nexus_types::SessionConfig::default());
        assert_eq!(session.id(), session.id());
        assert_eq!(Session::collection_name(), "sessions");
    }

    #[test]
    fn test_storable_message() {
        let msg = Message::user(vec![]);
        assert_eq!(msg.id(), msg.id());
        assert_eq!(Message::collection_name(), "messages");
    }
}
