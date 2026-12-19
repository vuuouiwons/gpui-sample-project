use super::repository::{CounterRepository, InMemoryCounterRepository};

/// Business logic layer for the counter domain.
///
/// Cross-domain rule: other domains must interact with the counter domain
/// exclusively through `CounterService`, never directly through `repository`.
/// Rust enforces this at compile time because `mod repository` is private to
/// the `counter` module.
pub struct CounterService {
    repo: Box<dyn CounterRepository>,
}

impl CounterService {
    /// Creates a `CounterService` backed by the default in-memory repository.
    pub fn new() -> Self {
        Self::with_repository(Box::new(InMemoryCounterRepository::new(0)))
    }

    /// Creates a `CounterService` with a custom repository implementation
    /// (useful for unit tests or swapping storage backends inside this domain).
    pub(super) fn with_repository(repo: Box<dyn CounterRepository>) -> Self {
        Self { repo }
    }

    pub fn current_count(&self) -> i32 {
        self.repo.get()
    }

    pub fn increment(&mut self) -> i32 {
        let next = self.repo.get() + 1;
        self.repo.set(next);
        next
    }

    pub fn decrement(&mut self) -> i32 {
        let next = self.repo.get() - 1;
        self.repo.set(next);
        next
    }

    pub fn reset(&mut self) -> i32 {
        self.repo.set(0);
        0
    }
}

impl Default for CounterService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increment_decrement_and_reset_work() {
        let mut service = CounterService::with_repository(Box::new(InMemoryCounterRepository::new(0)));

        assert_eq!(service.current_count(), 0);
        assert_eq!(service.increment(), 1);
        assert_eq!(service.increment(), 2);
        assert_eq!(service.decrement(), 1);
        assert_eq!(service.reset(), 0);
        assert_eq!(service.current_count(), 0);
    }
}
