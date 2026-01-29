//! Approval workflow

/// Approval status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalStatus {
    /// Pending approval
    Pending,
    /// Approved
    Approved,
    /// Denied
    Denied,
    /// Cancelled
    Cancelled,
}

/// Approval request
#[derive(Debug, Clone)]
pub struct ApprovalRequest {
    /// Request ID
    pub id: String,

    /// Requester identifier
    pub requester: String,

    /// Resource being accessed
    pub resource: String,

    /// Action being performed
    pub action: String,

    /// Approval status
    pub status: ApprovalStatus,

    /// Creation timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// Resolution timestamp (if resolved)
    pub resolved_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Approver (if resolved)
    pub approver: Option<String>,

    /// Reason for approval/denial (if resolved)
    pub reason: Option<String>,
}

impl ApprovalRequest {
    /// Create a new approval request
    pub fn new(requester: String, resource: String, action: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            requester,
            resource,
            action,
            status: ApprovalStatus::Pending,
            created_at: chrono::Utc::now(),
            resolved_at: None,
            approver: None,
            reason: None,
        }
    }

    /// Approve the request
    pub fn approve(&mut self, approver: String, reason: Option<String>) {
        self.status = ApprovalStatus::Approved;
        self.resolved_at = Some(chrono::Utc::now());
        self.approver = Some(approver);
        self.reason = reason;
    }

    /// Deny the request
    pub fn deny(&mut self, approver: String, reason: Option<String>) {
        self.status = ApprovalStatus::Denied;
        self.resolved_at = Some(chrono::Utc::now());
        self.approver = Some(approver);
        self.reason = reason;
    }

    /// Cancel the request
    pub fn cancel(&mut self) {
        self.status = ApprovalStatus::Cancelled;
        self.resolved_at = Some(chrono::Utc::now());
    }

    /// Check if the request is pending
    pub fn is_pending(&self) -> bool {
        matches!(self.status, ApprovalStatus::Pending)
    }

    /// Check if the request is approved
    pub fn is_approved(&self) -> bool {
        matches!(self.status, ApprovalStatus::Approved)
    }

    /// Check if the request is denied
    pub fn is_denied(&self) -> bool {
        matches!(self.status, ApprovalStatus::Denied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_approval_request_creation() {
        let request = ApprovalRequest::new(
            "user1".to_string(),
            "resource1".to_string(),
            "read".to_string(),
        );

        assert!(request.is_pending());
        assert_eq!(request.requester, "user1");
    }

    #[test]
    fn test_approval_request_approve() {
        let mut request = ApprovalRequest::new(
            "user1".to_string(),
            "resource1".to_string(),
            "read".to_string(),
        );

        request.approve("admin".to_string(), Some("Good to go".to_string()));

        assert!(request.is_approved());
        assert_eq!(request.approver, Some("admin".to_string()));
        assert_eq!(request.reason, Some("Good to go".to_string()));
    }

    #[test]
    fn test_approval_request_deny() {
        let mut request = ApprovalRequest::new(
            "user1".to_string(),
            "resource1".to_string(),
            "read".to_string(),
        );

        request.deny("admin".to_string(), Some("Not authorized".to_string()));

        assert!(request.is_denied());
        assert_eq!(request.approver, Some("admin".to_string()));
        assert_eq!(request.reason, Some("Not authorized".to_string()));
    }

    #[test]
    fn test_approval_request_cancel() {
        let mut request = ApprovalRequest::new(
            "user1".to_string(),
            "resource1".to_string(),
            "read".to_string(),
        );

        request.cancel();

        assert!(!request.is_pending());
        assert!(!request.is_approved());
        assert!(!request.is_denied());
    }
}
