use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, RwLock, Weak};

use common_domain::logger::{Log, LogFactory, LogLevel, LogRecord, LogWatcher};
use common_domain::time::TimeProvider;

use super::log_watcher_guard::LogWatcherGuard;

type LogWatchersSnapshot = Arc<Vec<Arc<dyn LogWatcher>>>;
type LogByTag = Mutex<HashMap<String, Weak<LogImpl>>>;

pub(super) struct Inner {
    watchers: RwLock<LogWatchersSnapshot>,
    log_by_tag: LogByTag,
    time_provider: Arc<dyn TimeProvider>,
}

impl Inner {
    fn log(&self, tag: &str, level: LogLevel, message: fmt::Arguments<'_>) {
        let watchers: LogWatchersSnapshot = {
            let guard = self
                .watchers
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            Arc::clone(&guard)
        };
        if watchers.is_empty() {
            return;
        }
        let record = LogRecord {
            tag,
            time_ms: self.time_provider.current_time_ms(),
            level,
            message,
        };
        for watcher in watchers.iter() {
            watcher.log(&record);
        }
    }

    fn add_watcher(&self, watcher: Arc<dyn LogWatcher>) {
        let mut guard = self
            .watchers
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let vec = Arc::make_mut(&mut *guard);
        if !vec.iter().any(|existing| Arc::ptr_eq(existing, &watcher)) {
            vec.push(watcher);
        }
    }

    pub(super) fn remove_watcher(&self, watcher: &Arc<dyn LogWatcher>) {
        let mut guard = self
            .watchers
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let vec = Arc::make_mut(&mut *guard);
        vec.retain(|existing| !Arc::ptr_eq(existing, watcher));
    }
}

struct LogImpl {
    tag: String,
    inner: Arc<Inner>,
}

impl LogImpl {
    fn dispatch(&self, level: LogLevel, message: fmt::Arguments<'_>) {
        self.inner.log(&self.tag, level, message);
    }
}

impl Log for LogImpl {
    fn trace(&self, message: fmt::Arguments<'_>) {
        self.dispatch(LogLevel::Trace, message);
    }

    fn debug(&self, message: fmt::Arguments<'_>) {
        self.dispatch(LogLevel::Debug, message);
    }

    fn info(&self, message: fmt::Arguments<'_>) {
        self.dispatch(LogLevel::Info, message);
    }

    fn warn(&self, message: fmt::Arguments<'_>) {
        self.dispatch(LogLevel::Warn, message);
    }

    fn error(&self, message: fmt::Arguments<'_>) {
        self.dispatch(LogLevel::Error, message);
    }
}

#[derive(Clone)]
pub struct LogFactoryImpl {
    inner: Arc<Inner>,
}

impl LogFactoryImpl {
    pub fn new(time_provider: Arc<dyn TimeProvider>) -> Self {
        Self {
            inner: Arc::new(Inner {
                watchers: RwLock::new(Arc::new(Vec::new())),
                log_by_tag: Mutex::new(HashMap::new()),
                time_provider,
            }),
        }
    }
}

impl LogFactory for LogFactoryImpl {
    type Handle = LogWatcherGuard;

    fn logger(&self, tag: &str) -> Arc<dyn Log> {
        let mut cache = self
            .inner
            .log_by_tag
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(weak) = cache.get(tag) {
            if let Some(log) = weak.upgrade() {
                return log;
            }
        }
        let log = Arc::new(LogImpl {
            tag: tag.to_owned(),
            inner: Arc::clone(&self.inner),
        });
        cache.insert(tag.to_owned(), Arc::downgrade(&log));
        log
    }

    fn add_watcher(&self, watcher: Arc<dyn LogWatcher>) -> LogWatcherGuard {
        self.inner.add_watcher(Arc::clone(&watcher));
        LogWatcherGuard::new(Arc::clone(&self.inner), watcher)
    }
}
