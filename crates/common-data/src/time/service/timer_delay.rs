use core::time::Duration;

use common_domain::time::Delay;

#[derive(Debug, Clone, Copy, Default)]
pub struct TimerDelay;

impl TimerDelay {
    pub const fn new() -> Self {
        Self
    }
}

impl Delay for TimerDelay {
    async fn delay(&self, duration: Duration) {
        futures_timer::Delay::new(duration).await;
    }
}
