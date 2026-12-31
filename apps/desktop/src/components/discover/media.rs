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

pub(super) fn icon_image(s: &LessState, url: &str) -> Option<Image> {
    image(s, url, ICON_PT)
}

pub(super) fn cover_image(s: &LessState, url: &str) -> Option<Image> {
    image(s, url, COVER_PT)
}

fn image(s: &LessState, url: &str, size_pt: f32) -> Option<Image> {
    let cache: &ImageCache = s.image_cache.as_ref()?;
    let key = image_key(url);
    let owned = url.to_string();
    Some(cache.fetch_keyed_scaled(key, size_pt, IMAGE_SCALE, move |max_bytes| {
        fetch_bytes(&owned, max_bytes.min(MAX_IMAGE_BYTES))
    }))
}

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

fn image_key(url: &str) -> ImageId {
    let digest = less_hasher::digest(less_hasher::HashAlgorithm::Sha256, url.as_bytes());
    let mut key = [0u8; 32];
    for (index, slot) in key.iter_mut().enumerate() {
        let start = index * 2;
        *slot = u8::from_str_radix(&digest[start..start + 2], 16).unwrap_or(0);
    }
    key
}
