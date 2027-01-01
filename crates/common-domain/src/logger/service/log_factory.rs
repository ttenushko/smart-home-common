use alloc::sync::Arc;

use crate::logger::model::WatcherHandle;
use crate::logger::service::log::Log;
use crate::logger::service::log_watcher::LogWatcher;

pub trait LogFactory: Send + Sync {
    fn logger(&self, tag: &str) -> Arc<dyn Log>;
    fn add_watcher(&self, watcher: Arc<dyn LogWatcher>) -> WatcherHandle;
}
