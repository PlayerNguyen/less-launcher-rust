//! Scoped native worker pool built on `std::thread::scope`.
//!
//! No external threading dependency is used. A [`WorkerPool`] only stores a worker count; each
//! parallel operation spawns scoped native threads and joins them before returning, so borrowed
//! data (paths, HTTP clients, atomics, reporters behind locks, ...) can be used directly without
//! `'static` bounds.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;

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

    /// Executes `job` once for every item using up to `self.workers()` threads.
    ///
    /// Items are claimed from a shared atomic index; work-stealing-style balancing keeps workers
    /// busy even when items take different amounts of time. Panics from `job` propagate after the
    /// scope joins.
    pub fn for_each<T, F>(&self, items: &[T], job: F)
    where
        T: Sync,
        F: Fn(&T) + Sync,
    {
        self.for_each_indexed(items, |_, item| job(item));
    }

    /// Maps every item with `job` in parallel and returns results in input order.
    ///
    /// An empty input returns immediately without spawning threads. Results are written into
    /// per-index slots so ordering does not depend on completion order.
    pub fn map<T, R, F>(&self, items: &[T], job: F) -> Vec<R>
    where
        T: Sync,
        R: Send,
        F: Fn(&T) -> R + Sync,
    {
        self.map_indexed(items, |_, item| job(item))
    }

    /// Like [`WorkerPool::map`], but also passes the input index to `job`.
    pub fn map_indexed<T, R, F>(&self, items: &[T], job: F) -> Vec<R>
    where
        T: Sync,
        R: Send,
        F: Fn(usize, &T) -> R + Sync,
    {
        if items.is_empty() {
            return Vec::new();
        }
        let results: Vec<Mutex<Option<R>>> = items.iter().map(|_| Mutex::new(None)).collect();
        self.for_each_indexed(items, |index, item| {
            let result = job(index, item);
            if let Ok(mut slot) = results[index].lock() {
                *slot = Some(result);
            }
        });
        results
            .into_iter()
            .map(|slot| {
                slot.into_inner()
                    .expect("worker result lock poisoned")
                    .expect("worker did not produce a result for every item")
            })
            .collect()
    }

    fn for_each_indexed<T, F>(&self, items: &[T], job: F)
    where
        T: Sync,
        F: Fn(usize, &T) + Sync,
    {
        let next = AtomicUsize::new(0);
        let workers = self.workers.min(items.len());
        thread::scope(|scope| {
            for _ in 0..workers {
                let next = &next;
                let job = &job;
                scope.spawn(move || loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(index) else {
                        break;
                    };
                    job(index, item);
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Barrier;
    use std::time::Duration;

    #[test]
    fn worker_pool_normalizes_zero_and_exposes_size() {
        assert_eq!(worker_pool(0).workers(), 1);
        assert_eq!(worker_pool(4).workers(), 4);
        assert_eq!(WorkerPool::new(3), worker_pool(3));
        assert!(default_worker_pool().workers() >= 1);
        assert!(default_worker_pool().workers() <= DEFAULT_MAX_WORKERS);
    }

    #[test]
    fn run_spawns_each_worker_with_its_index() {
        let pool = worker_pool(4);
        let seen = Mutex::new(Vec::new());
        pool.run(|index| {
            seen.lock().unwrap().push((index, thread::current().id()));
        });
        let seen = seen.into_inner().unwrap();
        assert_eq!(seen.len(), 4);
        let indices: HashSet<usize> = seen.iter().map(|(index, _)| *index).collect();
        assert_eq!(indices, HashSet::from([0, 1, 2, 3]));
        let threads: HashSet<thread::ThreadId> = seen.iter().map(|(_, id)| *id).collect();
        assert_eq!(threads.len(), 4, "each worker must run on its own native thread");
    }

    #[test]
    fn for_each_visits_every_item_exactly_once() {
        let items: Vec<usize> = (0..257).collect();
        let visits: Vec<AtomicUsize> = items.iter().map(|_| AtomicUsize::new(0)).collect();
        worker_pool(4).for_each(&items, |item| {
            visits[*item].fetch_add(1, Ordering::SeqCst);
        });
        assert!(visits.iter().all(|visit| visit.load(Ordering::SeqCst) == 1));
    }

    #[test]
    fn map_preserves_input_order_and_runs_in_parallel() {
        let pool = worker_pool(2);
        let items: Vec<u32> = (0..10).collect();
        let outputs = pool.map(&items, |value| {
            if *value == 0 {
                thread::sleep(Duration::from_millis(15));
            }
            value * 2
        });
        assert_eq!(outputs, items.iter().map(|value| value * 2).collect::<Vec<_>>());
        assert!(pool.map::<u32, u32, _>(&[], |value| *value).is_empty());

        let barrier = Barrier::new(2);
        let items = [1, 2];
        let results = pool.map(&items, |value| {
            barrier.wait();
            *value + 1
        });
        assert_eq!(results, vec![2, 3]);
    }

    #[test]
    fn map_indexed_passes_stable_indices() {
        let pool = worker_pool(3);
        let items = ["a", "b", "c", "d"];
        let results = pool.map_indexed(&items, |index, item| (index, *item));
        assert_eq!(
            results,
            vec![(0, "a"), (1, "b"), (2, "c"), (3, "d")]
        );
    }

    #[test]
    fn single_worker_pool_still_works() {
        let pool = worker_pool(1);
        let results = pool.map(&[1, 2, 3], |value| value * 10);
        assert_eq!(results, vec![10, 20, 30]);
    }
}
