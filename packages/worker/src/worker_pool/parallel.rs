use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use super::WorkerPool;

impl WorkerPool {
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
