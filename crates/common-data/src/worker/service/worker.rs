use std::future::Future;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use async_channel::{Receiver, Sender};
use async_executor::Executor;
use common_domain::worker::{CancelSignal, TaskHandle, Worker as WorkerPort};
use common_domain::Error;

use super::StdCancelSignal;

#[derive(Clone)]
struct Limiter {
    slots: Sender<()>,
    taken: Receiver<()>,
}

struct Permit(Receiver<()>);

impl Limiter {
    fn new(max_pending: usize) -> Self {
        let (slots, taken) = async_channel::bounded(max_pending);
        Self { slots, taken }
    }

    async fn acquire(&self) -> Permit {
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
    executor: Option<Arc<Executor<'static>>>,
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
    pub fn new(
        name_prefix: &str,
        thread_count: usize,
        stack_size: usize,
    ) -> Result<Self, Error> {
        Self::build(name_prefix, thread_count, stack_size, None)
    }

    pub fn limited(
        name_prefix: &str,
        thread_count: usize,
        stack_size: usize,
        max_pending: usize,
    ) -> Result<Self, Error> {
        Self::build(
            name_prefix,
            thread_count,
            stack_size,
            Some(max_pending.max(1)),
        )
    }

    /// Runs jobs inline on the caller thread; does not support `spawn`.
    pub fn immediate() -> Self {
        Self {
            inner: Arc::new(Inner {
                executor: None,
                limiter: None,
                stop: None,
                threads: Vec::new(),
            }),
        }
    }

    fn build(
        name_prefix: &str,
        thread_count: usize,
        stack_size: usize,
        max_pending: Option<usize>,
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
                executor: Some(executor),
                limiter: max_pending.map(Limiter::new),
                stop: Some(stop),
                threads,
            }),
        })
    }

    /// Runs a blocking job and returns its typed result.
    pub fn run<F, R>(&self, job: F) -> impl Future<Output = R> + Send + 'static
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static,
    {
        let this = self.clone();
        async move {
            let executor = match &this.inner.executor {
                Some(executor) => Arc::clone(executor),
                None => return job(),
            };
            let permit = match &this.inner.limiter {
                Some(limiter) => Some(limiter.acquire().await),
                None => None,
            };
            executor
                .spawn(async move {
                    drop(permit);
                    job()
                })
                .await
        }
    }

    /// Spawns an async background task on the worker's executor.
    ///
    /// Cancelling the returned handle signals the task cooperatively and
    /// drops it if it does not finish after observing the signal.
    pub fn spawn<F, Fut>(&self, task: F) -> TaskHandle
    where
        F: FnOnce(Arc<dyn CancelSignal>) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let Some(executor) = &self.inner.executor else {
            panic!(
                "Worker::immediate cannot spawn background tasks; \
                 use Worker::new(...) instead"
            );
        };
        let signal = Arc::new(StdCancelSignal::new());
        let task = task(Arc::clone(&signal) as Arc<dyn CancelSignal>);
        let cancelled = {
            let signal = Arc::clone(&signal) as Arc<dyn CancelSignal>;
            async move { signal.cancelled().await }
        };
        let wrapper = async move {
            // Poll the task first so a cooperative task can observe the signal
            // and finish (synchronous cleanup) before the hard cancel drops it.
            futures_lite::future::or(task, cancelled).await;
        };
        executor.spawn(wrapper).detach();
        let signal = Arc::clone(&signal);
        TaskHandle::new(move || signal.cancel())
    }
}

impl WorkerPort for Worker {
    fn run<F, R>(&self, job: F) -> impl Future<Output = R> + Send + 'static
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static,
    {
        Worker::run(self, job)
    }

    fn spawn<F, Fut>(&self, task: F) -> TaskHandle
    where
        F: FnOnce(Arc<dyn CancelSignal>) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        Worker::spawn(self, task)
    }
}
