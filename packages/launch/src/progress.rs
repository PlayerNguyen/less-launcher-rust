//! Download progress counters, sliding-window speed and event throttling.
//!
//! Counters use atomics updated per downloaded chunk. Network speed is computed over a sliding
//! 3 second window, and progress events are throttled to ~8 Hz.

mod counters;
mod speed;
mod throttle;
mod tracker;

pub use counters::ByteCounters;
pub use speed::{SPEED_WINDOW_SECS, SpeedWindow};
pub use throttle::{EventThrottle, PROGRESS_EVENT_INTERVAL_SECS};
pub use tracker::{ProgressTracker, unique_order};
