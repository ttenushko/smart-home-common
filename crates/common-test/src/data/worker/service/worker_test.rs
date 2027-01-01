use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use common_data::worker::Worker;
use common_domain::worker::{Cancellation, LaunchMode, TaskHandle, Worker as WorkerPort};
use futures_lite::future::{block_on, poll_once, zip};

use crate::support::wait_until;

#[test]
fn run_executes_on_worker_thread() {
    let io = Worker::new("t-io", 2, 1024 * 1024).unwrap();
    let name = block_on(io.run(
        |_| async { std::thread::current().name().unwrap().to_string() },
        LaunchMode::Lazy,
    ));
    assert!(name.starts_with("t-io-"), "{name}");
}

#[test]
fn lazy_run_starts_only_when_awaited() {
    let io = Worker::new("t-lazy", 1, 1024 * 1024).unwrap();
    let started = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&started);

    let handle = io.run(
        move |_| async move {
            flag.store(true, Ordering::SeqCst);
            1
        },
        LaunchMode::Lazy,
    );
    std::thread::sleep(Duration::from_millis(30));
    assert!(!started.load(Ordering::SeqCst));

    assert_eq!(block_on(handle), 1);
    assert!(started.load(Ordering::SeqCst));
}

#[test]
fn dropping_lazy_handle_never_runs_task() {
    let io = Worker::new("t-lazy-drop", 1, 1024 * 1024).unwrap();
    let started = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&started);

    let handle = io.run(
        move |_| async move {
            flag.store(true, Ordering::SeqCst);
        },
        LaunchMode::Lazy,
    );
    drop(handle);
    std::thread::sleep(Duration::from_millis(30));
    assert!(!started.load(Ordering::SeqCst));
}

#[test]
fn immediate_run_starts_without_being_awaited() {
    let io = Worker::new("t-imm", 1, 1024 * 1024).unwrap();
    let started = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&started);

    let handle = io.run(
        move |_| async move {
            flag.store(true, Ordering::SeqCst);
        },
        LaunchMode::Immediate,
    );
    wait_until(|| started.load(Ordering::SeqCst));
    handle.detach();
}

#[test]
fn lazy_detach_starts_task_in_background() {
    let io = Worker::new("t-lazy-detach", 1, 1024 * 1024).unwrap();
    let started = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&started);

    let handle = io.run(
        move |_| async move {
            flag.store(true, Ordering::SeqCst);
        },
        LaunchMode::Lazy,
    );
    std::thread::sleep(Duration::from_millis(30));
    assert!(!started.load(Ordering::SeqCst));

    handle.detach();
    wait_until(|| started.load(Ordering::SeqCst));
}

#[test]
fn two_runs_execute_in_parallel() {
    let io = Worker::new("t-par", 2, 1024 * 1024).unwrap();
    let started = Instant::now();
    let first = io.run(
        |_| async {
            std::thread::sleep(Duration::from_millis(200));
            1
        },
        LaunchMode::Lazy,
    );
    let second = io.run(
        |_| async {
            std::thread::sleep(Duration::from_millis(200));
            2
        },
        LaunchMode::Lazy,
    );
    let (a, b) = block_on(zip(first, second));
    let elapsed = started.elapsed();
    assert_eq!((a, b), (1, 2));
    assert!(
        elapsed < Duration::from_millis(360),
        "jobs did not run in parallel: {elapsed:?}"
    );
}

#[test]
fn panic_propagates_to_awaiter_and_worker_survives() {
    let io = Worker::new("t-panic", 1, 1024 * 1024).unwrap();
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _: () = block_on(io.run(|_| async { panic!("boom") }, LaunchMode::Lazy));
    }));
    assert!(result.is_err());
    assert_eq!(block_on(io.run(|_| async { 7 }, LaunchMode::Lazy)), 7);
}

#[test]
fn limited_pool_limits_concurrent_jobs() {
    let io = Worker::limited("t-lim", 2, 1024 * 1024, 1).unwrap();
    let (started_tx, started_rx) = mpsc::channel();
    let (release, gate) = mpsc::channel::<()>();

    let mut busy = Box::pin(io.run(
        move |_| async move {
            started_tx.send(()).unwrap();
            gate.recv().unwrap();
            1
        },
        LaunchMode::Lazy,
    ));
    assert!(block_on(poll_once(&mut busy)).is_none());
    started_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("worker did not start the job");

    let mut queued = Box::pin(io.run(|_| async { 2 }, LaunchMode::Lazy));
    assert!(block_on(poll_once(&mut queued)).is_none());

    let mut waiting = Box::pin(io.run(|_| async { 3 }, LaunchMode::Lazy));
    assert!(block_on(poll_once(&mut waiting)).is_none());
    drop(waiting);

    release.send(()).unwrap();
    assert_eq!(block_on(busy), 1);
    assert_eq!(block_on(queued), 2);
    assert_eq!(block_on(io.run(|_| async { 4 }, LaunchMode::Lazy)), 4);
}

#[test]
fn immediate_run_cancels_task_on_drop() {
    struct SetOnDrop(Arc<AtomicBool>);

    impl Drop for SetOnDrop {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    let io = Worker::new("t-cancel-drop", 1, 1024 * 1024).unwrap();
    let started = Arc::new(AtomicBool::new(false));
    let dropped = Arc::new(AtomicBool::new(false));
    let started_flag = Arc::clone(&started);
    let guard = SetOnDrop(Arc::clone(&dropped));

    let handle = io.run(
        move |_| async move {
            started_flag.store(true, Ordering::SeqCst);
            let _guard = guard;
            futures_lite::future::pending::<()>().await;
        },
        LaunchMode::Immediate,
    );

    wait_until(|| started.load(Ordering::SeqCst));
    drop(handle);
    wait_until(|| dropped.load(Ordering::SeqCst));
}

fn run_via_port<W: WorkerPort>(worker: &W, started: Arc<AtomicBool>) -> W::Handle<()> {
    worker.run(
        move |_watcher: Arc<W::Watcher>| async move {
            started.store(true, Ordering::SeqCst);
        },
        LaunchMode::Immediate,
    )
}

#[test]
fn implements_domain_worker_port() {
    let io = Worker::new("t-port", 1, 1024 * 1024).unwrap();
    let started = Arc::new(AtomicBool::new(false));
    let handle = run_via_port(&io, Arc::clone(&started));
    wait_until(|| started.load(Ordering::SeqCst));
    handle.detach();

    let caller = std::thread::current().id();
    let worker_thread = block_on(WorkerPort::run(
        &io,
        |_| async { std::thread::current().id() },
        LaunchMode::Lazy,
    ));
    assert_ne!(worker_thread, caller);
}

#[test]
fn task_observes_cancellation_before_stop() {
    let io = Worker::new("t-coop", 1, 1024 * 1024).unwrap();
    let started = Arc::new(AtomicBool::new(false));
    let cleaned = Arc::new(AtomicBool::new(false));
    let started_flag = Arc::clone(&started);
    let cleaned_flag = Arc::clone(&cleaned);

    let handle = io.run(
        move |watcher| async move {
            started_flag.store(true, Ordering::SeqCst);
            watcher.wait_for_cancellation().await;
            assert!(watcher.is_cancelled());
            cleaned_flag.store(true, Ordering::SeqCst);
        },
        LaunchMode::Immediate,
    );

    wait_until(|| started.load(Ordering::SeqCst));
    handle.cancel();
    wait_until(|| cleaned.load(Ordering::SeqCst));
}
