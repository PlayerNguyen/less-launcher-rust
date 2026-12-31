//! Network fetch adapter for persistent image caching.

use std::sync::{Arc, LazyLock};

use less_http_client::HttpClient;
use rune::ImageError;
use rune::image::{ConditionalRequest, FetchResponse};

use super::demo;

static HTTP: LazyLock<HttpClient> = LazyLock::new(HttpClient::new);

/// Fetches image bytes or a 304 revalidation result for the persistent image cache.
/// # Arguments
/// * `url` - Image URL to fetch.
/// * `request` - Conditional request metadata with validators and size cap.
/// * `max_bytes` - Maximum encoded image byte size.
/// # Returns
/// A fresh payload, a not-modified response, or an image fetch error.
/// # Examples
/// ```rust,ignore
/// let response = bytes(url, request, max_bytes)?;
/// ```
pub(super) fn bytes(
    url: &str,
    request: ConditionalRequest,
    max_bytes: usize,
) -> Result<FetchResponse, ImageError> {
    if let Some(svg) = demo::svg_for(url) {
        if svg.len() > max_bytes {
            return Err(ImageError(format!("{url}: image too large")));
        }
        return Ok(FetchResponse::Fresh {
            bytes: Arc::from(svg.into_bytes()),
            etag: None,
            last_modified: None,
            cache_control: None,
            content_type: Some("image/svg+xml".into()),
        });
    }
    let response = HTTP
        .get_conditional(
            url,
            request.etag.as_deref(),
            request.last_modified.as_deref(),
            max_bytes.min(request.max_bytes),
        )
        .map_err(|err| ImageError(err.to_string()))?;
    match response.status {
        304 => Ok(FetchResponse::NotModified {
            etag: response.etag,
            last_modified: response.last_modified,
            cache_control: response.cache_control,
        }),
        status if (200..300).contains(&status) => Ok(FetchResponse::Fresh {
            bytes: Arc::from(response.body),
            etag: response.etag,
            last_modified: response.last_modified,
            cache_control: response.cache_control,
            content_type: response.content_type,
        }),
        status => Err(ImageError(format!("{url}: HTTP {status}"))),
    }
}
