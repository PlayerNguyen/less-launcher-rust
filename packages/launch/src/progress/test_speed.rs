use super::*;

#[test]
fn speed_uses_sliding_window_not_average_since_start() {
    let mut speed = SpeedWindow::new(2.0);
    // 100 bytes/s for the first second, then 1 byte/s for 10 seconds.
    speed.record(0.0, 100);
    speed.record(1.0, 100);
    for step in 2..=12 {
        speed.record(step as f64, 1);
    }
    // At t=12 only ~the last 2 seconds matter: ~1-2 bytes/s, not 200/12≈16.7.
    let rate = speed.speed(12.0).unwrap();
    assert!(rate <= 2.5, "sliding window speed was {rate}");
    assert!(rate >= 0.9, "sliding window speed was {rate}");
}
