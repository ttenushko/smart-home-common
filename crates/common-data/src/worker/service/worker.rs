use std::future::Future;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use async_channel::{Receiver, Sender};
use async_executor::Executor;
use common_domain::worker::{LaunchMode, Worker as WorkerPort};
use common_domain::Error;

use super::{CancellationWatcher, StdCancellationToken, TaskGuard};

#[derive(Clone)]
pub(super) struct Limiter {
    slots: Sender<()>,
    taken: Receiver<()>,
}

pub(super) struct Permit(Receiver<()>);

impl Limiter {
    fn new(max_concurrent: usize) -> Self {
        let (slots, taken) = async_channel::bounded(max_concurrent);
        Self { slots, taken }
    }

    pub(super) async fn acquire(&self) -> Permit {
        let _ = self.slots.send(()).await;
        Permit(self.taken.clone())
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        let _ = self.0.try_recv();
    }
}

struct Inner {
    executor: Arc<Executor<'static>>,
    limiter: Option<Limiter>,
    stop: Option<Sender<()>>,
    threads: Vec<JoinHandle<()>>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            stop.close();
        }
        let current = thread::current().id();
        for handle in self.threads.drain(..) {
            if handle.thread().id() != current {
                let _ = handle.join();
            }
        }
    }
}

#[derive(Clone)]
pub struct Worker {
    inner: Arc<Inner>,
}

impl Worker {
    pub fn new(name_prefix: &str, thread_count: usize, stack_size: usize) -> Result<Self, Error> {
        Self::build(name_prefix, thread_count, stack_size, None)
    }

    pub fn limited(
        name_prefix: &str,
        thread_count: usize,
        stack_size: usize,
        max_concurrent: usize,
    ) -> Result<Self, Error> {
        Self::build(
            name_prefix,
            thread_count,
            stack_size,
            Some(max_concurrent.max(1)),
        )
    }

    fn build(
        name_prefix: &str,
        thread_count: usize,
        stack_size: usize,
        max_concurrent: Option<usize>,
    ) -> Result<Self, Error> {
        if thread_count == 0 {
            return Err(Error::InvalidArgument);
        }

        let executor = Arc::new(Executor::new());
        let (stop, stop_rx) = async_channel::bounded::<()>(1);
        let mut threads = Vec::with_capacity(thread_count);

        for index in 0..thread_count {
            let executor = Arc::clone(&executor);
            let stop_rx = stop_rx.clone();
            let handle = thread::Builder::new()
                .name(format!("{name_prefix}-{index}"))
                .stack_size(stack_size)
                .spawn(move || {
                    let _ = futures_lite::future::block_on(executor.run(stop_rx.recv()));
                })
                .map_err(|_| Error::Unavailable)?;
            threads.push(handle);
        }

        drop(stop_rx);
        Ok(Self {
            inner: Arc::new(Inner {
                executor,
                limiter: max_concurrent.map(Limiter::new),
                stop: Some(stop),
                threads,
            }),
        })
    }

    /// Runs an async task on the worker and returns its handle.
    ///
    /// With [`LaunchMode::Lazy`] the task is submitted on the first poll of the
    /// handle; with [`LaunchMode::Immediate`] it is submitted right away.
    pub fn run<F, Fut, R>(
        &self,
        task: F,
        launch_mode: LaunchMode,
    ) -> TaskGuard<StdCancellationToken, R>
    where
        F: FnOnce(Arc<CancellationWatcher>) -> Fut + Send + 'static,
        Fut: Future<Output = R> + Send + 'static,
        R: Send + 'static,
    {
        let token = Arc::new(StdCancellationToken::new());
        let watcher = Arc::new(CancellationWatcher::new(Arc::clone(&token)));
        let job: std::pin::Pin<Box<dyn Future<Output = R> + Send>> = Box::pin(task(watcher));
        let mut guard = TaskGuard::new(
            token,
            Arc::clone(&self.inner.executor),
            self.inner.limiter.clone(),
            job,
        );
        if launch_mode == LaunchMode::Immediate {
            guard.start();
        }
        guard
    }
}

impl WorkerPort for Worker {
    type Watcher = CancellationWatcher;
    type Handle<R: Send + 'static> = TaskGuard<StdCancellationToken, R>;

    fn run<F, Fut, R>(&self, task: F, launch_mode: LaunchMode) -> Self::Handle<R>
    where
        F: FnOnce(Arc<Self::Watcher>) -> Fut + Send + 'static,
        Fut: Future<Output = R> + Send + 'static,
        R: Send + 'static,
    {
        Worker::run(self, task, launch_mode)
    }
}
