//! Tool executor for managing tool execution

use std::collections::HashSet;
use std::time::Instant;
use tokio::sync::Semaphore;
use tracing::{debug, info};

use super::traits::{ToolContext, ToolError};
use super::registry::ToolRegistry;
use agent_nexus_types::{ToolCall, ToolResult};

/// Tool executor with doom loop detection and rate limiting
pub struct ToolExecutor {
    /// Tool registry
    registry: ToolRegistry,

    /// Semaphore for limiting concurrent executions
    semaphore: Semaphore,

    /// Doom loop detection tracking
    call_history: std::sync::Arc<tokio::sync::RwLock<Vec<CallRecord>>>,
}

impl ToolExecutor {
    /// Create a new tool executor
    pub fn new(registry: ToolRegistry, max_concurrent: usize) -> Self {
        Self {
            registry,
            semaphore: Semaphore::new(max_concurrent),
            call_history: std::sync::Arc::new(tokio::sync::RwLock::new(Vec::new())),
        }
    }

    /// Execute a single tool call
    pub async fn execute(
        &self,
        call: &ToolCall,
        context: &ToolContext,
    ) -> Result<ToolResult, ToolError> {
        // Check for doom loop
        self.check_doom_loop(call)?;

        // Acquire semaphore
        let _permit = self.semaphore.acquire().await.map_err(|_| {
            ToolError::Internal("Failed to acquire semaphore".to_string())
        })?;

        // Record call
        let record = CallRecord {
            tool_name: call.name.clone(),
            timestamp: Instant::now(),
            args_hash: self.hash_args(&call.arguments),
        };

        {
            let mut history = self.call_history.write().await;
            history.push(record.clone());
            // Keep only last 100 calls
            if history.len() > 100 {
                history.remove(0);
            }
        }

        // Execute tool
        let start = Instant::now();
        debug!("Executing tool: {}", call.name);

        let result = self.registry.execute(call, context).await;

        let duration = start.elapsed();
        info!(
            "Tool {} executed in {:?}",
            call.name,
            duration
        );

        result
    }

    /// Execute multiple tool calls in parallel
    pub async fn execute_parallel(
        &self,
        calls: &[ToolCall],
        context: &ToolContext,
    ) -> Vec<Result<ToolResult, ToolError>> {
        let futures: Vec<_> = calls
            .iter()
            .map(|call| self.execute(call, context))
            .collect();

        futures::future::join_all(futures).await
    }

    /// Check for doom loop (repeated tool calls with same arguments)
    fn check_doom_loop(&self, call: &ToolCall) -> Result<(), ToolError> {
        let history = self.call_history.blocking_read();
        let args_hash = self.hash_args(&call.arguments);

        // Check if same tool was called 3+ times with same args in last 10 calls
        let recent_calls: HashSet<_> = history
            .iter()
            .rev()
            .take(10)
            .filter(|r| r.tool_name == call.name && r.args_hash == args_hash)
            .collect();

        if recent_calls.len() >= 3 {
            return Err(ToolError::ExecutionFailed(
                "Doom loop detected: tool called repeatedly with same arguments".to_string(),
            ));
        }

        Ok(())
    }

    /// Hash tool arguments for comparison
    fn hash_args(&self, args: &serde_json::Value) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        args.to_string().hash(&mut hasher);
        hasher.finish()
    }

    /// Get the tool registry
    pub fn registry(&self) -> &ToolRegistry {
        &self.registry
    }

    /// Clear call history
    pub async fn clear_history(&self) {
        let mut history = self.call_history.write().await;
        history.clear();
        info!("Cleared tool call history");
    }
}

impl Clone for ToolExecutor {
    fn clone(&self) -> Self {
        Self {
            registry: self.registry.clone(),
            semaphore: Semaphore::new(self.semaphore.available_permits()),
            call_history: self.call_history.clone(),
        }
    }
}

/// Record of a tool call for doom loop detection
#[derive(Debug, Clone, Eq, PartialEq)]
struct CallRecord {
    tool_name: String,
    timestamp: Instant,
    args_hash: u64,
}

impl std::hash::Hash for CallRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // Only hash the tool name and args hash, not the timestamp
        // because Instant doesn't implement Hash
        self.tool_name.hash(state);
        self.args_hash.hash(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_executor_creation() {
        let registry = ToolRegistry::new();
        let executor = ToolExecutor::new(registry, 10);
        assert_eq!(executor.semaphore.available_permits(), 10);
    }

    #[test]
    fn test_args_hash() {
        let args1 = serde_json::json!({"key": "value"});
        let args2 = serde_json::json!({"key": "value"});
        let args3 = serde_json::json!({"key": "different"});

        let registry = ToolRegistry::new();
        let executor = ToolExecutor::new(registry, 10);

        assert_eq!(executor.hash_args(&args1), executor.hash_args(&args2));
        assert_ne!(executor.hash_args(&args1), executor.hash_args(&args3));
    }
}
