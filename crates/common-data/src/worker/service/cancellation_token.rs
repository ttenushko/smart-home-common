use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use common_domain::worker::{Cancellation, CancellationToken};

struct State {
    cancelled: bool,
    wakers: Vec<Waker>,
}

#[derive(Clone)]
pub struct StdCancellationToken {
    state: Arc<Mutex<State>>,
}

impl StdCancellationToken {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State {
                cancelled: false,
                wakers: Vec::new(),
            })),
        }
    }
}

impl Cancellation for StdCancellationToken {
    fn is_cancelled(&self) -> bool {
        lock(&self.state).cancelled
    }

    async fn wait_for_cancellation(&self) {
        poll_fn(|cx| {
            let mut state = lock(&self.state);
            if state.cancelled {
                return Poll::Ready(());
            }
            if !state.wakers.iter().any(|waker| waker.will_wake(cx.waker())) {
                state.wakers.push(cx.waker().clone());
            }
            Poll::Pending
        })
        .await
    }
}

impl CancellationToken for StdCancellationToken {
    fn cancel(&self) {
        let wakers = {
            let mut state = lock(&self.state);
            if state.cancelled {
                return;
            }
            state.cancelled = true;
            core::mem::take(&mut state.wakers)
        };
        for waker in wakers {
            waker.wake();
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
