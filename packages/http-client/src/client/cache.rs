use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

use less_hasher::{HashAlgorithm, digest};

use super::cache_meta::CachedText;

const MAX_MEMORY_ENTRIES: usize = 512;
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
static MEMORY: LazyLock<Mutex<HashMap<String, CachedText>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Text response cache backed by process memory or a persistent directory.
#[derive(Clone, Debug)]
pub(super) struct ResponseCache {
    dir: Option<PathBuf>,
}

impl ResponseCache {
    /// Creates a response cache using memory or the provided disk directory.
    /// # Arguments
    /// * `dir` - Optional persistent cache directory.
    /// # Returns
    /// A configured `ResponseCache`.
    /// # Examples
    /// ```rust,ignore
    /// let cache = ResponseCache::new(Some(dir));
    /// ```
    pub(super) fn new(dir: Option<PathBuf>) -> Self {
        Self { dir }
    }

    /// Builds the stable cache key for a URL and request headers.
    /// # Arguments
    /// * `url` - Request URL.
    /// * `headers` - Request header pairs included in the key.
    /// # Returns
    /// A lowercase SHA-256 hex digest identifying the cached response.
    /// # Examples
    /// ```rust,ignore
    /// let key = cache.key_for(url, headers);
    /// ```
    pub(super) fn key_for(&self, url: &str, headers: &[(&str, &str)]) -> String {
        let mut input = String::from(url);
        for (name, value) in headers {
            input.push('\n');
            input.push_str(name);
            input.push(':');
            input.push_str(value);
        }
        digest(HashAlgorithm::Sha256, input.as_bytes())
    }

    /// Loads a cached text entry from memory or disk.
    /// # Arguments
    /// * `key` - Cache key produced by [`Self::key_for`].
    /// # Returns
    /// The cached entry, or `None` on a miss or unreadable entry.
    /// # Examples
    /// ```rust,ignore
    /// let entry = cache.load(&key);
    /// ```
    pub(super) fn load(&self, key: &str) -> Option<CachedText> {
        if let Some(dir) = &self.dir {
            let bytes = fs::read(entry_path(dir, key)).ok()?;
            serde_json::from_slice(&bytes).ok()
        } else {
            let map = MEMORY.lock().unwrap_or_else(|err| err.into_inner());
            map.get(key).cloned()
        }
    }

    /// Stores a cached text entry in memory or atomically on disk.
    /// # Arguments
    /// * `key` - Cache key produced by [`Self::key_for`].
    /// * `entry` - Cached response text and validation metadata.
    /// # Returns
    /// Nothing; write failures are ignored to keep caching best-effort.
    /// # Examples
    /// ```rust,ignore
    /// cache.store(&key, &entry);
    /// ```
    pub(super) fn store(&self, key: &str, entry: &CachedText) {
        if let Some(dir) = &self.dir {
            write_disk_entry(dir, key, entry);
            return;
        }
        let mut map = MEMORY.lock().unwrap_or_else(|err| err.into_inner());
        if map.len() >= MAX_MEMORY_ENTRIES && !map.contains_key(key) {
            map.clear();
        }
        map.insert(key.to_string(), entry.clone());
    }
}

/// Persists a cache entry to disk using a temporary sibling file and rename.
/// # Arguments
/// * `dir` - Cache root directory.
/// * `key` - Cache key used to derive the sharded file path.
/// * `entry` - Cached entry to serialize.
/// # Returns
/// Nothing; errors are ignored so caching never breaks requests.
/// # Examples
/// ```rust,ignore
/// write_disk_entry(dir, &key, &entry);
/// ```
fn write_disk_entry(dir: &Path, key: &str, entry: &CachedText) {
    let Ok(bytes) = serde_json::to_vec(entry) else {
        return;
    };
    let path = entry_path(dir, key);
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return;
        }
    }
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("tmp-{}-{seq}", std::process::id()));
    if fs::write(&tmp, bytes).is_ok() && fs::rename(&tmp, &path).is_err() {
        let _ = fs::remove_file(&tmp);
    }
}

/// Builds the sharded cache file path for a key.
/// # Arguments
/// * `dir` - Cache root directory.
/// * `key` - Cache key hex digest.
/// # Returns
/// A path under a two-character bucket subdirectory.
/// # Examples
/// ```rust,ignore
/// let path = entry_path(dir, &key);
/// ```
fn entry_path(dir: &Path, key: &str) -> PathBuf {
    let bucket = key.get(..2).unwrap_or("00");
    let rest = key.get(2..).unwrap_or(key);
    dir.join(bucket).join(format!("{rest}.json"))
}
