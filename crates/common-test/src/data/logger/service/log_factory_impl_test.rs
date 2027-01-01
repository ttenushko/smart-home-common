use std::error::Error;
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use common_data::logger::LogFactoryImpl;
use common_domain::logger::{LogFactory, LogLevel, LogWatcher};

use crate::fakes::{FakeTimeProvider, LogRecord, RecordingWatcher};

#[derive(Debug)]
struct TestError;

impl fmt::Display for TestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("boom")
    }
}

impl Error for TestError {}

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
    Arc<dyn LogWatcher>,
) {
    let time = FakeTimeProvider::new(1_000);
    let factory = LogFactoryImpl::new(Arc::new(time.clone()));
    let recording = Arc::new(RecordingWatcher::new());
    let watcher: Arc<dyn LogWatcher> = recording.clone();
    factory.add_watcher(watcher.clone());
    (factory, time, recording, watcher)
}

#[test]
fn emits_tagged_records_with_time_levels_and_error() {
    let (factory, time, recording, _watcher) = factory_with_watcher();
    let log = factory.get("unit-test");

    log.i(&|| format!("hello {}", 42));
    time.set(2_500);
    log.w(&|| "careful".to_owned());
    log.e_err(&TestError, &|| "failed".to_owned());

    assert_eq!(
        recording.records(),
        vec![
            LogRecord {
                tag: "unit-test".to_owned(),
                time_ms: 1_000,
                level: LogLevel::Info,
                message: "hello 42".to_owned(),
                error: None,
            },
            LogRecord {
                tag: "unit-test".to_owned(),
                time_ms: 2_500,
                level: LogLevel::Warning,
                message: "careful".to_owned(),
                error: None,
            },
            LogRecord {
                tag: "unit-test".to_owned(),
                time_ms: 2_500,
                level: LogLevel::Error,
                message: "failed".to_owned(),
                error: Some("boom".to_owned()),
            },
        ]
    );
}

#[test]
fn maps_every_level() {
    let (factory, _time, recording, _watcher) = factory_with_watcher();
    let log = factory.get("levels");

    log.v(&|| "v".to_owned());
    log.d(&|| "d".to_owned());
    log.i(&|| "i".to_owned());
    log.w(&|| "w".to_owned());
    log.e(&|| "e".to_owned());

    let recorded: Vec<LogLevel> = recording.records().into_iter().map(|r| r.level).collect();
    assert_eq!(
        recorded,
        [
            LogLevel::Verbose,
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warning,
            LogLevel::Error,
        ]
    );
}

#[test]
fn shared_watchers_are_deduplicated_and_removable() {
    let (factory, _time, recording, watcher) = factory_with_watcher();
    let clone = factory.clone();
    clone.add_watcher(watcher.clone());

    let log = factory.get("shared");
    log.d(&|| "one".to_owned());
    assert_eq!(recording.records().len(), 1);

    clone.remove_watcher(&watcher);
    log.d(&|| "two".to_owned());
    assert_eq!(recording.records().len(), 1);
}

#[test]
fn message_is_formatted_only_when_needed() {
    let time = FakeTimeProvider::new(0);
    let factory = LogFactoryImpl::new(Arc::new(time));
    let formatted = Arc::new(AtomicUsize::new(0));
    let log = factory.get("lazy");
    let counter = FormattedCounter(formatted.clone());

    log.v(&|| format!("{counter}"));
    assert_eq!(formatted.load(Ordering::SeqCst), 0);

    let recording = Arc::new(RecordingWatcher::new());
    let watcher: Arc<dyn LogWatcher> = recording.clone();
    factory.add_watcher(watcher);
    log.v(&|| format!("{counter}"));
    assert_eq!(formatted.load(Ordering::SeqCst), 1);
    assert_eq!(recording.records()[0].message, "counted");
}
