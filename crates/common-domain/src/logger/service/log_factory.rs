use alloc::sync::Arc;

use crate::logger::service::log::Log;
use crate::logger::service::log_watcher::LogWatcher;

pub trait LogFactory: Send + Sync {
    fn get(&self, tag: &str) -> Arc<dyn Log>;
    fn add_watcher(&self, watcher: Arc<dyn LogWatcher>);
    fn remove_watcher(&self, watcher: &Arc<dyn LogWatcher>);
    fn close(&self);
}
