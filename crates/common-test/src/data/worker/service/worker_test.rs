use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use common_data::worker::Worker;
use common_domain::worker::{CancellationToken, TaskHandle, Worker as WorkerPort};
use futures_lite::future::{block_on, poll_once, zip};

use crate::support::wait_until;

#[test]
fn run_executes_on_worker_thread() {
    let io = Worker::new("t-io", 2, 1024 * 1024).unwrap();
    let name = block_on(io.run(|| std::thread::current().name().unwrap().to_string()));
    assert!(name.starts_with("t-io-"), "{name}");
}

#[test]
fn immediate_runs_on_caller_thread() {
    let caller = std::thread::current().id();
    let io = Worker::immediate();
    assert_eq!(block_on(io.run(|| std::thread::current().id())), caller);
}

#[test]
#[should_panic(expected = "Worker::immediate cannot spawn background tasks")]
fn immediate_spawn_is_unsupported() {
    let io = Worker::immediate();
    io.spawn(|_| async {});
}

#[test]
fn two_workers_run_blocking_jobs_in_parallel() {
    let io = Worker::new("t-par", 2, 1024 * 1024).unwrap();
    let started = Instant::now();
    let first = io.run(|| {
        std::thread::sleep(Duration::from_millis(200));
        1
    });
    let second = io.run(|| {
        std::thread::sleep(Duration::from_millis(200));
        2
    });
    let (a, b) = block_on(zip(first, second));
    let elapsed = started.elapsed();
    assert_eq!((a, b), (1, 2));
    assert!(
        elapsed < Duration::from_millis(360),
        "two workers did not run jobs in parallel: {elapsed:?}"
    );
}

#[test]
fn panic_propagates_to_awaiter_and_worker_survives() {
    let io = Worker::new("t-panic", 1, 1024 * 1024).unwrap();
    let result = catch_unwind(AssertUnwindSafe(|| {
        block_on(io.run(|| -> u8 { panic!("boom") }))
    }));
    assert!(result.is_err());
    assert_eq!(block_on(io.run(|| 7)), 7);
}

#[test]
fn limited_pool_applies_backpressure_without_failing() {
    let io = Worker::limited("t-lim", 1, 1024 * 1024, 1).unwrap();
    let (started_tx, started_rx) = mpsc::channel();
    let (release, gate) = mpsc::channel::<()>();

    let mut busy = Box::pin(io.run(move || {
        started_tx.send(()).unwrap();
        gate.recv().unwrap();
        1
    }));
    assert!(block_on(poll_once(&mut busy)).is_none());
    started_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("worker did not start the blocking job");

    let mut queued = Box::pin(io.run(|| 2));
    assert!(block_on(poll_once(&mut queued)).is_none());

    let mut waiting = Box::pin(io.run(|| 3));
    assert!(block_on(poll_once(&mut waiting)).is_none());
    drop(waiting);

    release.send(()).unwrap();
    assert_eq!(block_on(busy), 1);
    assert_eq!(block_on(queued), 2);
    assert_eq!(block_on(io.run(|| 4)), 4);
}

#[test]
fn spawn_runs_async_task_and_handle_cancels_it() {
    struct SetOnDrop(Arc<AtomicBool>);

    impl Drop for SetOnDrop {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    let io = Worker::new("t-spawn", 1, 1024 * 1024).unwrap();
    let started = Arc::new(AtomicBool::new(false));
    let dropped = Arc::new(AtomicBool::new(false));
    let started_flag = Arc::clone(&started);
    let guard = SetOnDrop(Arc::clone(&dropped));

    let handle = io.spawn(|_| async move {
        started_flag.store(true, Ordering::SeqCst);
        let _guard = guard;
        futures_lite::future::pending::<()>().await;
    });

    wait_until(|| started.load(Ordering::SeqCst));
    drop(handle);
    wait_until(|| dropped.load(Ordering::SeqCst));
}

#[test]
fn spawn_detached_keeps_running() {
    let io = Worker::new("t-detach", 1, 1024 * 1024).unwrap();
    let done = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&done);
    let handle = io.spawn(|_| async move {
        flag.store(true, Ordering::SeqCst);
    });
    handle.detach();
    wait_until(|| done.load(Ordering::SeqCst));
}

fn spawn_via_port<W: WorkerPort>(worker: &W, started: Arc<AtomicBool>) -> TaskHandle {
    worker.spawn(move |_cancel: Arc<W::Token>| async move {
        started.store(true, Ordering::SeqCst);
    })
}

#[test]
fn implements_domain_worker_port() {
    let io = Worker::new("t-port", 1, 1024 * 1024).unwrap();
    let started = Arc::new(AtomicBool::new(false));
    let handle = spawn_via_port(&io, Arc::clone(&started));
    wait_until(|| started.load(Ordering::SeqCst));
    handle.detach();

    let caller = std::thread::current().id();
    let worker_thread = block_on(WorkerPort::run(&io, || std::thread::current().id()));
    assert_ne!(worker_thread, caller);
    assert_eq!(block_on(WorkerPort::run(&Worker::immediate(), || 42)), 42);
}

#[test]
fn spawn_task_observes_cancellation_before_stop() {
    let io = Worker::new("t-coop", 1, 1024 * 1024).unwrap();
    let started = Arc::new(AtomicBool::new(false));
    let cleaned = Arc::new(AtomicBool::new(false));
    let started_flag = Arc::clone(&started);
    let cleaned_flag = Arc::clone(&cleaned);

    let handle = io.spawn(move |cancel| async move {
        started_flag.store(true, Ordering::SeqCst);
        cancel.wait_for_cancellation().await;
        assert!(cancel.is_cancelled());
        cleaned_flag.store(true, Ordering::SeqCst);
    });

    wait_until(|| started.load(Ordering::SeqCst));
    handle.cancel();
    wait_until(|| cleaned.load(Ordering::SeqCst));
}
