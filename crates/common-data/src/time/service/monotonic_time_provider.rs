use common_domain::time::TimeProvider;

#[derive(Debug, Clone, Copy, Default)]
pub struct MonotonicTimeProvider;

impl MonotonicTimeProvider {
    pub const fn new() -> Self {
        Self
    }
}

#[cfg(not(target_os = "espidf"))]
impl TimeProvider for MonotonicTimeProvider {
    fn current_time_ms(&self) -> u64 {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_millis()
            .min(u64::MAX as u128) as u64
    }
}

#[cfg(target_os = "espidf")]
impl TimeProvider for MonotonicTimeProvider {
    fn current_time_ms(&self) -> u64 {
        let micros = unsafe { esp_idf_sys::esp_timer_get_time() };
        (micros.max(0) as u64) / 1000
    }
}
