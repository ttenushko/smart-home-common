use std::error::Error;
use std::sync::atomic::{AtomicBool, Ordering};

use common_domain::logger::{LogLevel, LogWatcher};

#[derive(Debug, Default)]
pub struct ConsoleLogWatcher {
    closed: AtomicBool,
}

impl ConsoleLogWatcher {
    pub const fn new() -> Self {
        Self {
            closed: AtomicBool::new(false),
        }
    }
}

impl LogWatcher for ConsoleLogWatcher {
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
        let level = match level {
            LogLevel::Verbose => "V",
            LogLevel::Debug => "D",
            LogLevel::Info => "I",
            LogLevel::Warning => "W",
            LogLevel::Error => "E",
        };
        match error {
            Some(err) => println!("{level}/{tag}: {message}: {err}"),
            None => println!("{level}/{tag}: {message}"),
        }
    }

    fn close(&self) {
        self.closed.store(true, Ordering::Relaxed);
    }
}
