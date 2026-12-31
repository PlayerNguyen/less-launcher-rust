use std::num::NonZeroUsize;
use std::thread;

use super::WorkerPool;

/// Default upper bound for automatic pool sizing.
pub const DEFAULT_MAX_WORKERS: usize = 8;

/// Creates a worker pool with `workers` threads.
///
/// `0` is treated as `1`; otherwise the value is used as-is. Use [`default_worker_pool`] to size
/// the pool from [`std::thread::available_parallelism`].
///
/// # Arguments
///
/// * `workers` - Requested number of worker threads; `0` becomes `1`.
///
/// # Returns
///
/// A [`WorkerPool`] configured with the effective worker count.
///
/// # Examples
///
/// ```rust,ignore
/// let pool = worker_pool(0);
/// assert_eq!(pool.workers(), 1);
/// ```
pub fn worker_pool(workers: usize) -> WorkerPool {
    WorkerPool::new(workers)
}

/// Creates a worker pool sized from the host's available parallelism, capped at
/// [`DEFAULT_MAX_WORKERS`].
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A [`WorkerPool`] using between `1` and [`DEFAULT_MAX_WORKERS`] workers.
///
/// # Examples
///
/// ```rust,ignore
/// let pool = default_worker_pool();
/// assert!(pool.workers() >= 1);
/// ```
pub fn default_worker_pool() -> WorkerPool {
    let available = thread::available_parallelism()
        .map(NonZeroUsize::get)
        .unwrap_or(1);
    WorkerPool::new(available.min(DEFAULT_MAX_WORKERS))
}
