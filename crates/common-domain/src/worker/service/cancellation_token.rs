use super::Cancellation;

pub trait CancellationToken: Cancellation {
    /// Marks the token as cancelled and wakes all waiters. Idempotent.
    fn cancel(&self);
}
