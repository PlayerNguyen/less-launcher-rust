use super::*;
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Barrier, Mutex};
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
