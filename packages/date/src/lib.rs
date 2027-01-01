#![warn(missing_docs)]

//! Lightweight relative date helpers for Less Launcher.

mod format;
mod parse;
mod relative;

pub use format::{format_unix, now_iso};
pub use parse::parse_unix;
pub use relative::{
    RelativeTime, RelativeUnit, now_unix, relative_now, relative_seconds, relative_since,
};

#[cfg(test)]
#[path = "test_lib.rs"]
mod test_lib;
