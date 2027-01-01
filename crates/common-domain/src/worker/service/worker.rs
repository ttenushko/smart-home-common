use alloc::sync::Arc;
use core::future::Future;

use crate::worker::{Cancellation, LaunchMode, TaskHandle};

pub trait Worker: Send + Sync {
    type Watcher: Cancellation + 'static;
    type Handle<R: Send + 'static>: TaskHandle<R>;

    fn run<F, Fut, R>(&self, task: F, launch_mode: LaunchMode) -> Self::Handle<R>
    where
        F: FnOnce(Arc<Self::Watcher>) -> Fut + Send + 'static,
        Fut: Future<Output = R> + Send + 'static,
        R: Send + 'static;
}
