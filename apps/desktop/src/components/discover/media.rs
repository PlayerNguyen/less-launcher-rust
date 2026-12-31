//! Cached image loading for Discovery covers, icons and demo assets.

mod demo;
mod fetch;

use rune::{Image, ImageCache, ImageId};

use crate::state::LessState;

const IMAGE_SCALE: f32 = 2.0;
const ICON_PT: f32 = 44.0;
const COVER_PT: f32 = 280.0;
const GALLERY_PT: f32 = 720.0;
const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;

/// Requests or returns the cached icon image for a URL.
/// # Arguments
/// * `s` - Current launcher state.
/// * `url` - Image URL to load.
/// # Returns
/// A cached `Image` handle, or `None` when no image cache exists.
/// # Examples
/// ```rust,ignore
/// let _ = icon_image(s, url);
/// ```
pub(super) fn icon_image(s: &LessState, url: &str) -> Option<Image> {
    image(s, url, ICON_PT)
}

/// Requests or returns the cached cover image for a URL.
/// # Arguments
/// * `s` - Current launcher state.
/// * `url` - Image URL to load.
/// # Returns
/// A cached `Image` handle, or `None` when no image cache exists.
/// # Examples
/// ```rust,ignore
/// let _ = cover_image(s, url);
/// ```
pub(super) fn cover_image(s: &LessState, url: &str) -> Option<Image> {
    image(s, url, COVER_PT)
}

/// Requests or returns the high-resolution cached gallery image for a URL.
/// # Arguments
/// * `s` - Current launcher state.
/// * `url` - Image URL to load.
/// # Returns
/// A cached `Image` handle, or `None` when no image cache exists.
/// # Examples
/// ```rust,ignore
/// let _ = gallery_image(s, url);
/// ```
pub(super) fn gallery_image(s: &LessState, url: &str) -> Option<Image> {
    image(s, url, GALLERY_PT)
}

/// Returns a cached image handle for a URL and target size.
/// # Arguments
/// * `s` - Current launcher state.
/// * `url` - Image URL to load.
/// * `size_pt` - Target size in points.
/// # Returns
/// A handle that decodes asynchronously and updates in place.
/// # Examples
/// ```rust,ignore
/// let _ = image(s, url, size_pt);
/// ```
fn image(s: &LessState, url: &str, size_pt: f32) -> Option<Image> {
    let cache: &ImageCache = s.image_cache.as_ref()?;
    let key = image_key(url);
    let owned = url.to_string();
    Some(cache.fetch_persistent_scaled(
        key,
        size_pt,
        IMAGE_SCALE,
        move |request| fetch::bytes(&owned, request, MAX_IMAGE_BYTES),
    ))
}

/// Computes the cache key for an image URL.
/// # Arguments
/// * `url` - Image URL to hash.
/// # Returns
/// A deterministic 32-byte image identifier.
/// # Examples
/// ```rust,ignore
/// let _ = image_key(url);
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
