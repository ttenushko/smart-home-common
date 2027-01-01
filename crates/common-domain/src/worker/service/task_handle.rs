pub trait TaskHandle: Send {
    /// Cancels the task immediately.
    fn cancel(self);

    /// Keeps the task running after the handle is dropped.
    fn detach(self);
}
