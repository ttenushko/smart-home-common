#[macro_export]
macro_rules! log_trace {
    ($log:expr, $($arg:tt)*) => { $log.trace(::core::format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! log_debug {
    ($log:expr, $($arg:tt)*) => { $log.debug(::core::format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! log_info {
    ($log:expr, $($arg:tt)*) => { $log.info(::core::format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! log_warn {
    ($log:expr, $($arg:tt)*) => { $log.warn(::core::format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! log_error {
    ($log:expr, $($arg:tt)*) => { $log.error(::core::format_args!($($arg)*)) };
}
