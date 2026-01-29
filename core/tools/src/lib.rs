//! Core tool abstraction for Agent Nexus

pub mod traits;
pub mod registry;
pub mod executor;

pub use traits::{Tool, ToolContext, ToolError};
pub use registry::ToolRegistry;
pub use executor::ToolExecutor;