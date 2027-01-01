use core::future::Future;
use core::time::Duration;

pub trait Delay: Send + Sync {
    fn delay(&self, duration: Duration) -> impl Future<Output = ()> + Send;
}
