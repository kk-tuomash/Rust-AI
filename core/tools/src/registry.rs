//! Tool registry for managing available tools

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

use super::traits::{Tool, ToolContext, ToolError};
use agent_nexus_types::{ToolCall, ToolMetadata, ToolResult};

/// Tool registry for managing available tools
#[derive(Clone)]
pub struct ToolRegistry {
    /// Registered tools
    tools: Arc<RwLock<HashMap<String, Arc<dyn Tool>>>>,

    /// Tool metadata cache
    metadata: Arc<RwLock<HashMap<String, ToolMetadata>>>,
}

impl ToolRegistry {
    /// Create a new tool registry
    pub fn new() -> Self {
        Self {
            tools: Arc::new(RwLock::new(HashMap::new())),
            metadata: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a tool
    pub async fn register(&self, tool: Arc<dyn Tool>) -> Result<(), ToolError> {
        let name = tool.name().to_string();
        let metadata = tool.metadata().clone();

        let mut tools = self.tools.write().await;
        let mut meta_cache = self.metadata.write().await;

        tools.insert(name.clone(), tool);
        meta_cache.insert(name.clone(), metadata);

        info!("Registered tool: {}", name);
        Ok(())
    }

    /// Get a tool by name
    pub async fn get_tool(&self, name: &str) -> Result<Arc<dyn Tool>, ToolError> {
        let tools = self.tools.read().await;
        tools
            .get(name)
            .cloned()
            .ok_or_else(|| ToolError::NotFound(name.to_string()))
    }

    /// List all registered tools
    pub async fn list_tools(&self) -> Vec<String> {
        let tools = self.tools.read().await;
        tools.keys().cloned().collect()
    }

    /// Get tool metadata for all tools
    pub async fn get_all_metadata(&self) -> Vec<ToolMetadata> {
        let metadata = self.metadata.read().await;
        metadata.values().cloned().collect()
    }

    /// Get metadata for a specific tool
    pub async fn get_metadata(&self, name: &str) -> Option<ToolMetadata> {
        let metadata = self.metadata.read().await;
        metadata.get(name).cloned()
    }

    /// Check if a tool is registered
    pub async fn has_tool(&self, name: &str) -> bool {
        let tools = self.tools.read().await;
        tools.contains_key(name)
    }

    /// Unregister a tool
    pub async fn unregister(&self, name: &str) -> Result<(), ToolError> {
        let mut tools = self.tools.write().await;
        let mut metadata = self.metadata.write().await;

        if tools.remove(name).is_some() {
            metadata.remove(name);
            info!("Unregistered tool: {}", name);
            Ok(())
        } else {
            warn!("Attempted to unregister non-existent tool: {}", name);
            Err(ToolError::NotFound(name.to_string()))
        }
    }

    /// Clear all tools
    pub async fn clear(&self) {
        let mut tools = self.tools.write().await;
        let mut metadata = self.metadata.write().await;
        let count = tools.len();
        tools.clear();
        metadata.clear();
        info!("Cleared {} tools from registry", count);
    }

    /// Execute a tool call
    pub async fn execute(
        &self,
        call: &ToolCall,
        context: &ToolContext,
    ) -> Result<ToolResult, ToolError> {
        let tool = self.get_tool(&call.name).await?;

        // Validate arguments
        tool.validate_arguments(&call.arguments)?;

        // Execute tool
        tool.execute(call, context).await
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mock tool for testing
    struct MockTool {
        meta: ToolMetadata,
    }

    #[async_trait::async_trait]
    impl Tool for MockTool {
        fn metadata(&self) -> &ToolMetadata {
            &self.meta
        }

        async fn execute(
            &self,
            call: &ToolCall,
            _context: &ToolContext,
        ) -> Result<ToolResult, ToolError> {
            Ok(ToolResult::success(call.id.clone(), "success", 0))
        }
    }

    impl MockTool {
        fn new(meta: ToolMetadata) -> Self {
            Self { meta }
        }
    }

    #[tokio::test]
    async fn test_registry_creation() {
        let registry = ToolRegistry::new();
        assert!(registry.list_tools().await.is_empty());
    }

    #[tokio::test]
    async fn test_tool_registration() {
        let registry = ToolRegistry::new();
        let meta = ToolMetadata::new("test", "Test tool", serde_json::json!({}), "test");
        let tool = MockTool::new(meta.clone());

        // Just test that registration doesn't panic
        let _ = registry.register(Arc::new(tool)).await;
        assert_eq!(registry.list_tools().await.len(), 1);
        assert_eq!(registry.get_metadata("test").await, Some(meta));
    }

    #[tokio::test]
    async fn test_tool_not_found() {
        let registry = ToolRegistry::new();
        let result = registry.get_tool("nonexistent").await;
        assert!(result.is_err());
    }
}
