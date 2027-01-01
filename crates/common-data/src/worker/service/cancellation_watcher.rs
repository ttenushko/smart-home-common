use std::sync::Arc;

use common_domain::worker::Cancellation;

use super::StdCancellationToken;

/// Read-only cancellation view passed to tasks; cannot cancel the token itself.
pub struct CancellationWatcher {
    token: Arc<StdCancellationToken>,
}

impl CancellationWatcher {
    pub(super) fn new(token: Arc<StdCancellationToken>) -> Self {
        Self { token }
    }
}

impl Cancellation for CancellationWatcher {
    fn is_cancelled(&self) -> bool {
        self.token.is_cancelled()
    }

    async fn wait_for_cancellation(&self) {
        self.token.wait_for_cancellation().await;
    }
}
