use common_domain::logger::{LogLevel, LogRecord, LogWatcher};

#[derive(Debug, Default, Clone, Copy)]
pub struct ConsoleLogWatcher;

impl ConsoleLogWatcher {
    pub const fn new() -> Self {
        Self
    }
}

impl LogWatcher for ConsoleLogWatcher {
    fn log(&self, record: &LogRecord<'_>) {
        let level = match record.level {
            LogLevel::Trace => "T",
            LogLevel::Debug => "D",
            LogLevel::Info => "I",
            LogLevel::Warn => "W",
            LogLevel::Error => "E",
        };
        let tag = record.tag;
        let message = record.message;
        println!("{level}/{tag}: {message}");
    }
}
