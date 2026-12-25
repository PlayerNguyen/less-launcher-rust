use std::num::NonZeroUsize;
use std::thread;

use super::WorkerPool;

/// Default upper bound for automatic pool sizing.
pub const DEFAULT_MAX_WORKERS: usize = 8;

/// Creates a worker pool with `workers` threads.
///
/// `0` is treated as `1`; otherwise the value is used as-is. Use [`default_worker_pool`] to size
/// the pool from [`std::thread::available_parallelism`].
pub fn worker_pool(workers: usize) -> WorkerPool {
    WorkerPool::new(workers)
}

/// Creates a worker pool sized from the host's available parallelism, capped at
/// [`DEFAULT_MAX_WORKERS`].
pub fn default_worker_pool() -> WorkerPool {
    let available = thread::available_parallelism()
        .map(NonZeroUsize::get)
        .unwrap_or(1);
    WorkerPool::new(available.min(DEFAULT_MAX_WORKERS))
}
