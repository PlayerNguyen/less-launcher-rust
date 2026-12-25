/// Minimum interval between emitted progress events (~8 Hz).
pub const PROGRESS_EVENT_INTERVAL_SECS: f64 = 0.125;

/// Throttles progress events to the configured interval while allowing forced events.
#[derive(Clone, Debug)]
pub struct EventThrottle {
    interval_secs: f64,
    last_emit: Option<f64>,
}

impl Default for EventThrottle {
    fn default() -> Self {
        Self::new(PROGRESS_EVENT_INTERVAL_SECS)
    }
}

impl EventThrottle {
    pub fn new(interval_secs: f64) -> Self {
        EventThrottle {
            interval_secs: interval_secs.max(0.0),
            last_emit: None,
        }
    }

    pub fn should_emit(&mut self, now: f64, force: bool) -> bool {
        if force {
            self.last_emit = Some(now);
            return true;
        }
        match self.last_emit {
            None => {
                self.last_emit = Some(now);
                true
            }
            Some(last) if now - last >= self.interval_secs => {
                self.last_emit = Some(now);
                true
            }
            _ => false,
        }
    }
}
