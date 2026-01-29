//! Event subscriber

use super::bus::EventBus;
use tokio::sync::broadcast;

/// Event subscriber for receiving events
pub struct EventSubscriber<T> {
    /// Broadcast receiver
    rx: broadcast::Receiver<T>,
}

impl<T: Clone + Send + 'static> EventSubscriber<T> {
    /// Create a new event subscriber from a bus
    pub fn new(bus: &EventBus<T>) -> Self {
        Self {
            rx: bus.subscribe(),
        }
    }

    /// Receive the next event
    pub async fn recv(&mut self) -> Result<T, broadcast::error::RecvError> {
        self.rx.recv().await
    }

    /// Try to receive an event without blocking
    pub fn try_recv(&mut self) -> Result<T, broadcast::error::TryRecvError> {
        self.rx.try_recv()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_subscriber_recv() {
        let bus: EventBus<String> = EventBus::new(10);
        let mut subscriber = EventSubscriber::new(&bus);

        bus.publish("test-event".to_string()).unwrap();

        let received = subscriber.recv().await.unwrap();
        assert_eq!(received, "test-event");
    }

    #[tokio::test]
    async fn test_subscriber_try_recv() {
        let bus: EventBus<String> = EventBus::new(10);
        let mut subscriber = EventSubscriber::new(&bus);

        // No event yet
        assert!(matches!(subscriber.try_recv(), Err(broadcast::error::TryRecvError::Empty)));

        bus.publish("test-event".to_string()).unwrap();

        let received = subscriber.try_recv().unwrap();
        assert_eq!(received, "test-event");
    }
}
