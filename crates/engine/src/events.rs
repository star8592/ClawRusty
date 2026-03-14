use std::collections::VecDeque;

/// Core game events.
#[derive(Debug, Clone)]
pub enum GameEvent {
    /// Player movement input
    PlayerMove { dx: f32, dy: f32 },
    /// Player jump input
    PlayerJump,
    /// Player attack input
    PlayerAttack,
    /// Level loaded
    LevelLoaded { level_name: String },
    /// Entity damaged
    EntityDamaged { entity_id: u32, damage: i32 },
    /// Entity died
    EntityDied { entity_id: u32 },
    /// Game paused
    Paused,
    /// Game resumed
    Resumed,
    /// Window resized
    WindowResized { width: u32, height: u32 },
    /// Application quit requested
    Quit,
}

/// A simple FIFO event queue.
pub struct EventQueue {
    events: VecDeque<GameEvent>,
}

impl EventQueue {
    pub fn new() -> Self {
        EventQueue {
            events: VecDeque::new(),
        }
    }

    /// Push an event onto the queue.
    pub fn push(&mut self, event: GameEvent) {
        self.events.push_back(event);
    }

    /// Pop the next event from the queue.
    pub fn pop(&mut self) -> Option<GameEvent> {
        self.events.pop_front()
    }

    /// Returns true if there are no pending events.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Returns the number of pending events.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Drain all events, processing them with the provided closure.
    pub fn drain<F: FnMut(GameEvent)>(&mut self, mut handler: F) {
        while let Some(event) = self.events.pop_front() {
            handler(event);
        }
    }
}

impl Default for EventQueue {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_queue_fifo() {
        let mut q = EventQueue::new();
        q.push(GameEvent::PlayerJump);
        q.push(GameEvent::PlayerAttack);
        q.push(GameEvent::Quit);
        assert_eq!(q.len(), 3);
        assert!(matches!(q.pop(), Some(GameEvent::PlayerJump)));
        assert!(matches!(q.pop(), Some(GameEvent::PlayerAttack)));
        assert!(matches!(q.pop(), Some(GameEvent::Quit)));
        assert!(q.is_empty());
    }

    #[test]
    fn test_event_queue_drain() {
        let mut q = EventQueue::new();
        q.push(GameEvent::Paused);
        q.push(GameEvent::Resumed);
        let mut count = 0;
        q.drain(|_| count += 1);
        assert_eq!(count, 2);
        assert!(q.is_empty());
    }
}
