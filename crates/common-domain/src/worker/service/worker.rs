use alloc::sync::Arc;
use core::future::Future;

use crate::worker::{CancelSignal, TaskHandle};

pub trait Worker: Send + Sync {
    fn run<F, R>(&self, job: F) -> impl Future<Output = R> + Send + 'static
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static;

    fn spawn<F, Fut>(&self, task: F) -> TaskHandle
    where
        F: FnOnce(Arc<dyn CancelSignal>) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static;
}
