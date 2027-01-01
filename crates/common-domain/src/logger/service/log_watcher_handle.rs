pub trait LogWatcherHandle: Send {
    /// Removes the watcher immediately.
    fn remove(self);

    /// Keeps the watcher for the remaining lifetime of the factory.
    fn detach(self);
}
