pub mod service;

#[cfg(target_os = "espidf")]
pub use service::EspLogWatcher;
pub use service::{ConsoleLogWatcher, LogFactoryImpl, LogWatcherGuard};
