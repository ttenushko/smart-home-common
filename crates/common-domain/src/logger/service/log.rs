use core::fmt;

pub trait Log: Send + Sync {
    fn trace(&self, message: fmt::Arguments<'_>);
    fn debug(&self, message: fmt::Arguments<'_>);
    fn info(&self, message: fmt::Arguments<'_>);
    fn warn(&self, message: fmt::Arguments<'_>);
    fn error(&self, message: fmt::Arguments<'_>);
}
