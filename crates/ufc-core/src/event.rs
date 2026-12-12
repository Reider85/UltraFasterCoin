//! Типизированная шина событий (скелет).
//!
//! Простая модель без async-runtime: подписчики — синхронные колбэки.
//! Наполняется событиями `FinalityEvent`, `RoundStarted` и др. на Stage 2+.
//! См. ARCHITECT.md §13 (EventBus для асинхронных событий).

/// Событие ядра. Пока единственный вариант — честный placeholder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Заглушка: конкретные события появятся на Stage 2+ (инвариант #29).
    Placeholder,
}

/// Подписчик событий.
pub type Subscriber = dyn Fn(&Event) + Send + Sync + 'static;

/// Шина событий с синхронной доставкой подписчикам.
#[derive(Default)]
pub struct EventBus {
    subscribers: Vec<Box<Subscriber>>,
}

impl EventBus {
    /// Создаёт пустую шину.
    pub fn new() -> Self {
        Self::default()
    }

    /// Регистрирует колбэк; возвращает его индекс.
    pub fn subscribe<F>(&mut self, subscriber: F) -> usize
    where
        F: Fn(&Event) + Send + Sync + 'static,
    {
        let index = self.subscribers.len();
        self.subscribers.push(Box::new(subscriber));
        index
    }

    /// Доставляет событие всем подписчикам в порядке регистрации.
    pub fn publish(&self, event: &Event) {
        for subscriber in &self.subscribers {
            subscriber(event);
        }
    }

    /// Число зарегистрированных подписчиков.
    pub fn subscriber_count(&self) -> usize {
        self.subscribers.len()
    }
}

#[cfg(test)]
mod tests {
    use super::{Event, EventBus};
    use std::sync::{Arc, Mutex};

    #[test]
    fn publish_delivers_to_all_subscribers() {
        let mut bus = EventBus::new();
        let first = Arc::new(Mutex::new(Vec::new()));
        let second = Arc::new(Mutex::new(Vec::new()));

        let first_copy = Arc::clone(&first);
        let second_copy = Arc::clone(&second);
        assert_eq!(
            bus.subscribe(move |e| first_copy.lock().unwrap().push(e.clone())),
            0
        );
        assert_eq!(
            bus.subscribe(move |e| second_copy.lock().unwrap().push(e.clone())),
            1
        );

        bus.publish(&Event::Placeholder);

        assert_eq!(first.lock().unwrap().as_slice(), &[Event::Placeholder]);
        assert_eq!(second.lock().unwrap().as_slice(), &[Event::Placeholder]);
        assert_eq!(bus.subscriber_count(), 2);
    }
}
