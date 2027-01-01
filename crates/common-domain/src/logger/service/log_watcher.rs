use core::error::Error;

use crate::logger::model::LogLevel;

pub trait LogWatcher: Send + Sync {
    fn log_message(
        &self,
        tag: &str,
        time_ms: u64,
        level: LogLevel,
        message: &str,
        error: Option<&dyn Error>,
    );

    fn close(&self) {}
}
