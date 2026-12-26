use std::collections::HashMap;
use std::fs;
use std::sync::atomic::AtomicBool;

use less_hasher::sha256_bytes;
use less_http_client::HttpClient;

use super::*;
use crate::test_support::{MockRoute, MockServer, TempDir};

const PAYLOAD: &[u8] = b"less-launcher-update-payload-0123456789";

fn asset_for(server: &MockServer, name: &str, size: u64) -> ReleaseAsset {
    ReleaseAsset {
        name: name.to_string(),
        download_url: format!("{}/asset.zip", server.base_url()),
        size,
    }
}

fn server_with_payload() -> MockServer {
    MockServer::start(|_| {
        let mut routes = HashMap::new();
        routes.insert("/asset.zip".to_string(), MockRoute::ok(PAYLOAD.to_vec()));
        routes
    })
}

#[test]
fn downloads_verifies_and_reports_progress() {
    let server = server_with_payload();
    let dir = TempDir::new("less-update-download");
    let asset = asset_for(
        &server,
        "less-launcher-v0.2.0-windows-x64.zip",
        PAYLOAD.len() as u64,
    );
    let digest = sha256_bytes(PAYLOAD);
    let mut progress = Vec::new();
    let path = download_asset(
        &HttpClient::new(),
        &asset,
        dir.path(),
        Some(&digest),
        None,
        |written, total| progress.push((written, total)),
    )
    .unwrap();
    assert_eq!(path, dir.path().join(&asset.name));
    assert_eq!(fs::read(&path).unwrap(), PAYLOAD);
    assert_eq!(progress.first(), Some(&(0, Some(PAYLOAD.len() as u64))));
    assert_eq!(
        progress.last(),
        Some(&(PAYLOAD.len() as u64, Some(PAYLOAD.len() as u64)))
    );
    assert!(progress.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    assert!(!dir.path().join(format!("{}.part", asset.name)).exists());
    verify_file_sha256(&path, &digest).unwrap();
}

#[test]
fn rejects_bad_checksum_and_cleans_up_partial_file() {
    let server = server_with_payload();
    let dir = TempDir::new("less-update-bad-sha");
    let asset = asset_for(&server, "archive.zip", PAYLOAD.len() as u64);
    let wrong = "0".repeat(64);
    let error = download_asset(
        &HttpClient::new(),
        &asset,
        dir.path(),
        Some(&wrong),
        None,
        |_, _| {},
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("SHA-256 mismatch"));
    assert!(!dir.path().join(&asset.name).exists());
    assert!(!dir.path().join("archive.zip.part").exists());
}

#[test]
fn checks_cancellation_size_and_name_validation() {
    let server = server_with_payload();
    let dir = TempDir::new("less-update-download-errors");
    let client = HttpClient::new();

    let cancelled = AtomicBool::new(true);
    let asset = asset_for(&server, "archive.zip", PAYLOAD.len() as u64);
    let error = download_asset(
        &client,
        &asset,
        dir.path(),
        None,
        Some(&cancelled),
        |_, _| {},
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("cancelled"));
    assert!(!dir.path().join("archive.zip").exists());

    let wrong_size = asset_for(&server, "archive.zip", PAYLOAD.len() as u64 + 10);
    let error = download_asset(&client, &wrong_size, dir.path(), None, None, |_, _| {})
        .unwrap_err()
        .to_string();
    assert!(error.contains("content length mismatch"));

    let unsafe_asset = ReleaseAsset {
        name: "../escape.zip".to_string(),
        download_url: asset.download_url.clone(),
        size: 0,
    };
    let error = download_asset(&client, &unsafe_asset, dir.path(), None, None, |_, _| {})
        .unwrap_err()
        .to_string();
    assert!(error.contains("unsafe asset name"));
}

#[test]
fn reports_http_errors_without_leaving_files() {
    let server = MockServer::start(|_| HashMap::new());
    let dir = TempDir::new("less-update-http-error");
    let asset = asset_for(&server, "archive.zip", 10);
    let error = download_asset(
        &HttpClient::new(),
        &asset,
        dir.path(),
        None,
        None,
        |_, _| {},
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("404"), "unexpected error: {error}");
    assert!(!dir.path().join("archive.zip").exists());
    assert!(!dir.path().join("archive.zip.part").exists());
}

#[test]
fn verify_file_sha256_reports_mismatch() {
    let dir = TempDir::new("less-update-verify");
    let path = dir.path().join("file.bin");
    fs::write(&path, PAYLOAD).unwrap();
    let error = verify_file_sha256(&path, &"f".repeat(64))
        .unwrap_err()
        .to_string();
    assert!(error.contains("SHA-256 mismatch"));
}
