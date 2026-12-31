//! Percent-encoding helpers for Modrinth query parameters.

/// Percent-encodes one URL query parameter value.
/// # Arguments
/// * `value` - Value selected by the user.
/// # Returns
/// An encoded query component suitable for URL interpolation.
/// # Examples
/// ```rust,ignore
/// let _ = encode_component(value);
/// ```
pub(super) fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            other => {
                const HEX: &[u8; 16] = b"0123456789ABCDEF";
                out.push('%');
                out.push(HEX[(other >> 4) as usize] as char);
                out.push(HEX[(other & 0x0f) as usize] as char);
            }
        }
    }
    out
}
