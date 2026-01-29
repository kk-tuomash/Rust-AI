//! rate_limit.rs - Rate limiting for Anthropic API

use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;

/// Anthropic rate limits (based on Claude model specs)
pub const ANTHROPIC_RATE_LIMITS: RateLimits = RateLimits {
    tokens_per_minute: 1_000_000,
    requests_per_minute: 100,
    tokens_per_request: 100_000,
};

/// Rate limits
#[derive(Debug, Clone)]
pub struct RateLimits {
    pub tokens_per_minute: u64,
    pub requests_per_minute: u64,
    pub tokens_per_request: u64,
}

/// Rate limiter
#[derive(Clone)]
pub struct RateLimiter {
    /// Semaphore for concurrent requests
    semaphore: Arc<Semaphore>,

    /// Tokens per minute tracker
    tokens_per_minute: Arc<TokensPerMinute>,

    /// Requests per minute tracker
    requests_per_minute: Arc<RequestsPerMinute>,
}

impl RateLimiter {
    /// Create a new rate limiter
    pub fn new(limits: RateLimits) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(limits.requests_per_minute as usize)),
            tokens_per_minute: Arc::new(TokensPerMinute::new(limits.tokens_per_minute)),
            requests_per_minute: Arc::new(RequestsPerMinute::new(limits.requests_per_minute)),
        }
    }

    /// Acquire permission to make a request
    pub async fn acquire(&self, token_count: u64) -> Result<(), RateLimitError> {
        // Wait for available request slot
        let permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|_| RateLimitError::AcquisitionFailed)?;

        // Check token limit
        self.tokens_per_minute
            .check_and_consume(token_count)
            .await?;

        // Check request limit
        self.requests_per_minute.check_and_consume(1).await?;

        // Permit will be released when the request completes
        let _permit = permit;
        Ok(())
    }

    /// Release a request permit
    pub fn release(&self) {
        // The semaphore permit is automatically released when dropped
    }
}

/// Error for rate limiting
#[derive(Debug, thiserror::Error)]
pub enum RateLimitError {
    #[error("Failed to acquire rate limit permit")]
    AcquisitionFailed,

    #[error("Token rate limit exceeded. Available: {available}, Requested: {requested}")]
    TokenLimitExceeded { available: u64, requested: u64 },

    #[error("Request rate limit exceeded. Available: {available}, Requested: {requested}")]
    RequestLimitExceeded { available: u64, requested: u64 },
}

/// Tokens per minute tracker
#[derive(Clone)]
struct TokensPerMinute {
    limit: u64,
    tracker: Arc<TokioRwLock<TokenTracker>>,
}

impl TokensPerMinute {
    fn new(limit: u64) -> Self {
        Self {
            limit,
            tracker: Arc::new(TokioRwLock::new(TokenTracker::new(Duration::from_secs(60)))),
        }
    }

    async fn check_and_consume(&self, amount: u64) -> Result<(), RateLimitError> {
        let mut tracker = self.tracker.write().await;

        // Reset if window has expired
        tracker.maybe_reset();

        let available = self.limit - tracker.consumed;

        if amount > available {
            return Err(RateLimitError::TokenLimitExceeded {
                available,
                requested: amount,
            });
        }

        tracker.consumed += amount;
        Ok(())
    }
}

/// Requests per minute tracker
#[derive(Clone)]
struct RequestsPerMinute {
    limit: u64,
    tracker: Arc<TokioRwLock<TokenTracker>>,
}

impl RequestsPerMinute {
    fn new(limit: u64) -> Self {
        Self {
            limit,
            tracker: Arc::new(TokioRwLock::new(TokenTracker::new(Duration::from_secs(60)))),
        }
    }

    async fn check_and_consume(&self, amount: u64) -> Result<(), RateLimitError> {
        let mut tracker = self.tracker.write().await;

        // Reset if window has expired
        tracker.maybe_reset();

        let available = self.limit - tracker.consumed;

        if amount > available {
            return Err(RateLimitError::RequestLimitExceeded {
                available,
                requested: amount,
            });
        }

        tracker.consumed += amount;
        Ok(())
    }
}

/// Token tracker
struct TokenTracker {
    window_duration: Duration,
    start_time: Instant,
    consumed: u64,
}

impl TokenTracker {
    fn new(window_duration: Duration) -> Self {
        Self {
            window_duration,
            start_time: Instant::now(),
            consumed: 0,
        }
    }

    fn maybe_reset(&mut self) {
        if self.start_time.elapsed() >= self.window_duration {
            self.start_time = Instant::now();
            self.consumed = 0;
        }
    }
}

// Use tokio RwLock
use tokio::sync::RwLock as TokioRwLock;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limits_constant() {
        assert_eq!(ANTHROPIC_RATE_LIMITS.tokens_per_minute, 1_000_000);
        assert_eq!(ANTHROPIC_RATE_LIMITS.requests_per_minute, 100);
        assert_eq!(ANTHROPIC_RATE_LIMITS.tokens_per_request, 100_000);
    }

    #[tokio::test]
    async fn test_rate_limiter_basic() {
        let limiter = RateLimiter::new(RateLimits {
            tokens_per_minute: 100,
            requests_per_minute: 5,
            tokens_per_request: 50,
        });

        // First request should succeed (50 tokens)
        assert!(limiter.acquire(25).await.is_ok());

        // Second request should succeed (25 tokens)
        assert!(limiter.acquire(25).await.is_ok());

        // Third request should succeed (remaining 50 tokens)
        assert!(limiter.acquire(50).await.is_ok());
    }

    #[tokio::test]
    async fn test_rate_limiter_token_limit() {
        let limiter = RateLimiter::new(RateLimits {
            tokens_per_minute: 100,
            requests_per_minute: 5,
            tokens_per_request: 50,
        });

        // Consume all tokens
        assert!(limiter.acquire(100).await.is_ok());

        // Next request should fail due to token limit
        let result = limiter.acquire(50).await;
        assert!(result.is_err());
        assert!(matches!(result, Err(RateLimitError::TokenLimitExceeded { .. })));
    }

    #[tokio::test]
    async fn test_rate_limiter_request_limit() {
        let limiter = RateLimiter::new(RateLimits {
            tokens_per_minute: 100,
            requests_per_minute: 2,
            tokens_per_request: 50,
        });

        // Consume all request slots
        assert!(limiter.acquire(10).await.is_ok());
        assert!(limiter.acquire(10).await.is_ok());

        // Next request should fail due to request limit
        let result = limiter.acquire(10).await;
        assert!(result.is_err());
        assert!(matches!(result, Err(RateLimitError::RequestLimitExceeded { .. })));
    }

    #[tokio::test]
    async fn test_token_tracker_reset() {
        use tokio::time::{sleep, Duration as TokioDuration};

        let mut tracker = TokenTracker::new(Duration::from_secs(1));
        tracker.consumed = 100;

        // Window hasn't expired yet
        tracker.maybe_reset();
        assert_eq!(tracker.consumed, 100);

        // Wait for window to expire
        sleep(TokioDuration::from_secs(1)).await;
        tracker.maybe_reset();
        assert_eq!(tracker.consumed, 0);
    }
}
