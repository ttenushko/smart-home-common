use crate::logger::model::LogRecord;

pub trait LogWatcher: Send + Sync {
    fn log(&self, record: &LogRecord<'_>);
}
