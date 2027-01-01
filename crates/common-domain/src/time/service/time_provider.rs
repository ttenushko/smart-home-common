pub trait TimeProvider: Send + Sync {
    fn current_time_ms(&self) -> u64;
}
