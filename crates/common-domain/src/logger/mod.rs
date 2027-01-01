pub mod model;
pub mod service;

pub use model::{LogLevel, LogRecord, WatcherHandle};
pub use service::{Log, LogFactory, LogWatcher};
