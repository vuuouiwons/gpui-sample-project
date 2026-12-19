/// Data access contract for storing and retrieving the counter value.
///
/// Go equivalent:
/// ```go
/// type CounterRepository interface {
///     Get() int32
///     Set(value int32)
/// }
/// ```
pub trait CounterRepository {
    fn get(&self) -> i32;
    fn set(&mut self, value: i32);
}

/// Simple in-memory implementation of [`CounterRepository`].
pub struct InMemoryCounterRepository {
    count: i32,
}

impl InMemoryCounterRepository {
    pub fn new(initial: i32) -> Self {
        Self { count: initial }
    }
}

impl CounterRepository for InMemoryCounterRepository {
    fn get(&self) -> i32 {
        self.count
    }

    fn set(&mut self, value: i32) {
        self.count = value;
    }
}
