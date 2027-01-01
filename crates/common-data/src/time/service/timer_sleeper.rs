use core::time::Duration;

use common_domain::time::Sleeper;

#[derive(Debug, Clone, Copy, Default)]
pub struct TimerSleeper;

impl TimerSleeper {
    pub const fn new() -> Self {
        Self
    }
}

impl Sleeper for TimerSleeper {
    async fn sleep(&self, duration: Duration) {
        futures_timer::Delay::new(duration).await;
    }
}
