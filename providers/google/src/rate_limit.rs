//! Rate limiting for Google API

use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::time::sleep;
use tokio::sync::Mutex as TokioMutex;

/// Rate limits for Google Gemini API
///
/// Based on Google AI documentation:
/// - Free tier: 60 requests per minute (RPM)
/// - Paid tier: 300 requests per minute (RPM)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimits {
    /// Requests per minute
    pub requests_per_minute: u32,
}

impl RateLimits {
    /// Google free tier limits
    pub const FREE: Self = Self {
        requests_per_minute: 60,
    };

    /// Google paid tier limits
    pub const PAID: Self = Self {
        requests_per_minute: 300,
    };
}

/// Google's rate limits (using free tier by default)
pub const GOOGLE_RATE_LIMITS: RateLimits = RateLimits::FREE;

/// Internal state for rate limiting
#[derive(Debug)]
struct RateLimiterState {
    request_times: Vec<Instant>,
}

/// Rate limiter for Google API
#[derive(Debug, Clone)]
pub struct RateLimiter {
    limits: RateLimits,
    state: Arc<TokioMutex<RateLimiterState>>,
}

impl RateLimiter {
    /// Create a new rate limiter with default limits
    pub fn new(limits: RateLimits) -> Self {
        Self {
            limits,
            state: Arc::new(TokioMutex::new(RateLimiterState {
                request_times: Vec::new(),
            })),
        }
    }

    /// Acquire permission to make a request
    ///
    /// Blocks until rate limit allows the request
    pub async fn acquire(&self, _token_count: u64) -> Result<(), RateLimitError> {
        loop {
            let now = Instant::now();
            let one_minute_ago = now - Duration::from_secs(60);

            let mut state = self.state.lock().await;

            // Clean up old requests (older than 1 minute)
            state.request_times.retain(|&t| t > one_minute_ago);

            // Check if we're at the rate limit
            if state.request_times.len() >= self.limits.requests_per_minute as usize {
                // Wait for the oldest request to expire
                let oldest_request = *state.request_times.first().ok_or(RateLimitError::Internal)?;
                let wait_duration = (oldest_request + Duration::from_secs(60)) - now;

                // Drop the lock before sleeping
                drop(state);

                // Sleep for the wait duration (or a small minimum)
                let sleep_duration = wait_duration.max(Duration::from_millis(10));
                sleep(sleep_duration).await;

                // Loop again to check if we can proceed
                continue;
            } else {
                // Not at rate limit, we can proceed
                // Record this request while holding the lock
                state.request_times.push(Instant::now());
                break;
            }
        }

        Ok(())
    }
}

/// Rate limit error
#[derive(Debug, Clone, thiserror::Error)]
pub enum RateLimitError {
    #[error("Internal rate limiter error")]
    Internal,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limits_constant() {
        assert_eq!(RateLimits::FREE.requests_per_minute, 60);
        assert_eq!(RateLimits::PAID.requests_per_minute, 300);
    }

    #[tokio::test]
    async fn test_rate_limiter_basic() {
        let limiter = RateLimiter::new(RateLimits::FREE);
        assert!(limiter.acquire(100).await.is_ok());
    }

    #[tokio::test]
    async fn test_rate_limiter_request_limit() {
        let limiter = RateLimiter::new(RateLimits {
            requests_per_minute: 2, // Very low limit for testing
        });

        // First request should be immediate
        let start = Instant::now();
        limiter.acquire(100).await.unwrap();
        let _duration1 = start.elapsed();

        // Second request should be immediate (under limit)
        limiter.acquire(100).await.unwrap();

        // Third request should wait (over limit)
        let start = Instant::now();
        limiter.acquire(100).await.unwrap();
        let duration2 = start.elapsed();

        // The third request should have waited longer than the first
        assert!(duration2 > Duration::from_millis(100));
    }
}
