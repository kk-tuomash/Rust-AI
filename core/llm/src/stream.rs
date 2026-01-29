//! Stream handling for LLM responses

use super::types::StreamEvent;
use futures::Stream;
use pin_project::pin_project;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::sync::mpsc;

/// Result type for streaming
pub type StreamResult = Result<StreamEvent, crate::traits::LLMError>;

/// Helper for buffering stream events
#[pin_project]
pub struct StreamBuffer<S> {
    #[pin]
    stream: S,
    buffer: Vec<StreamEvent>,
}

impl<S> StreamBuffer<S>
where
    S: Stream<Item = StreamResult>,
{
    pub fn new(stream: S) -> Self {
        Self {
            stream,
            buffer: Vec::new(),
        }
    }
}

impl<S> Stream for StreamBuffer<S>
where
    S: Stream<Item = StreamResult>,
{
    type Item = StreamResult;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.project();

        // Return buffered events first
        if !this.buffer.is_empty() {
            return Poll::Ready(Some(Ok(this.buffer.remove(0))));
        }

        // Poll the underlying stream
        match this.stream.poll_next(cx) {
            Poll::Ready(Some(result)) => Poll::Ready(Some(result)),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

/// SSE (Server-Sent Events) parser for streaming responses
pub struct SSEParser;

impl SSEParser {
    /// Parse SSE event from a chunk of data
    pub fn parse_event(_chunk: &str) -> Option<StreamEvent> {
        // SSE parsing logic would go here
        None
    }

    /// Check if a line is an SSE field
    pub fn is_sse_field(line: &str) -> bool {
        line.contains(':')
    }

    /// Extract field name and value from SSE line
    pub fn parse_field(line: &str) -> Option<(String, String)> {
        let parts: Vec<&str> = line.splitn(2, ':').collect();
        if parts.len() == 2 {
            Some((parts[0].trim().to_string(), parts[1].trim().to_string()))
        } else {
            None
        }
    }
}

/// Channel-based stream for internal use
pub fn create_channel_stream(
    buffer_size: usize,
) -> (mpsc::Sender<StreamResult>, Pin<Box<dyn Stream<Item = StreamResult> + Send>>) {
    let (tx, mut rx) = mpsc::channel(buffer_size);
    (tx, Box::pin(async_stream::stream! {
        while let Some(result) = rx.recv().await {
            yield result;
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sse_field_parsing() {
        assert!(SSEParser::is_sse_field("data: value"));
        assert!(!SSEParser::is_sse_field("not a field"));

        let parsed = SSEParser::parse_field("data: test value");
        assert_eq!(parsed, Some(("data".to_string(), "test value".to_string())));
    }

    #[tokio::test]
    async fn test_channel_stream() {
        use super::StreamResult;
        let (tx, mut rx) = mpsc::channel::<StreamResult>(10);
        tx.send(Err(crate::traits::LLMError::Internal("test".to_string()))).await.unwrap();
        assert!(rx.recv().await.is_some());
    }
}
