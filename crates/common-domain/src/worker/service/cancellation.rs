use core::future::Future;

pub trait Cancellation: Send + Sync {
    /// Returns `true` once the token has been cancelled.
    fn is_cancelled(&self) -> bool;
    /// Resolves when the token is cancelled (immediately if it already is).
    fn wait_for_cancellation(&self) -> impl Future<Output = ()> + Send;
}
