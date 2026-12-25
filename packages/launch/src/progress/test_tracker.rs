use super::*;
use crate::model::LaunchStage;

#[test]
fn cache_hits_count_completed_bytes_but_not_speed() {
    let counters = ByteCounters::new();
    let mut tracker = ProgressTracker::new(counters.clone());
    tracker.counters().add_total(1000);
    tracker.record_network_chunk(1.0, 100);
    tracker.record_cache_hit(400);
    let snapshot = tracker.snapshot(1.1, LaunchStage::Downloading);
    assert_eq!(snapshot.completed_bytes, 500);
    assert_eq!(snapshot.total_bytes, 1000);
    assert_eq!(counters.network(), 100);
    assert!(snapshot.speed_bytes_per_sec.unwrap() > 0.0);
    assert!(snapshot.eta_seconds.is_some());

    let verifying = tracker.snapshot(2.0, LaunchStage::Verifying);
    assert_eq!(verifying.speed_bytes_per_sec, None);
    assert_eq!(verifying.eta_seconds, None);
}

#[test]
fn progress_events_are_throttled_to_requested_rate() {
    let mut throttle = EventThrottle::new(0.125);
    assert!(throttle.should_emit(0.0, false));
    assert!(!throttle.should_emit(0.05, false));
    assert!(!throttle.should_emit(0.124, false));
    assert!(throttle.should_emit(0.125, false));
    assert!(throttle.should_emit(0.126, true), "forced events always pass");
}

#[test]
fn counters_are_atomic_under_concurrent_updates() {
    let counters = ByteCounters::new();
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counters = counters.clone();
        handles.push(std::thread::spawn(move || {
            for _ in 0..1000 {
                counters.add_network_chunk(10);
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    assert_eq!(counters.completed(), 40_000);
    assert_eq!(counters.network(), 40_000);
}
