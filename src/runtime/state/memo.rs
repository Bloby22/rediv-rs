//! Lazily constructed derived values.

pub struct Memo<T> {
    value: T,
}

impl<T> Memo<T> {
    pub fn new(compute: impl FnOnce() -> T) -> Self {
        Self { value: compute() }
    }

    pub fn get(&self) -> &T {
        &self.value
    }
}
