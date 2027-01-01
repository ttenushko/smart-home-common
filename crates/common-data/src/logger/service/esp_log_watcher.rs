use common_domain::logger::{LogLevel, LogRecord, LogWatcher};

#[derive(Debug, Default, Clone, Copy)]
pub struct EspLogWatcher;

impl EspLogWatcher {
    pub const fn new() -> Self {
        Self
    }
}

impl LogWatcher for EspLogWatcher {
    fn log(&self, record: &LogRecord<'_>) {
        let level = match record.level {
            LogLevel::Trace => log::Level::Trace,
            LogLevel::Debug => log::Level::Debug,
            LogLevel::Info => log::Level::Info,
            LogLevel::Warn => log::Level::Warn,
            LogLevel::Error => log::Level::Error,
        };
        log::log!(target: record.tag, level, "{}", record.message);
    }
}
