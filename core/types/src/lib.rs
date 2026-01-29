//! Core types for Agent Nexus
//!
//! This crate defines the fundamental data types used throughout the system,
//! including messages, tool calls, sessions, and agent configurations.

pub mod message;
pub mod tool;
pub mod session;
pub mod agent;
pub mod common;

// Re-export commonly used types
pub use message::{Message, MessagePart, TextPart, ToolPart, FilePart, ReasoningPart};
pub use tool::{ToolCall, ToolResult, ToolMetadata};
pub use session::{Session, SessionConfig, SessionState};
pub use agent::{Agent, AgentConfig, AgentMode, AgentPermissions};
pub use common::{Id, Timestamp, Metadata};
