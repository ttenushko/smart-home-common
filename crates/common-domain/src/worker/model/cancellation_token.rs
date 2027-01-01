use core::future::Future;

pub trait CancellationToken: Send + Sync {
    /// Marks the token as cancelled and wakes all waiters. Idempotent.
    fn cancel(&self);
    /// Returns `true` once `cancel()` has been called.
    fn is_cancelled(&self) -> bool;
    /// Resolves when the token is cancelled (immediately if it already is).
    fn wait_for_cancellation(&self) -> impl Future<Output = ()> + Send;
}
