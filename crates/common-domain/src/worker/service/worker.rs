use alloc::sync::Arc;
use core::future::Future;

use crate::worker::{CancellationToken, TaskHandle};

pub trait Worker: Send + Sync {
    type Token: CancellationToken + 'static;

    fn run<F, R>(&self, job: F) -> impl Future<Output = R> + Send + 'static
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static;

    fn spawn<F, Fut>(&self, task: F) -> TaskHandle
    where
        F: FnOnce(Arc<Self::Token>) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static;
}
