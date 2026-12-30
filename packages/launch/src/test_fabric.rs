use super::*;

#[test]
fn rejects_unsafe_version_tokens_before_network_calls() {
    let client = HttpClient::new();
    let platform = Platform::linux();
    let err = resolve_fabric_version(
        &client,
        "https://example.invalid/manifest.json",
        "https://example.invalid",
        "../1.21.4",
        None,
        &platform,
    )
    .unwrap_err();
    assert!(err.to_string().contains("invalid Minecraft version"));

    let err = resolve_fabric_version(
        &client,
        "https://example.invalid/manifest.json",
        "https://example.invalid",
        "1.21.4",
        Some("../0.1"),
        &platform,
    )
    .unwrap_err();
    assert!(err.to_string().contains("invalid Fabric Loader version"));
}
