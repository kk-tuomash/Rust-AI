//! Event emitter

use super::bus::EventBus;

/// Event emitter for sending events
pub struct EventEmitter<T> {
    /// Event bus
    bus: EventBus<T>,
}

impl<T: Clone + Send + 'static> EventEmitter<T> {
    /// Create a new event emitter
    pub fn new(bus: EventBus<T>) -> Self {
        Self { bus }
    }

    /// Emit an event
    pub fn emit(&self, event: T) -> Result<usize, tokio::sync::broadcast::error::SendError<T>> {
        self.bus.publish(event)
    }

    /// Get the event bus
    pub fn bus(&self) -> &EventBus<T> {
        &self.bus
    }
}

impl<T: Clone + Send + 'static> Clone for EventEmitter<T> {
    fn clone(&self) -> Self {
        Self {
            bus: self.bus.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emitter_creation() {
        let bus: EventBus<String> = EventBus::new(10);
        let emitter = EventEmitter::new(bus);
        assert_eq!(emitter.bus().receiver_count(), 0);
    }

    #[tokio::test]
    async fn test_emitter_emit() {
        let bus: EventBus<String> = EventBus::new(10);
        let mut rx = bus.subscribe();
        let emitter = EventEmitter::new(bus);

        emitter.emit("test-event".to_string()).unwrap();

        let received = rx.recv().await.unwrap();
        assert_eq!(received, "test-event");
    }
}
