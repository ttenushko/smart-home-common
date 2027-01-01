use std::sync::{Arc, Mutex};

use common_domain::logger::{LogLevel, LogRecord as DomainLogRecord, LogWatcher};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    pub tag: String,
    pub time_ms: u64,
    pub level: LogLevel,
    pub message: String,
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
    fn log(&self, record: &DomainLogRecord<'_>) {
        self.records.lock().unwrap().push(LogRecord {
            tag: record.tag.to_owned(),
            time_ms: record.time_ms,
            level: record.level,
            message: record.message.to_string(),
        });
    }
}
