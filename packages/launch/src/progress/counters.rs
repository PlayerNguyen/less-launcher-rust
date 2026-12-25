use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Atomic byte counters shared by download workers and progress snapshots.
#[derive(Debug, Default)]
pub struct ByteCounters {
    total: AtomicU64,
    completed: AtomicU64,
    network: AtomicU64,
}

impl ByteCounters {
    pub fn new() -> Arc<Self> {
        Arc::new(ByteCounters::default())
    }

    pub fn add_total(&self, bytes: u64) {
        self.total.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn set_total(&self, bytes: u64) {
        self.total.store(bytes, Ordering::Relaxed);
    }

    pub fn add_network_chunk(&self, bytes: u64) {
        self.network.fetch_add(bytes, Ordering::Relaxed);
        self.completed.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Records a cache hit: counts as completed bytes, never as network speed.
    pub fn add_cached_completed(&self, bytes: u64) {
        self.completed.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn completed(&self) -> u64 {
        self.completed.load(Ordering::Relaxed)
    }

    pub fn total(&self) -> u64 {
        self.total.load(Ordering::Relaxed)
    }

    pub fn network(&self) -> u64 {
        self.network.load(Ordering::Relaxed)
    }
}
