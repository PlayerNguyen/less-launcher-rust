//! Safe extraction of native library jars into a per-instance natives directory.
//!
//! Extraction stages under `<root>/cache/tmp`, rejects zip-slip/traversal entries, honours
//! `extract.exclude` prefixes and swaps the staged directory into place atomically.

mod archive;
mod entries;
mod extract;
mod path;

pub use archive::{NativeArchive, native_archives};
pub use entries::extract_archive;
pub use extract::extract_natives;
pub use path::validate_entry_path;
