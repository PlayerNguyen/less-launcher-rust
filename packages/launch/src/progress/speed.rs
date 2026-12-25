use std::collections::VecDeque;

/// Sliding window used for speed calculation (seconds).
pub const SPEED_WINDOW_SECS: f64 = 3.0;

/// Sliding-window bandwidth estimator based on cumulative network byte counts.
#[derive(Clone, Debug)]
pub struct SpeedWindow {
    window_secs: f64,
    samples: VecDeque<(f64, u64)>,
    cumulative: u64,
}

impl Default for SpeedWindow {
    fn default() -> Self {
        Self::new(SPEED_WINDOW_SECS)
    }
}

impl SpeedWindow {
    pub fn new(window_secs: f64) -> Self {
        SpeedWindow {
            window_secs: window_secs.max(0.1),
            samples: VecDeque::new(),
            cumulative: 0,
        }
    }

    /// Records `delta` network bytes transferred at timestamp `now` (seconds).
    pub fn record(&mut self, now: f64, delta: u64) {
        if delta == 0 {
            return;
        }
        if self.samples.is_empty() {
            // Baseline at the first transfer so speed has an elapsed-time denominator.
            self.samples.push_back((now, 0));
        }
        self.cumulative = self.cumulative.saturating_add(delta);
        self.samples.push_back((now, self.cumulative));
        self.prune(now);
    }

    fn prune(&mut self, now: f64) {
        let cutoff = now - self.window_secs;
        while self.samples.len() >= 2 && self.samples[1].0 <= cutoff {
            self.samples.pop_front();
        }
    }

    /// Bytes per second over the sliding window ending at `now`.
    ///
    /// Returns `None` when no traffic has been recorded or the window has no elapsed time.
    pub fn speed(&mut self, now: f64) -> Option<f64> {
        self.prune(now);
        let (baseline_time, baseline_bytes) = *self.samples.front()?;
        let elapsed = now - baseline_time;
        if elapsed <= 0.0 {
            return None;
        }
        let bytes = self.cumulative.saturating_sub(baseline_bytes);
        Some(bytes as f64 / elapsed)
    }

    pub fn cumulative(&self) -> u64 {
        self.cumulative
    }
}

#[cfg(test)]
#[path = "test_speed.rs"]
mod tests;
