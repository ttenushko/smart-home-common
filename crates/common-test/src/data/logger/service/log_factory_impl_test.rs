use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use common_data::logger::{LogFactoryImpl, LogWatcherGuard};
use common_domain::logger::{LogFactory, LogLevel, LogWatcherHandle};

use crate::fakes::{FakeTimeProvider, LogRecord, RecordingWatcher};

struct FormattedCounter(Arc<AtomicUsize>);

impl fmt::Display for FormattedCounter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fetch_add(1, Ordering::SeqCst);
        f.write_str("counted")
    }
}

fn factory_with_watcher() -> (
    LogFactoryImpl,
    FakeTimeProvider,
    Arc<RecordingWatcher>,
    LogWatcherGuard,
) {
    let time = FakeTimeProvider::new(1_000);
    let factory = LogFactoryImpl::new(Arc::new(time.clone()));
    let recording = Arc::new(RecordingWatcher::new());
    let handle = factory.add_watcher(recording.clone());
    (factory, time, recording, handle)
}

#[test]
fn emits_tagged_records_with_time_level_and_message() {
    let (factory, time, recording, _handle) = factory_with_watcher();
    let log = factory.logger("unit-test");

    log.info(format_args!("hello {}", 42));
    time.set(2_500);
    log.warn(format_args!("careful"));
    log.error(format_args!("failed: {}", "boom"));

    assert_eq!(
        recording.records(),
        vec![
            LogRecord {
                tag: "unit-test".to_owned(),
                time_ms: 1_000,
                level: LogLevel::Info,
                message: "hello 42".to_owned(),
            },
            LogRecord {
                tag: "unit-test".to_owned(),
                time_ms: 2_500,
                level: LogLevel::Warn,
                message: "careful".to_owned(),
            },
            LogRecord {
                tag: "unit-test".to_owned(),
                time_ms: 2_500,
                level: LogLevel::Error,
                message: "failed: boom".to_owned(),
            },
        ]
    );
}

#[test]
fn maps_every_level() {
    let (factory, _time, recording, _handle) = factory_with_watcher();
    let log = factory.logger("levels");

    log.trace(format_args!("t"));
    log.debug(format_args!("d"));
    log.info(format_args!("i"));
    log.warn(format_args!("w"));
    log.error(format_args!("e"));

    let recorded: Vec<LogLevel> = recording.records().into_iter().map(|r| r.level).collect();
    assert_eq!(
        recorded,
        [
            LogLevel::Trace,
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
        ]
    );
}

#[test]
fn logger_returns_cached_instance_per_tag() {
    let (factory, _time, _recording, _handle) = factory_with_watcher();

    let first = factory.logger("cached");
    let second = factory.logger("cached");
    let other = factory.logger("other");

    assert!(Arc::ptr_eq(&first, &second));
    assert!(!Arc::ptr_eq(&first, &other));
}

#[test]
fn shared_watchers_are_deduplicated() {
    let (factory, _time, recording, _handle) = factory_with_watcher();
    let log = factory.logger("shared");

    let duplicate = factory.add_watcher(recording.clone());
    log.debug(format_args!("one"));
    assert_eq!(recording.records().len(), 1);

    duplicate.remove();
    log.debug(format_args!("two"));
    assert_eq!(recording.records().len(), 1);
}

#[test]
fn watcher_handle_drop_unsubscribes_watcher() {
    let time = FakeTimeProvider::new(0);
    let factory = LogFactoryImpl::new(Arc::new(time));
    let recording = Arc::new(RecordingWatcher::new());
    let log = factory.logger("drop");
    let handle = factory.add_watcher(recording.clone());

    log.info(format_args!("recorded"));
    assert_eq!(recording.records().len(), 1);

    drop(handle);
    log.info(format_args!("ignored"));
    assert_eq!(recording.records().len(), 1);
}

#[test]
fn watcher_handle_remove_unsubscribes_immediately() {
    let time = FakeTimeProvider::new(0);
    let factory = LogFactoryImpl::new(Arc::new(time));
    let recording = Arc::new(RecordingWatcher::new());
    let log = factory.logger("remove");
    let handle = factory.add_watcher(recording.clone());

    log.info(format_args!("recorded"));
    handle.remove();
    log.info(format_args!("ignored"));
    assert_eq!(recording.records().len(), 1);
}

#[test]
fn detached_watcher_stays_subscribed() {
    let time = FakeTimeProvider::new(0);
    let factory = LogFactoryImpl::new(Arc::new(time));
    let recording = Arc::new(RecordingWatcher::new());
    let log = factory.logger("detach");

    factory.add_watcher(recording.clone()).detach();
    log.info(format_args!("first"));
    log.info(format_args!("second"));

    assert_eq!(recording.records().len(), 2);
}

#[test]
fn message_is_formatted_only_when_a_watcher_renders_it() {
    let time = FakeTimeProvider::new(0);
    let factory = LogFactoryImpl::new(Arc::new(time));
    let formatted = Arc::new(AtomicUsize::new(0));
    let log = factory.logger("lazy");
    let counter = FormattedCounter(formatted.clone());

    log.trace(format_args!("{counter}"));
    assert_eq!(formatted.load(Ordering::SeqCst), 0);

    let recording = Arc::new(RecordingWatcher::new());
    let handle = factory.add_watcher(recording.clone());
    log.trace(format_args!("{counter}"));
    assert_eq!(formatted.load(Ordering::SeqCst), 1);
    assert_eq!(recording.records()[0].message, "counted");

    handle.remove();
    log.trace(format_args!("{counter}"));
    assert_eq!(formatted.load(Ordering::SeqCst), 1);
}

#[test]
fn macros_forward_to_the_log_methods() {
    let (factory, _time, recording, _handle) = factory_with_watcher();
    let log = factory.logger("macros");
    let value = 7;

    common_domain::log_trace!(log, "trace");
    common_domain::log_debug!(log, "value = {value}");
    common_domain::log_info!(log, "info");
    common_domain::log_warn!(log, "warn {}", "arg");
    common_domain::log_error!(log, "error");

    let records = recording.records();
    let messages: Vec<&str> = records.iter().map(|r| r.message.as_str()).collect();
    let levels: Vec<LogLevel> = records.iter().map(|r| r.level).collect();
    assert_eq!(
        messages,
        ["trace", "value = 7", "info", "warn arg", "error"]
    );
    assert_eq!(
        levels,
        [
            LogLevel::Trace,
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
        ]
    );
}
