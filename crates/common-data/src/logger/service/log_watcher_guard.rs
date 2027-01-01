use std::sync::Arc;

use common_domain::logger::{LogWatcher, LogWatcherHandle};

use super::log_factory_impl::Inner;

/// Handle returned by [`LogFactoryImpl::add_watcher`](super::LogFactoryImpl).
///
/// Removes the watcher on drop unless detached or removed explicitly.
pub struct LogWatcherGuard {
    inner: Arc<Inner>,
    watcher: Arc<dyn LogWatcher>,
    armed: bool,
}

impl LogWatcherGuard {
    pub(super) fn new(inner: Arc<Inner>, watcher: Arc<dyn LogWatcher>) -> Self {
        Self {
            inner,
            watcher,
            armed: true,
        }
    }
}

impl LogWatcherHandle for LogWatcherGuard {
    fn remove(mut self) {
        self.armed = false;
        self.inner.remove_watcher(&self.watcher);
    }

    fn detach(mut self) {
        self.armed = false;
    }
}

impl Drop for LogWatcherGuard {
    fn drop(&mut self) {
        if self.armed {
            self.inner.remove_watcher(&self.watcher);
        }
    }
}
