use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use std::sync::Arc;

use async_executor::Executor;
use common_domain::worker::{CancellationToken, TaskHandle};

use super::worker::Limiter;

/// Handle returned by [`Worker::run`](super::Worker::run).
///
/// The task is submitted on the first poll (or immediately for `LaunchMode::Immediate`).
/// Cancels the task's token on drop unless detached, cancelled or completed.
pub struct TaskGuard<T: CancellationToken + 'static, R: Send + 'static> {
    token: Arc<T>,
    executor: Arc<Executor<'static>>,
    limiter: Option<Limiter>,
    job: Option<Pin<Box<dyn Future<Output = R> + Send>>>,
    running: Option<async_executor::Task<Option<R>>>,
    armed: bool,
}

impl<T: CancellationToken + 'static, R: Send + 'static> TaskGuard<T, R> {
    pub(super) fn new(
        token: Arc<T>,
        executor: Arc<Executor<'static>>,
        limiter: Option<Limiter>,
        job: Pin<Box<dyn Future<Output = R> + Send>>,
    ) -> Self {
        Self {
            token,
            executor,
            limiter,
            job: Some(job),
            running: None,
            armed: true,
        }
    }

    pub(super) fn start(&mut self) {
        let Some(job) = self.job.take() else {
            return;
        };
        let token = Arc::clone(&self.token);
        let limiter = self.limiter.take();
        let wrapper = async move {
            let job_arm = async move {
                let _permit = match limiter {
                    Some(limiter) => Some(limiter.acquire().await),
                    None => None,
                };
                Some(job.await)
            };
            let cancel_arm = async move {
                token.wait_for_cancellation().await;
                None
            };
            futures_lite::future::or(job_arm, cancel_arm).await
        };
        self.running = Some(self.executor.spawn(wrapper));
    }
}

impl<T: CancellationToken + 'static, R: Send + 'static> TaskHandle<R> for TaskGuard<T, R> {
    fn cancel(mut self) {
        self.armed = false;
        self.token.cancel();
        if let Some(task) = self.running.take() {
            task.detach();
        }
    }

    fn detach(mut self) {
        self.start();
        self.armed = false;
        if let Some(task) = self.running.take() {
            task.detach();
        }
    }
}

impl<T: CancellationToken + 'static, R: Send + 'static> Future for TaskGuard<T, R> {
    type Output = R;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<R> {
        let this = self.get_mut();
        if this.job.is_some() {
            this.start();
        }
        let Some(task) = this.running.as_mut() else {
            panic!("task handle polled after completion");
        };
        match Pin::new(task).poll(cx) {
            Poll::Ready(Some(value)) => {
                this.armed = false;
                this.running = None;
                Poll::Ready(value)
            }
            Poll::Ready(None) => {
                this.running = None;
                panic!("task was cancelled before producing a result");
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

impl<T: CancellationToken + 'static, R: Send + 'static> Drop for TaskGuard<T, R> {
    fn drop(&mut self) {
        if self.armed {
            self.token.cancel();
        }
        if let Some(task) = self.running.take() {
            task.detach();
        }
    }
}
