use std::fs;
use std::time::{Duration, Instant};

use less_core::seed_instances;

use crate::{
    LaunchAuth, LaunchEndpoints, LaunchPhase, LaunchRequest, LaunchSession,
};

fn temp_root(prefix: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn legacy_simulation_still_progresses_through_four_steps() {
    let inst = seed_instances().remove(0);
    let mut session = LaunchSession::new();
    let first = session.begin(10.0, &inst).expect("first step fires immediately");
    assert_eq!(first.phase, LaunchPhase::Preparing);
    assert_eq!(session.progress(), 25);
    assert!(session.poll(10.5).is_empty());
    let updates = session.poll(10.9);
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].phase, LaunchPhase::Resources);
    let updates = session.poll(12.8);
    assert_eq!(updates.len(), 2);
    assert_eq!(updates[1].phase, LaunchPhase::Running);
    assert_eq!(session.progress(), 100);
}

#[test]
fn stop_returns_to_idle_immediately() {
    let inst = seed_instances().remove(0);
    let mut session = LaunchSession::new();
    session.begin(0.0, &inst);
    assert!(session.stop().is_some());
    assert_eq!(session.phase(), LaunchPhase::Idle);
    assert!(session.stop().is_none());
}

#[test]
fn real_begin_returns_immediately_and_poll_is_non_blocking() {
    let root = temp_root("less-launch-session-nonblocking");
    let mut inst = seed_instances().remove(0);
    inst.version = "1.21.4".into();
    // Unroutable local port: the worker would block on network if the UI thread did I/O.
    let mut endpoints = LaunchEndpoints::default();
    endpoints.manifest_url = "http://127.0.0.1:9/never".into();
    let request = LaunchRequest::new(inst, LaunchAuth::offline("Steve", "uuid"))
        .with_data_root(&root)
        .with_endpoints(endpoints);
    let mut session = LaunchSession::new();
    let started = Instant::now();
    let update = session.begin_request(0.0, request).unwrap();
    assert_eq!(update.phase, LaunchPhase::Preparing);
    assert!(
        started.elapsed() < Duration::from_millis(150),
        "begin_request blocked the caller"
    );
    let started = Instant::now();
    let _ = session.poll(0.0);
    assert!(
        started.elapsed() < Duration::from_millis(100),
        "poll blocked the caller"
    );
    assert!(session.stop().is_some());
    assert_eq!(session.phase(), LaunchPhase::Idle);
    let _ = fs::remove_dir_all(&root);
}
