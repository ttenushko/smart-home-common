use std::error::Error;
use std::sync::{Arc, Mutex};

use common_domain::logger::{LogLevel, LogWatcher};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    pub tag: String,
    pub time_ms: u64,
    pub level: LogLevel,
    pub message: String,
    pub error: Option<String>,
}

#[derive(Clone, Default)]
pub struct RecordingWatcher {
    records: Arc<Mutex<Vec<LogRecord>>>,
}

impl RecordingWatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn records(&self) -> Vec<LogRecord> {
        self.records.lock().unwrap().clone()
    }
}

impl LogWatcher for RecordingWatcher {
    fn log_message(
        &self,
        tag: &str,
        time_ms: u64,
        level: LogLevel,
        message: &str,
        error: Option<&dyn Error>,
    ) {
        self.records.lock().unwrap().push(LogRecord {
            tag: tag.to_owned(),
            time_ms,
            level,
            message: message.to_owned(),
            error: error.map(|e| e.to_string()),
        });
    }
}
