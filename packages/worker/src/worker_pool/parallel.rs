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
    ///
    /// # Arguments
    ///
    /// * `items` - Shared input slice whose items are each passed to `job` once.
    /// * `job` - Thread-safe callback invoked with a reference to each item.
    ///
    /// # Returns
    ///
    /// Nothing; returns after every item has been processed and joins all worker threads.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let pool = WorkerPool::new(2);
    /// pool.for_each(&[1, 2, 3], |value| println!("{value}"));
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `items` - Shared input slice to transform.
    /// * `job` - Thread-safe callback producing one result for each item.
    ///
    /// # Returns
    ///
    /// A vector of results in the same order as `items`; empty when `items` is empty.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let pool = WorkerPool::new(2);
    /// let squares = pool.map(&[1, 2, 3], |value| value * value);
    /// assert_eq!(squares, vec![1, 4, 9]);
    /// ```
    pub fn map<T, R, F>(&self, items: &[T], job: F) -> Vec<R>
    where
        T: Sync,
        R: Send,
        F: Fn(&T) -> R + Sync,
    {
        self.map_indexed(items, |_, item| job(item))
    }

    /// Like [`WorkerPool::map`], but also passes the input index to `job`.
    ///
    /// # Arguments
    ///
    /// * `items` - Shared input slice to transform.
    /// * `job` - Thread-safe callback receiving the zero-based index and item reference.
    ///
    /// # Returns
    ///
    /// A vector of results in input order, with each slot populated from its matching index.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let pool = WorkerPool::new(2);
    /// let indexed = pool.map_indexed(&["a", "b"], |index, value| format!("{index}:{value}"));
    /// assert_eq!(indexed, vec!["0:a".to_string(), "1:b".to_string()]);
    /// ```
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

    /// Runs an index-aware job over all items using dynamic work stealing.
    ///
    /// # Arguments
    ///
    /// * `items` - Shared input slice to process.
    /// * `job` - Thread-safe callback invoked with each item's index and reference.
    ///
    /// # Returns
    ///
    /// Nothing; waits for all worker threads to drain the item queue.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let pool = WorkerPool::new(2);
    /// pool.for_each_indexed(&[10, 20], |index, value| println!("{index}: {value}"));
    /// ```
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
