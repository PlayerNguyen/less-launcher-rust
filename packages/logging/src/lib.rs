//! Persistent file logging with area-scoped log handles.
//!
//! Create a [`LogFactory`] for the log file, then build one handle per area:
//!
//! ```
//! use less_logging::LogFactory;
//!
//! # let dir = std::env::temp_dir().join(format!("less-logging-doc-{}", std::process::id()));
//! # std::fs::create_dir_all(&dir).unwrap();
//! let factory = LogFactory::new(dir.join("client.log")).unwrap();
//! let game_log = factory.create("[Game]");
//! game_log.info("client started");
//! # let _ = std::fs::remove_dir_all(&dir);
//! ```

mod log;

pub use log::{Log, LogFactory};
