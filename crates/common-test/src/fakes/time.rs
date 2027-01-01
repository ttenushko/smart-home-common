use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use common_domain::time::TimeProvider;

#[derive(Clone)]
pub struct FakeTimeProvider {
    now_ms: Arc<AtomicU64>,
}

impl FakeTimeProvider {
    pub fn new(now_ms: u64) -> Self {
        Self {
            now_ms: Arc::new(AtomicU64::new(now_ms)),
        }
    }

    pub fn set(&self, now_ms: u64) {
        self.now_ms.store(now_ms, Ordering::SeqCst);
    }
}

impl TimeProvider for FakeTimeProvider {
    fn current_time_ms(&self) -> u64 {
        self.now_ms.load(Ordering::SeqCst)
    }
}
