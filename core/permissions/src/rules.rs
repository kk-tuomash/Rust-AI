//! Permission rules

use super::engine::PermissionAction;

/// Permission pattern
#[derive(Debug, Clone)]
pub struct PermissionPattern {
    /// Resource identifier
    pub resource: String,

    /// Action identifier
    pub action: String,
}

/// Permission rule
#[derive(Debug, Clone)]
pub struct PermissionRule {
    /// Permission pattern
    pub pattern: PermissionPattern,

    /// Action to take
    pub action: PermissionAction,
}

impl PermissionRule {
    /// Check if this rule matches a pattern
    pub fn matches(&self, pattern: &PermissionPattern) -> bool {
        self.pattern.resource == pattern.resource && self.pattern.action == pattern.action
    }

    /// Create a new permission rule
    pub fn new(resource: String, action: String, permission_action: PermissionAction) -> Self {
        Self {
            pattern: PermissionPattern { resource, action },
            action: permission_action,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_matches() {
        let rule = PermissionRule::new(
            "test-resource".to_string(),
            "read".to_string(),
            PermissionAction::Allow,
        );

        let pattern = PermissionPattern {
            resource: "test-resource".to_string(),
            action: "read".to_string(),
        };

        assert!(rule.matches(&pattern));
    }

    #[test]
    fn test_rule_not_matches() {
        let rule = PermissionRule::new(
            "test-resource".to_string(),
            "read".to_string(),
            PermissionAction::Allow,
        );

        let pattern = PermissionPattern {
            resource: "test-resource".to_string(),
            action: "write".to_string(),
        };

        assert!(!rule.matches(&pattern));
    }
}
