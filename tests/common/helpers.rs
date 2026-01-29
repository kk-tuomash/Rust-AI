// Test helpers for Agent Nexus
// Provides utility functions for testing

/// Helper to create a temporary test directory
pub fn temp_dir() -> tempfile::TempDir {
    tempfile::tempdir().expect("Failed to create temp dir")
}

/// Helper to wait for async operations
pub async fn wait_for(duration_ms: u64) {
    tokio::time::sleep(tokio::time::Duration::from_millis(duration_ms)).await
}

/// Helper to assert that a future completes within a timeout
pub async fn assert_timeout<F>(
    duration: std::time::Duration,
    future: F,
) -> Result<F::Output, tokio::time::error::Elapsed>
where
    F: std::future::Future,
{
    tokio::time::timeout(duration, future).await
}
