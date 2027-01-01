use alloc::sync::Arc;
use core::future::Future;

use crate::worker::{CancellationToken, TaskHandle};

pub trait Worker: Send + Sync {
    type Token: CancellationToken + 'static;
    type Handle: TaskHandle;

    fn run<F, R>(&self, job: F) -> impl Future<Output = R> + Send + 'static
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static;

    fn spawn<F, Fut>(&self, task: F) -> Self::Handle
    where
        F: FnOnce(Arc<Self::Token>) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static;
}
