#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchMode {
    /// The task is submitted to the worker as soon as `run` is called.
    Immediate,
    /// The task is submitted to the worker on the first poll of its handle.
    Lazy,
}
