use alloc::boxed::Box;

pub struct WatcherHandle {
    remove: Option<Box<dyn FnOnce() + Send + Sync>>,
}

impl WatcherHandle {
    pub fn new(remove: impl FnOnce() + Send + Sync + 'static) -> Self {
        Self {
            remove: Some(Box::new(remove)),
        }
    }

    /// Removes the watcher immediately.
    pub fn remove(mut self) {
        if let Some(remove) = self.remove.take() {
            remove();
        }
    }

    /// Keeps the watcher for the remaining lifetime of the factory.
    pub fn detach(mut self) {
        self.remove = None;
    }
}

impl Drop for WatcherHandle {
    fn drop(&mut self) {
        if let Some(remove) = self.remove.take() {
            remove();
        }
    }
}
