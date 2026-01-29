//! Permission cache

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use super::engine::PermissionAction;

/// Cached permission decision
#[derive(Debug, Clone)]
struct CachedDecision {
    /// Action
    action: PermissionAction,

    /// Timestamp when cached
    timestamp: Instant,

    /// Time to live
    ttl: Duration,
}

impl CachedDecision {
    /// Create a new cached decision
    pub fn new(action: PermissionAction, ttl: Duration) -> Self {
        Self {
            action,
            timestamp: Instant::now(),
            ttl,
        }
    }

    /// Check if the cache entry is expired
    pub fn is_expired(&self) -> bool {
        self.timestamp.elapsed() > self.ttl
    }

    /// Get the cached action
    pub fn action(&self) -> PermissionAction {
        self.action
    }
}

/// Permission cache for storing permission decisions
pub struct PermissionCache {
    /// Cached decisions
    cache: Arc<RwLock<HashMap<String, CachedDecision>>>,

    /// Default time to live
    default_ttl: Duration,
}

impl PermissionCache {
    /// Create a new permission cache
    pub fn new(default_ttl: Duration) -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            default_ttl,
        }
    }

    /// Get a cached decision
    pub async fn get(&self, key: &str) -> Option<PermissionAction> {
        let cache = self.cache.read().await;
        cache.get(key).and_then(|decision| {
            if decision.is_expired() {
                None
            } else {
                Some(decision.action())
            }
        })
    }

    /// Set a cached decision
    pub async fn set(&self, key: String, action: PermissionAction) {
        let mut cache = self.cache.write().await;
        cache.insert(key, CachedDecision::new(action, self.default_ttl));
    }

    /// Set a cached decision with custom TTL
    pub async fn set_with_ttl(&self, key: String, action: PermissionAction, ttl: Duration) {
        let mut cache = self.cache.write().await;
        cache.insert(key, CachedDecision::new(action, ttl));
    }

    /// Invalidate a cache entry
    pub async fn invalidate(&self, key: &str) {
        let mut cache = self.cache.write().await;
        cache.remove(key);
    }

    /// Clear all cached decisions
    pub async fn clear(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
    }

    /// Get the number of cached entries
    pub async fn size(&self) -> usize {
        let cache = self.cache.read().await;
        cache.len()
    }
}

impl Clone for PermissionCache {
    fn clone(&self) -> Self {
        Self {
            cache: self.cache.clone(),
            default_ttl: self.default_ttl,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_creation() {
        let cache = PermissionCache::new(Duration::from_secs(60));
        assert_eq!(cache.size().await, 0);
    }

    #[tokio::test]
    async fn test_cache_set_get() {
        let cache = PermissionCache::new(Duration::from_secs(60));
        cache.set("test-key".to_string(), PermissionAction::Allow).await;

        let action = cache.get("test-key").await;
        assert_eq!(action, Some(PermissionAction::Allow));
    }

    #[tokio::test]
    async fn test_cache_invalidate() {
        let cache = PermissionCache::new(Duration::from_secs(60));
        cache.set("test-key".to_string(), PermissionAction::Allow).await;

        cache.invalidate("test-key").await;

        let action = cache.get("test-key").await;
        assert_eq!(action, None);
    }

    #[tokio::test]
    async fn test_cache_clear() {
        let cache = PermissionCache::new(Duration::from_secs(60));
        cache.set("key1".to_string(), PermissionAction::Allow).await;
        cache.set("key2".to_string(), PermissionAction::Deny).await;

        assert_eq!(cache.size().await, 2);

        cache.clear().await;

        assert_eq!(cache.size().await, 0);
    }
}
