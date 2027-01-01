use std::collections::HashMap;
use std::error::Error;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};

use common_domain::logger::{Log, LogFactory, LogLevel, LogWatcher};
use common_domain::time::TimeProvider;

type WatchersSnapshot = Arc<Vec<Arc<dyn LogWatcher>>>;
type LogByTag = Mutex<HashMap<String, Weak<LogImpl>>>;

struct Inner {
    watchers: RwLock<WatchersSnapshot>,
    log_by_tag: LogByTag,
    time_provider: Arc<dyn TimeProvider>,
    closed: AtomicBool,
}

impl Inner {
    fn handle_log_message(
        &self,
        tag: &str,
        level: LogLevel,
        lazy_msg: &dyn Fn() -> String,
        error: Option<&dyn Error>,
    ) {
        if self.closed.load(Ordering::Relaxed) {
            return;
        }
        let watchers: WatchersSnapshot = {
            let guard = self
                .watchers
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            Arc::clone(&guard)
        };
        if watchers.is_empty() {
            return;
        }
        let time_ms = self.time_provider.current_time_ms();
        let message = lazy_msg();
        for watcher in watchers.iter() {
            watcher.log_message(tag, time_ms, level, &message, error);
        }
    }
}

struct LogImpl {
    tag: String,
    inner: Arc<Inner>,
}

impl LogImpl {
    fn dispatch(&self, level: LogLevel, error: Option<&dyn Error>, lazy_msg: &dyn Fn() -> String) {
        self.inner
            .handle_log_message(&self.tag, level, lazy_msg, error);
    }
}

impl Log for LogImpl {
    fn v(&self, lazy_msg: &dyn Fn() -> String) {
        self.dispatch(LogLevel::Verbose, None, lazy_msg);
    }

    fn v_err(&self, error: &dyn Error, lazy_msg: &dyn Fn() -> String) {
        self.dispatch(LogLevel::Verbose, Some(error), lazy_msg);
    }

    fn d(&self, lazy_msg: &dyn Fn() -> String) {
        self.dispatch(LogLevel::Debug, None, lazy_msg);
    }

    fn d_err(&self, error: &dyn Error, lazy_msg: &dyn Fn() -> String) {
        self.dispatch(LogLevel::Debug, Some(error), lazy_msg);
    }

    fn i(&self, lazy_msg: &dyn Fn() -> String) {
        self.dispatch(LogLevel::Info, None, lazy_msg);
    }

    fn i_err(&self, error: &dyn Error, lazy_msg: &dyn Fn() -> String) {
        self.dispatch(LogLevel::Info, Some(error), lazy_msg);
    }

    fn w(&self, lazy_msg: &dyn Fn() -> String) {
        self.dispatch(LogLevel::Warning, None, lazy_msg);
    }

    fn w_err(&self, error: &dyn Error, lazy_msg: &dyn Fn() -> String) {
        self.dispatch(LogLevel::Warning, Some(error), lazy_msg);
    }

    fn e(&self, lazy_msg: &dyn Fn() -> String) {
        self.dispatch(LogLevel::Error, None, lazy_msg);
    }

    fn e_err(&self, error: &dyn Error, lazy_msg: &dyn Fn() -> String) {
        self.dispatch(LogLevel::Error, Some(error), lazy_msg);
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
                closed: AtomicBool::new(false),
            }),
        }
    }
}

impl LogFactory for LogFactoryImpl {
    fn get(&self, tag: &str) -> Arc<dyn Log> {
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

    fn add_watcher(&self, watcher: Arc<dyn LogWatcher>) {
        let mut guard = self
            .inner
            .watchers
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let vec = Arc::make_mut(&mut *guard);
        if !vec.iter().any(|existing| Arc::ptr_eq(existing, &watcher)) {
            vec.push(watcher);
        }
    }

    fn remove_watcher(&self, watcher: &Arc<dyn LogWatcher>) {
        let mut guard = self
            .inner
            .watchers
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let vec = Arc::make_mut(&mut *guard);
        vec.retain(|existing| !Arc::ptr_eq(existing, watcher));
    }

    fn close(&self) {
        if self.inner.closed.swap(true, Ordering::AcqRel) {
            return;
        }
        let watchers: WatchersSnapshot = {
            let guard = self
                .inner
                .watchers
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            Arc::clone(&guard)
        };
        for watcher in watchers.iter() {
            watcher.close();
        }
    }
}
