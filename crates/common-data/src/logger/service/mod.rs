mod console_log_watcher;
#[cfg(target_os = "espidf")]
mod esp_log_watcher;
mod log_factory_impl;

pub use console_log_watcher::ConsoleLogWatcher;
#[cfg(target_os = "espidf")]
pub use esp_log_watcher::EspLogWatcher;
pub use log_factory_impl::LogFactoryImpl;
