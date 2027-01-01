use core::future::Future;
use core::pin::Pin;
use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use common_domain::worker::CancelSignal;

struct State {
    cancelled: bool,
    wakers: Vec<Waker>,
}

#[derive(Clone)]
pub struct StdCancelSignal {
    state: Arc<Mutex<State>>,
}

impl StdCancelSignal {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State {
                cancelled: false,
                wakers: Vec::new(),
            })),
        }
    }
}

impl CancelSignal for StdCancelSignal {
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

    fn is_cancelled(&self) -> bool {
        lock(&self.state).cancelled
    }

    fn cancelled(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(poll_fn(|cx| {
            let mut state = lock(&self.state);
            if state.cancelled {
                return Poll::Ready(());
            }
            if !state
                .wakers
                .iter()
                .any(|waker| waker.will_wake(cx.waker()))
            {
                state.wakers.push(cx.waker().clone());
            }
            Poll::Pending
        }))
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
