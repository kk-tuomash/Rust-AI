//! Permission engine

use super::rules::{PermissionRule, PermissionPattern};

/// Permission action
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionAction {
    /// Allow action
    Allow,
    /// Deny action
    Deny,
    /// Action requires approval
    RequireApproval,
}

/// Permission engine for evaluating permissions
pub struct PermissionEngine {
    /// Permission rules
    rules: Vec<PermissionRule>,
}

impl PermissionEngine {
    /// Create a new permission engine
    pub fn new() -> Self {
        Self {
            rules: Vec::new(),
        }
    }

    /// Add a permission rule
    pub fn add_rule(&mut self, rule: PermissionRule) {
        self.rules.push(rule);
    }

    /// Evaluate permissions for an action
    pub fn evaluate(&self, pattern: &PermissionPattern) -> PermissionAction {
        for rule in &self.rules {
            if rule.matches(pattern) {
                return rule.action;
            }
        }
        PermissionAction::Deny // Default deny
    }

    /// Check if an action is allowed
    pub fn is_allowed(&self, pattern: &PermissionPattern) -> bool {
        matches!(self.evaluate(pattern), PermissionAction::Allow)
    }

    /// Get the number of rules
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
}

impl Default for PermissionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = PermissionEngine::new();
        assert_eq!(engine.rule_count(), 0);
    }

    #[test]
    fn test_engine_evaluate_default_deny() {
        let engine = PermissionEngine::new();
        let pattern = PermissionPattern {
            resource: "test-resource".to_string(),
            action: "read".to_string(),
        };
        assert_eq!(engine.evaluate(&pattern), PermissionAction::Deny);
    }

    #[test]
    fn test_engine_add_rule() {
        let mut engine = PermissionEngine::new();
        engine.add_rule(PermissionRule {
            pattern: PermissionPattern {
                resource: "test-resource".to_string(),
                action: "read".to_string(),
            },
            action: PermissionAction::Allow,
        });
        assert_eq!(engine.rule_count(), 1);

        let pattern = PermissionPattern {
            resource: "test-resource".to_string(),
            action: "read".to_string(),
        };
        assert_eq!(engine.evaluate(&pattern), PermissionAction::Allow);
    }
}
