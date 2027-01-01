use core::fmt;

use super::LogLevel;

#[derive(Clone, Copy)]
pub struct LogRecord<'a> {
    pub tag: &'a str,
    pub time_ms: u64,
    pub level: LogLevel,
    pub message: fmt::Arguments<'a>,
}
