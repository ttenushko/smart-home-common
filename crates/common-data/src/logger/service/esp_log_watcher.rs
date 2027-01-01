use std::error::Error;
use std::sync::atomic::{AtomicBool, Ordering};

use common_domain::logger::{LogLevel, LogWatcher};

#[derive(Debug, Default)]
pub struct EspLogWatcher {
    closed: AtomicBool,
}

impl EspLogWatcher {
    pub const fn new() -> Self {
        Self {
            closed: AtomicBool::new(false),
        }
    }
}

impl LogWatcher for EspLogWatcher {
    fn log_message(
        &self,
        tag: &str,
        _time_ms: u64,
        level: LogLevel,
        message: &str,
        error: Option<&dyn Error>,
    ) {
        if self.closed.load(Ordering::Relaxed) {
            return;
        }
        let sys_level = match level {
            LogLevel::Verbose => log::Level::Trace,
            LogLevel::Debug => log::Level::Debug,
            LogLevel::Info => log::Level::Info,
            LogLevel::Warning => log::Level::Warn,
            LogLevel::Error => log::Level::Error,
        };
        match error {
            Some(err) => log::log!(target: tag, sys_level, "{message}: {err}"),
            None => log::log!(target: tag, sys_level, "{message}"),
        }
    }

    fn close(&self) {
        self.closed.store(true, Ordering::Relaxed);
    }
}
