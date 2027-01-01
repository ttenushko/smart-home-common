use std::time::{Duration, Instant};

use common_data::time::{MonotonicTimeProvider, SystemTimeProvider, TimerSleeper};
use common_domain::time::{Sleeper, TimeProvider};

#[test]
fn system_time_is_close_to_unix_epoch_millis() {
    let now = SystemTimeProvider::new().current_time_ms();
    assert!(now > 1_600_000_000_000, "unexpected system time: {now}");
}

#[test]
fn monotonic_time_does_not_go_backwards_and_advances() {
    let provider = MonotonicTimeProvider::new();
    let first = provider.current_time_ms();
    std::thread::sleep(Duration::from_millis(25));
    let second = provider.current_time_ms();
    assert!(second >= first, "{first} -> {second}");
    assert!(second - first >= 10, "{first} -> {second}");
}

#[test]
fn timer_sleeper_waits_at_least_requested_duration() {
    let started = Instant::now();
    futures_lite::future::block_on(TimerSleeper::new().sleep(Duration::from_millis(30)));
    assert!(
        started.elapsed() >= Duration::from_millis(25),
        "slept only {:?}",
        started.elapsed()
    );
}
