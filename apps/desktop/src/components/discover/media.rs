//! Cached image loading for Discovery covers, icons and demo assets.

mod demo;

use std::io::Read;
use std::sync::{Arc, LazyLock};

use less_http_client::HttpClient;
use rune::{Image, ImageCache, ImageError, ImageId};

use crate::state::LessState;

const IMAGE_SCALE: f32 = 2.0;
const ICON_PT: f32 = 44.0;
const COVER_PT: f32 = 280.0;
const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
static HTTP: LazyLock<HttpClient> = LazyLock::new(HttpClient::new);

/// Requests or returns the cached icon image for a URL.
/// # Arguments
/// * `s` - Current launcher state.
/// * `rl` - Input value.
/// # Returns
/// A cached `Image` handle, or `None` when no image cache exists.
/// # Examples
/// ```rust,ignore
/// let _ = icon_image(s, rl);
/// ```
pub(super) fn icon_image(s: &LessState, url: &str) -> Option<Image> {
    image(s, url, ICON_PT)
}

/// Requests or returns the cached cover image for a URL.
/// # Arguments
/// * `s` - Current launcher state.
/// * `rl` - Input value.
/// # Returns
/// A cached `Image` handle, or `None` when no image cache exists.
/// # Examples
/// ```rust,ignore
/// let _ = cover_image(s, rl);
/// ```
pub(super) fn cover_image(s: &LessState, url: &str) -> Option<Image> {
    image(s, url, COVER_PT)
}

/// Returns a cached image handle for a URL and target size.
/// # Arguments
/// * `s` - Current launcher state.
/// * `rl` - Input value.
/// * `size_pt` - Input value.
/// # Returns
/// A handle that decodes asynchronously and updates in place.
/// # Examples
/// ```rust,ignore
/// let _ = image(s, rl, size_pt);
/// ```
fn image(s: &LessState, url: &str, size_pt: f32) -> Option<Image> {
    let cache: &ImageCache = s.image_cache.as_ref()?;
    let key = image_key(url);
    let owned = url.to_string();
    Some(cache.fetch_keyed_scaled(key, size_pt, IMAGE_SCALE, move |max_bytes| {
        fetch_bytes(&owned, max_bytes.min(MAX_IMAGE_BYTES))
    }))
}

/// Fetches or generates image bytes for a URL within a size limit.
/// # Arguments
/// * `rl` - Input value.
/// * `ax_bytes` - Input value.
/// # Returns
/// An `Arc` byte buffer ready for the image decoder.
/// # Examples
/// ```rust,ignore
/// let _ = fetch_bytes(rl, ax_bytes);
/// ```
fn fetch_bytes(url: &str, max_bytes: usize) -> Result<Arc<[u8]>, ImageError> {
    if let Some(svg) = demo::svg_for(url) {
        if svg.len() > max_bytes {
            return Err(ImageError(format!("{url}: image too large")));
        }
        return Ok(Arc::from(svg.into_bytes()));
    }
    let mut response = HTTP
        .get_download(url)
        .map_err(|error| ImageError(error.to_string()))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(ImageError(format!("{url}: HTTP {status}")));
    }
    let mut reader = response.body_mut().as_reader();
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 32 * 1024];
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| ImageError(format!("{url}: {error}")))?;
        if read == 0 {
            break;
        }
        if bytes.len() + read > max_bytes {
            return Err(ImageError(format!("{url}: image exceeds {max_bytes} bytes")));
        }
        bytes.extend_from_slice(&buffer[..read]);
    }
    Ok(Arc::from(bytes))
}

/// Computes the cache key for an image URL.
/// # Arguments
/// * `rl` - Input value.
/// # Returns
/// A deterministic 32-byte image identifier.
/// # Examples
/// ```rust,ignore
/// let _ = image_key(rl);
/// ```
fn image_key(url: &str) -> ImageId {
    let digest = less_hasher::digest(less_hasher::HashAlgorithm::Sha256, url.as_bytes());
    let mut key = [0u8; 32];
    for (index, slot) in key.iter_mut().enumerate() {
        let start = index * 2;
        *slot = u8::from_str_radix(&digest[start..start + 2], 16).unwrap_or(0);
    }
    key
}
