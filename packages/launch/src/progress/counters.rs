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
    /// Creates a fresh counters instance wrapped in an `Arc` for sharing with workers.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A shared reference-counted `ByteCounters` initialized to zero.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let counters = ByteCounters::new();
    /// ```
    pub fn new() -> Arc<Self> {
        Arc::new(ByteCounters::default())
    }

    /// Adds `bytes` to the expected total byte counter.
    ///
    /// # Arguments
    ///
    /// * `bytes` - Number of bytes to add to the total.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the total counter is updated atomically.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// counters.add_total(1024);
    /// ```
    pub fn add_total(&self, bytes: u64) {
        self.total.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Sets the expected total byte counter to `bytes`.
    ///
    /// # Arguments
    ///
    /// * `bytes` - New total byte value.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the total counter is overwritten atomically.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// counters.set_total(total);
    /// ```
    pub fn set_total(&self, bytes: u64) {
        self.total.store(bytes, Ordering::Relaxed);
    }

    /// Records a network chunk as both network and completed bytes.
    ///
    /// # Arguments
    ///
    /// * `bytes` - Number of bytes received over the network.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the network and completed counters are updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// counters.add_network_chunk(4096);
    /// ```
    pub fn add_network_chunk(&self, bytes: u64) {
        self.network.fetch_add(bytes, Ordering::Relaxed);
        self.completed.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Records a cache hit: counts as completed bytes, never as network speed.
    ///
    /// # Arguments
    ///
    /// * `bytes` - Number of bytes satisfied from the cache.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the completed counter is updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// counters.add_cached_completed(2048);
    /// ```
    pub fn add_cached_completed(&self, bytes: u64) {
        self.completed.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Returns the current completed byte count.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The accumulated completed bytes.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let completed = counters.completed();
    /// ```
    pub fn completed(&self) -> u64 {
        self.completed.load(Ordering::Relaxed)
    }

    /// Returns the current expected total bytes.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The configured total bytes.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let total = counters.total();
    /// ```
    pub fn total(&self) -> u64 {
        self.total.load(Ordering::Relaxed)
    }

    /// Returns the number of bytes transferred over the network.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The accumulated network bytes, excluding cache hits.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let network = counters.network();
    /// ```
    pub fn network(&self) -> u64 {
        self.network.load(Ordering::Relaxed)
    }
}
