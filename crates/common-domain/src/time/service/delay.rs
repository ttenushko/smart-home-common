use core::time::Duration;

pub trait Delay: Send + Sync {
    async fn delay(&self, duration: Duration);
}
