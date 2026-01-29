//! Core permission management for Agent Nexus

pub mod engine;
pub mod rules;
pub mod cache;
pub mod approval;

pub use engine::{PermissionEngine, PermissionAction};
pub use rules::{PermissionRule, PermissionPattern};
