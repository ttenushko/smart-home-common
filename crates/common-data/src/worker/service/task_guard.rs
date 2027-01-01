use std::sync::Arc;

use common_domain::worker::{CancellationToken, TaskHandle};

/// Handle returned by [`Worker::spawn`](super::Worker::spawn).
///
/// Cancels the task's token on drop unless detached or cancelled explicitly.
pub struct TaskGuard<T: CancellationToken> {
    token: Arc<T>,
    armed: bool,
}

impl<T: CancellationToken> TaskGuard<T> {
    pub(super) fn new(token: Arc<T>) -> Self {
        Self { token, armed: true }
    }
}

impl<T: CancellationToken> TaskHandle for TaskGuard<T> {
    fn cancel(mut self) {
        self.armed = false;
        self.token.cancel();
    }

    fn detach(mut self) {
        self.armed = false;
    }
}

impl<T: CancellationToken> Drop for TaskGuard<T> {
    fn drop(&mut self) {
        if self.armed {
            self.token.cancel();
        }
    }
}
