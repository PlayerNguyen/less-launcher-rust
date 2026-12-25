use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use less_core::seed_instances;
use less_http_client::HttpClient;
use less_paths::AppPaths;

use crate::runtime::links::resolve_link_target;
use crate::runtime::selection::{
    component_for_major, runtime_platform_candidates, select_runtime_product,
};
use crate::runtime::types::{RuntimeManifestRef, RuntimeProduct, RuntimeVersion};
use crate::runtime::resolve_java_runtime;
use crate::model::{LaunchPhase, LaunchRequest, LaunchStage};
use crate::reporter::Reporter;

fn test_root(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "less-launch-runtime-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn resolve_in_test(paths: &AppPaths, request: &LaunchRequest, major: u32) -> PathBuf {
    let cancel = AtomicBool::new(false);
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut reporter = Reporter::new(tx, LaunchPhase::Preparing, LaunchStage::Preparing);
    resolve_java_runtime(
        &HttpClient::new(),
        paths,
        request,
        major,
        None,
        &cancel,
        &mut reporter,
    )
    .unwrap()
}

#[test]
fn platform_key_and_component_mapping_cover_desktop_targets() {
    assert!(!runtime_platform_candidates().is_empty());
    assert_eq!(component_for_major(25), Some("java-runtime-epsilon"));
    assert_eq!(component_for_major(21), Some("java-runtime-delta"));
}

#[test]
fn jre_legacy_falls_back_to_x64_runtime_on_apple_silicon() {
    let mut arm64 = HashMap::new();
    arm64.insert("jre-legacy".to_string(), Vec::new());
    let mut x64 = HashMap::new();
    x64.insert(
        "jre-legacy".to_string(),
        vec![RuntimeProduct {
            manifest: RuntimeManifestRef {
                url: "https://example.invalid/jre8.json".into(),
                sha1: Some("abc".into()),
                size: Some(10),
            },
            version: Some(RuntimeVersion {
                name: "8u74".into(),
            }),
        }],
    );
    let catalog = HashMap::from([
        ("mac-os-arm64".to_string(), arm64),
        ("mac-os".to_string(), x64),
    ]);
    let selected = select_runtime_product(
        &catalog,
        &["mac-os-arm64", "mac-os"],
        Some("jre-legacy"),
        8,
    )
    .unwrap();
    assert_eq!(selected.platform_key, "mac-os");
    assert_eq!(selected.component, "jre-legacy");
    assert_eq!(selected.product.version.unwrap().name, "8u74");

    // Native arm64 runtimes still win when present.
    let mut arm64_native = HashMap::new();
    arm64_native.insert(
        "java-runtime-epsilon".to_string(),
        vec![RuntimeProduct {
            manifest: RuntimeManifestRef {
                url: "https://example.invalid/jre25.json".into(),
                sha1: None,
                size: None,
            },
            version: None,
        }],
    );
    let catalog = HashMap::from([("mac-os-arm64".to_string(), arm64_native)]);
    let selected = select_runtime_product(
        &catalog,
        &["mac-os-arm64", "mac-os"],
        Some("java-runtime-epsilon"),
        25,
    )
    .unwrap();
    assert_eq!(selected.platform_key, "mac-os-arm64");
}

#[test]
fn link_targets_must_stay_inside_runtime_directory() {
    let base = Path::new("runtime/java-runtime-epsilon");
    assert!(
        resolve_link_target(
            base,
            "runtime/java-runtime-epsilon/legal/x",
            "../java.base/x"
        )
        .is_ok()
    );
    assert!(
        resolve_link_target(base, "runtime/java-runtime-epsilon/x", "../../../outside").is_err()
    );
    assert!(resolve_link_target(base, "runtime/java-runtime-epsilon/x", "/etc/passwd").is_err());
}

#[test]
fn uses_explicit_fake_java_without_network() {
    let root = test_root("explicit");
    let paths = AppPaths::from_root(&root).unwrap();
    let java_dir = root.join("fake-jdk/bin");
    fs::create_dir_all(&java_dir).unwrap();
    let java = java_dir.join(less_jre::java_executable_name());
    fs::write(&java, b"#!/bin/sh\nexit 0\n").unwrap();
    let instance = seed_instances().remove(0);
    let request = LaunchRequest::new(instance, crate::LaunchAuth::offline("Steve", "uuid"))
        .with_java_path(&java);
    let resolved = resolve_in_test(&paths, &request, 21);
    assert_eq!(resolved, java);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn picks_installed_runtime_matching_required_major_when_explicit_mismatches() {
    let root = test_root("major");
    let paths = AppPaths::from_root(&root).unwrap();
    let old_bin = root.join("other/bin");
    fs::create_dir_all(&old_bin).unwrap();
    let old_java = old_bin.join(less_jre::java_executable_name());
    fs::write(&old_java, b"old").unwrap();
    fs::write(root.join("other/release"), "JAVA_VERSION=\"21.0.1\"\n").unwrap();

    let runtime_bin = root.join("runtime/adoptium/java-25/bin");
    fs::create_dir_all(&runtime_bin).unwrap();
    let runtime_java = runtime_bin.join(less_jre::java_executable_name());
    fs::write(&runtime_java, b"new").unwrap();
    fs::write(
        root.join("runtime/adoptium/java-25/release"),
        "JAVA_VERSION=\"25.0.1\"\n",
    )
    .unwrap();

    let instance = seed_instances().remove(0);
    let request = LaunchRequest::new(instance, crate::LaunchAuth::offline("Steve", "uuid"))
        .with_java_path(&old_java);
    let resolved = resolve_in_test(&paths, &request, 25);
    assert_eq!(resolved, runtime_java);
    let _ = fs::remove_dir_all(&root);
}
