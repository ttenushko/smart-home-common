use core::future::Future;

pub trait TaskHandle<R>: Future<Output = R> + Send {
    /// Cancels the task and discards its result.
    fn cancel(self);

    /// Starts the task if it has not started yet and keeps it running without a handle.
    fn detach(self);
}
