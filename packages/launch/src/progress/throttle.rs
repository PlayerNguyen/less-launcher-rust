/// Minimum interval between emitted progress events (~8 Hz).
pub const PROGRESS_EVENT_INTERVAL_SECS: f64 = 0.125;

/// Throttles progress events to the configured interval while allowing forced events.
#[derive(Clone, Debug)]
pub struct EventThrottle {
    interval_secs: f64,
    last_emit: Option<f64>,
}

impl Default for EventThrottle {
    /// Creates a throttle using [`PROGRESS_EVENT_INTERVAL_SECS`].
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An `EventThrottle` configured with the default interval.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let throttle = EventThrottle::default();
    /// ```
    fn default() -> Self {
        Self::new(PROGRESS_EVENT_INTERVAL_SECS)
    }
}

impl EventThrottle {
    /// Creates a throttle with the given interval, clamped to zero or greater.
    ///
    /// # Arguments
    ///
    /// * `interval_secs` - Minimum seconds between non-forced events.
    ///
    /// # Returns
    ///
    /// An `EventThrottle` with no previous emission time.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let throttle = EventThrottle::new(0.125);
    /// ```
    pub fn new(interval_secs: f64) -> Self {
        EventThrottle {
            interval_secs: interval_secs.max(0.0),
            last_emit: None,
        }
    }

    /// Decides whether an event may be emitted at `now`, updating the last emission time.
    ///
    /// # Arguments
    ///
    /// * `now` - Current timestamp in seconds.
    /// * `force` - When `true`, bypass the interval check and always emit.
    ///
    /// # Returns
    ///
    /// `true` if the event should be emitted, otherwise `false`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if throttle.should_emit(now, false) {
    ///     reporter.emit(false);
    /// }
    /// ```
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
