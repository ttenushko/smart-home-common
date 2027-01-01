use alloc::boxed::Box;
use core::future::Future;
use core::pin::Pin;

pub trait CancelSignal: Send + Sync {
    /// Marks the signal as cancelled and wakes all waiters. Idempotent.
    fn cancel(&self);
    /// Returns `true` once `cancel()` has been called.
    fn is_cancelled(&self) -> bool;
    /// Resolves when the signal is cancelled (immediately if it already is).
    fn cancelled(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;
}
