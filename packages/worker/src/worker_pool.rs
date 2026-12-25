//! Scoped native worker pool built on `std::thread::scope`.
//!
//! No external threading dependency is used. A [`WorkerPool`] only stores a worker count; each
//! parallel operation spawns scoped native threads and joins them before returning, so borrowed
//! data (paths, HTTP clients, atomics, reporters behind locks, ...) can be used directly without
//! `'static` bounds.

mod defaults;
mod parallel;

use std::thread;

pub use defaults::{DEFAULT_MAX_WORKERS, default_worker_pool, worker_pool};

/// Number of native threads to use for a pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorkerPool {
    workers: usize,
}

impl Default for WorkerPool {
    fn default() -> Self {
        default_worker_pool()
    }
}

impl WorkerPool {
    /// Creates a pool configured with `workers` workers (`0` becomes `1`).
    pub const fn new(workers: usize) -> Self {
        WorkerPool {
            workers: if workers == 0 { 1 } else { workers },
        }
    }

    /// Creates a pool sized from the host's available parallelism, capped at
    /// [`DEFAULT_MAX_WORKERS`].
    pub fn with_available_parallelism() -> Self {
        default_worker_pool()
    }

    /// Configured number of workers.
    pub const fn workers(&self) -> usize {
        self.workers
    }

    /// Runs `job(worker_index)` concurrently on every configured worker and waits for all.
    ///
    /// This is useful for worker-indexed patterns such as chunked loops. Each invocation runs on
    /// its own scoped native thread, so at most `self.workers()` threads are created.
    pub fn run<F>(&self, job: F)
    where
        F: Fn(usize) + Sync,
    {
        thread::scope(|scope| {
            for index in 0..self.workers {
                let job = &job;
                scope.spawn(move || job(index));
            }
        });
    }
}

#[cfg(test)]
#[path = "test_worker_pool.rs"]
mod tests;
