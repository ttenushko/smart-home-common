use alloc::sync::Arc;

use crate::logger::service::log::Log;
use crate::logger::service::log_watcher::LogWatcher;
use crate::logger::service::log_watcher_handle::LogWatcherHandle;

pub trait LogFactory: Send + Sync {
    type Handle: LogWatcherHandle;

    fn logger(&self, tag: &str) -> Arc<dyn Log>;
    fn add_watcher(&self, watcher: Arc<dyn LogWatcher>) -> Self::Handle;
}
