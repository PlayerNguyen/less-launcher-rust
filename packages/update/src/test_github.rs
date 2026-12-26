use std::collections::HashMap;

use less_hasher::sha256_bytes;
use serde_json::json;

use super::*;
use crate::asset::{UpdateTarget, select_asset};
use crate::checksum::is_sha256_hex;
use crate::test_support::{MockRoute, MockServer};

const WINDOWS_ASSET: &str = "less-launcher-v0.2.0-windows-x64.zip";

fn releases_server() -> MockServer {
    MockServer::start(|base| {
        let releases = json!([
            {
                "tag_name": "v0.4.0-rc.1",
                "name": "RC",
                "prerelease": true,
                "draft": false,
                "assets": []
            },
            {
                "tag_name": "v0.3.0",
                "name": "Draft",
                "prerelease": false,
                "draft": true,
                "assets": []
            },
            {
                "tag_name": "v0.2.0",
                "name": "Release 0.2.0",
                "body": "Notes",
                "published_at": "2026-12-26T00:00:00Z",
                "prerelease": false,
                "draft": false,
                "assets": [
                    {
                        "name": WINDOWS_ASSET,
                        "browser_download_url": format!("{base}/download/{WINDOWS_ASSET}"),
                        "size": 1234
                    },
                    {
                        "name": "release-notes.json",
                        "browser_download_url": format!("{base}/download/release-notes.json"),
                        "size": 100
                    },
                    {
                        "name": "SHA256SUMS.txt",
                        "browser_download_url": format!("{base}/download/SHA256SUMS.txt"),
                        "size": 100
                    }
                ]
            },
            { "tag_name": "nightly", "draft": false, "prerelease": false, "assets": [] },
            { "tag_name": "v0.1.0", "name": "Old", "draft": false, "prerelease": false, "assets": [] }
        ])
        .to_string();
        let digest = sha256_bytes(WINDOWS_ASSET.as_bytes());
        let notes = json!({
            "version": "0.2.0",
            "areas": [{ "title": "Launcher Updates", "items": ["Check for updates"] }]
        })
        .to_string();
        let mut routes = HashMap::new();
        routes.insert(
            "/repos/acme/launcher/releases?per_page=100".to_string(),
            MockRoute::ok(releases.into_bytes()),
        );
        routes.insert(
            format!("/download/{WINDOWS_ASSET}"),
            MockRoute::ok(WINDOWS_ASSET.as_bytes().to_vec()),
        );
        routes.insert(
            "/download/SHA256SUMS.txt".to_string(),
            MockRoute::ok(format!("{digest}  {WINDOWS_ASSET}\n").into_bytes()),
        );
        routes.insert(
            "/download/release-notes.json".to_string(),
            MockRoute::ok(notes.into_bytes()),
        );
        routes
    })
}

#[test]
fn fetches_releases_and_skips_invalid_tags() {
    let server = releases_server();
    let client = GitHubReleases::with_base_url("acme/launcher", server.base_url());
    let releases = client.fetch_releases().unwrap();
    assert_eq!(releases.len(), 4);
    assert!(releases.iter().all(|release| release.tag != "nightly"));
    let stable = releases
        .iter()
        .find(|release| release.tag == "v0.2.0")
        .unwrap();
    assert_eq!(stable.name, "Release 0.2.0");
    assert_eq!(stable.body, "Notes");
    assert_eq!(stable.version.to_string(), "0.2.0");
    assert_eq!(stable.assets.len(), 3);
    assert_eq!(stable.assets[0].size, 1234);

    let request = server.requests().into_iter().next().unwrap().to_lowercase();
    assert!(request.contains("user-agent: less-launcher-updater"));
    assert!(request.contains("accept: application/vnd.github+json"));
}

#[test]
fn picks_latest_stable_release() {
    let server = releases_server();
    let client = GitHubReleases::with_base_url("acme/launcher", server.base_url());
    let latest = client.latest_stable().unwrap().unwrap();
    assert_eq!(latest.tag, "v0.2.0");
}

#[test]
fn fetches_release_notes_and_checksum_assets() {
    let server = releases_server();
    let client = GitHubReleases::with_base_url("acme/launcher", server.base_url());
    let release = client.latest_stable().unwrap().unwrap();

    let notes = client.fetch_release_notes(&release).unwrap();
    assert_eq!(notes.version, "0.2.0");
    assert_eq!(notes.areas[0].title, "Launcher Updates");

    let digest = client.fetch_checksum(&release, WINDOWS_ASSET).unwrap();
    assert_eq!(digest, sha256_bytes(WINDOWS_ASSET.as_bytes()));
}

#[test]
fn reports_api_errors() {
    let server = MockServer::start(|_| HashMap::new());
    let client = GitHubReleases::with_base_url("acme/launcher", server.base_url());
    let error = client.fetch_releases().unwrap_err().to_string();
    assert!(error.contains("HTTP 404"));
}

#[test]
#[ignore = "hits the live GitHub Releases API; run after publishing a v* tag"]
fn live_github_release_smoke() {
    let mut client = GitHubReleases::new(DEFAULT_REPO);
    if let Ok(token) = std::env::var("GITHUB_TOKEN").or_else(|_| std::env::var("GH_TOKEN")) {
        client = client.with_token(token);
    }
    let releases = client.fetch_releases().unwrap();
    let release = releases
        .iter()
        .find(|release| release.asset(RELEASE_NOTES_ASSET).is_some())
        .expect("no published release with release-notes.json yet");
    let notes = client.fetch_release_notes(release).unwrap();
    assert!(!notes.version.is_empty());
    assert!(notes.validate().is_ok());
    let asset = select_asset(release, UpdateTarget::WindowsX64).unwrap();
    let checksum = client.fetch_checksum(release, &asset.name).unwrap();
    assert!(is_sha256_hex(&checksum));
}
