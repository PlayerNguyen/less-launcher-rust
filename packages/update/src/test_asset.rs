use super::*;
use crate::version::Version;

fn sample_release(tag: &str, assets: &[&str]) -> Release {
    Release {
        tag: tag.to_string(),
        version: Version::parse(tag).unwrap(),
        name: String::new(),
        body: String::new(),
        published_at: None,
        prerelease: false,
        draft: false,
        assets: assets
            .iter()
            .map(|name| ReleaseAsset {
                name: (*name).to_string(),
                download_url: format!("https://example.test/{name}"),
                size: 10,
            })
            .collect(),
    }
}

#[test]
fn names_assets_for_windows_and_macos() {
    assert_eq!(
        UpdateTarget::WindowsX64.asset_name("v0.2.0"),
        "less-launcher-v0.2.0-windows-x64.zip"
    );
    assert_eq!(
        UpdateTarget::MacOsUniversal.asset_name("v0.2.0"),
        "less-launcher-v0.2.0-macos-universal.zip"
    );
    assert_eq!(
        UpdateTarget::WindowsX64.archive_suffix(),
        WINDOWS_X64_SUFFIX
    );
    assert_eq!(
        UpdateTarget::MacOsUniversal.archive_suffix(),
        MACOS_UNIVERSAL_SUFFIX
    );
}

#[test]
fn selects_expected_asset_or_reports_missing_name() {
    let release = sample_release(
        "v0.2.0",
        &[
            "less-launcher-v0.2.0-windows-x64.zip",
            CHECKSUMS_ASSET,
            RELEASE_NOTES_ASSET,
        ],
    );
    let windows = select_asset(&release, UpdateTarget::WindowsX64).unwrap();
    assert_eq!(windows.name, "less-launcher-v0.2.0-windows-x64.zip");
    let notes = select_named_asset(&release, RELEASE_NOTES_ASSET).unwrap();
    assert_eq!(notes.name, "release-notes.json");

    let error = select_asset(&release, UpdateTarget::MacOsUniversal)
        .unwrap_err()
        .to_string();
    assert!(error.contains("less-launcher-v0.2.0-macos-universal.zip"));
    assert!(select_named_asset(&release, CHECKSUMS_ASSET).is_ok());
    assert!(select_named_asset(&release, "missing.txt").is_err());
}

#[test]
fn rejects_unsafe_asset_names() {
    for name in [
        "less-launcher-v0.2.0-windows-x64.zip",
        "SHA256SUMS.txt",
        "a_b-1.2",
    ] {
        assert!(is_safe_asset_name(name), "{name} should be safe");
    }
    for name in [
        "",
        ".",
        "..",
        "../evil.zip",
        "dir/file.zip",
        "dir\\file.zip",
        "a b.zip",
    ] {
        assert!(!is_safe_asset_name(name), "{name:?} should be rejected");
    }
}

#[test]
fn resolves_current_target_for_supported_platforms() {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    assert_eq!(UpdateTarget::current().unwrap(), UpdateTarget::WindowsX64);
    #[cfg(all(
        target_os = "macos",
        any(target_arch = "aarch64", target_arch = "x86_64")
    ))]
    assert_eq!(
        UpdateTarget::current().unwrap(),
        UpdateTarget::MacOsUniversal
    );
    #[cfg(not(any(
        all(target_os = "windows", target_arch = "x86_64"),
        all(
            target_os = "macos",
            any(target_arch = "aarch64", target_arch = "x86_64")
        )
    )))]
    assert!(UpdateTarget::current().is_err());
}
