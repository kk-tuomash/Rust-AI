//! retry.rs - Retry logic with exponential backoff

use std::time::Duration;
use tokio::time::sleep;

/// Retry policy
#[derive(Debug, Clone)]
pub struct RetryPolicy {
    /// Maximum number of retry attempts
    pub max_attempts: u32,

    /// Initial backoff duration
    pub initial_backoff: Duration,

    /// Maximum backoff duration
    pub max_backoff: Duration,

    /// Multiplier for exponential backoff
    pub backoff_multiplier: f64,

    /// Retryable HTTP status codes
    pub retryable_status: Vec<u16>,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_backoff: Duration::from_millis(500),
            max_backoff: Duration::from_secs(10),
            backoff_multiplier: 2.0,
            retryable_status: vec![408, 429, 500, 502, 503, 504],
        }
    }
}

impl RetryPolicy {
    /// Create a new retry policy
    pub fn new() -> Self {
        Self::default()
    }

    /// Set maximum attempts
    pub fn with_max_attempts(mut self, max_attempts: u32) -> Self {
        self.max_attempts = max_attempts;
        self
    }

    /// Set initial backoff
    pub fn with_initial_backoff(mut self, initial_backoff: Duration) -> Self {
        self.initial_backoff = initial_backoff;
        self
    }

    /// Set maximum backoff
    pub fn with_max_backoff(mut self, max_backoff: Duration) -> Self {
        self.max_backoff = max_backoff;
        self
    }

    /// Check if status code is retryable
    pub fn is_retryable(&self, status: u16) -> bool {
        self.retryable_status.contains(&status)
    }

    /// Calculate backoff for a given attempt
    pub fn backoff_duration(&self, attempt: u32) -> Duration {
        let multiplier = self.backoff_multiplier.powi(attempt.saturating_sub(1) as i32);
        let duration = self.initial_backoff.mul_f64(multiplier);

        if duration > self.max_backoff {
            self.max_backoff
        } else {
            duration
        }
    }

    /// Check if should retry
    pub fn should_retry(&self, attempt: u32, status: Option<u16>) -> bool {
        if attempt >= self.max_attempts {
            return false;
        }

        match status {
            Some(s) if self.is_retryable(s) => true,
            _ => false,
        }
    }
}

/// Retry configuration builder
#[derive(Debug, Clone, Default)]
pub struct RetryConfig {
    max_attempts: Option<u32>,
    initial_backoff: Option<Duration>,
    max_backoff: Option<Duration>,
    backoff_multiplier: Option<f64>,
}

impl RetryConfig {
    /// Create a new retry config
    pub fn new() -> Self {
        Self::default()
    }

    /// Set maximum attempts
    pub fn max_attempts(mut self, max_attempts: u32) -> Self {
        self.max_attempts = Some(max_attempts);
        self
    }

    /// Set initial backoff
    pub fn initial_backoff(mut self, initial_backoff: Duration) -> Self {
        self.initial_backoff = Some(initial_backoff);
        self
    }

    /// Set maximum backoff
    pub fn max_backoff(mut self, max_backoff: Duration) -> Self {
        self.max_backoff = Some(max_backoff);
        self
    }

    /// Set backoff multiplier
    pub fn backoff_multiplier(mut self, backoff_multiplier: f64) -> Self {
        self.backoff_multiplier = Some(backoff_multiplier);
        self
    }

    /// Build the retry policy
    pub fn build(self) -> RetryPolicy {
        RetryPolicy {
            max_attempts: self.max_attempts.unwrap_or(3),
            initial_backoff: self.initial_backoff.unwrap_or(Duration::from_millis(500)),
            max_backoff: self.max_backoff.unwrap_or(Duration::from_secs(10)),
            backoff_multiplier: self.backoff_multiplier.unwrap_or(2.0),
            retryable_status: vec![408, 429, 500, 502, 503, 504],
        }
    }
}

/// Execute a function with retry logic
pub async fn retry_with_backoff<F, Fut, T, E>(
    mut f: F,
    policy: &RetryPolicy,
) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, E>>,
    E: std::error::Error + Send + Sync + 'static,
{
    let mut attempt = 0;

    loop {
        attempt += 1;

        match f().await {
            Ok(result) => return Ok(result),
            Err(e) if should_retry_error(&e) && attempt < policy.max_attempts => {
                let backoff = policy.backoff_duration(attempt);
                tracing::warn!(
                    "Attempt {} failed, retrying after {:?}: {}",
                    attempt,
                    backoff,
                    e
                );
                sleep(backoff).await;
            }
            Err(e) => return Err(e),
        }
    }
}

/// Check if error should be retried
fn should_retry_error<E>(error: &E) -> bool
where
    E: std::error::Error,
{
    // Check for specific error types that should be retried
    let error_string = error.to_string().to_lowercase();

    error_string.contains("timeout")
        || error_string.contains("connection")
        || error_string.contains("econnreset")
        || error_string.contains("timed out")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retry_policy_default() {
        let policy = RetryPolicy::default();
        assert_eq!(policy.max_attempts, 3);
        assert_eq!(policy.initial_backoff, Duration::from_millis(500));
        assert_eq!(policy.max_backoff, Duration::from_secs(10));
    }

    #[test]
    fn test_retry_policy_builder() {
        let policy = RetryConfig::new()
            .max_attempts(5)
            .initial_backoff(Duration::from_millis(100))
            .max_backoff(Duration::from_secs(5))
            .backoff_multiplier(3.0)
            .build();

        assert_eq!(policy.max_attempts, 5);
        assert_eq!(policy.initial_backoff, Duration::from_millis(100));
        assert_eq!(policy.max_backoff, Duration::from_secs(5));
        assert_eq!(policy.backoff_multiplier, 3.0);
    }

    #[test]
    fn test_backoff_calculation() {
        let policy = RetryPolicy::default();
        assert_eq!(policy.backoff_duration(1), Duration::from_millis(500));
        assert_eq!(policy.backoff_duration(2), Duration::from_secs(1));
        assert_eq!(policy.backoff_duration(3), Duration::from_secs(2));
    }

    #[test]
    fn test_is_retryable() {
        let policy = RetryPolicy::default();
        assert!(policy.is_retryable(429));
        assert!(policy.is_retryable(500));
        assert!(policy.is_retryable(503));
        assert!(!policy.is_retryable(400));
        assert!(!policy.is_retryable(404));
    }

    #[test]
    fn test_should_retry() {
        let policy = RetryPolicy::default();
        assert!(policy.should_retry(1, Some(429)));
        assert!(policy.should_retry(2, Some(429)));
        assert!(!policy.should_retry(3, Some(429)));
        assert!(!policy.should_retry(1, Some(404)));
    }

    #[tokio::test]
    async fn test_retry_with_backoff_success() {
        let policy = RetryPolicy::default();
        let mut attempts = 0;

        let result: Result<String, &'static str> = retry_with_backoff(
            || {
                attempts += 1;
                if attempts < 2 {
                    Err("retryable error")
                } else {
                    Ok("success".to_string())
                }
            },
            &policy,
        )
        .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "success");
        assert_eq!(attempts, 2);
    }

    #[tokio::test]
    async fn test_retry_with_backoff_exhausted() {
        let policy = RetryPolicy::new().with_max_attempts(2);
        let mut attempts = 0;

        let result: Result<String, &'static str> = retry_with_backoff(
            || {
                attempts += 1;
                Err("retryable error")
            },
            &policy,
        )
        .await;

        assert!(result.is_err());
        assert_eq!(attempts, 2);
    }
}
