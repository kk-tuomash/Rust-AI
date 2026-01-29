//! Event bus implementation

use tokio::sync::broadcast;

/// Event bus for broadcasting events
pub struct EventBus<T> {
    /// Broadcast channel
    tx: broadcast::Sender<T>,
}

impl<T: Clone + Send + 'static> EventBus<T> {
    /// Create a new event bus
    pub fn new(capacity: usize) -> Self {
        let (tx, _rx) = broadcast::channel(capacity);
        Self { tx }
    }

    /// Publish an event to the bus
    pub fn publish(&self, event: T) -> Result<usize, broadcast::error::SendError<T>> {
        self.tx.send(event)
    }

    /// Subscribe to events from the bus
    pub fn subscribe(&self) -> broadcast::Receiver<T> {
        self.tx.subscribe()
    }

    /// Get the number of active receivers
    pub fn receiver_count(&self) -> usize {
        self.tx.receiver_count()
    }
}

impl<T: Clone + Send + 'static> Clone for EventBus<T> {
    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_bus_creation() {
        let bus: EventBus<String> = EventBus::new(10);
        assert_eq!(bus.receiver_count(), 0);
    }

    #[tokio::test]
    async fn test_event_bus_publish_subscribe() {
        let bus: EventBus<String> = EventBus::new(10);
        let mut rx = bus.subscribe();

        bus.publish("test-event".to_string()).unwrap();

        let received = rx.recv().await.unwrap();
        assert_eq!(received, "test-event");
    }
}
