use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;

use less_core::Loader;
use less_http_client::HttpClient;
use less_minecraft::{Platform, ResolvedVersion};
use less_paths::AppPaths;

use super::*;
use crate::model::{LaunchEndpoints, LaunchPhase, LaunchStage};
use crate::reporter::Reporter;

fn run_install(loader: Loader, loader_version: &str, temp_name: &str) -> ResolvedVersion {
    let java = std::env::var("LESS_TEST_JAVA").expect("set LESS_TEST_JAVA");
    let root = std::env::temp_dir().join(format!(
        "less-launcher-{temp_name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let paths = AppPaths::from_root(&root).unwrap();
    let client = HttpClient::new();
    let endpoints = LaunchEndpoints::default();
    let (tx, _rx) = mpsc::channel();
    let mut reporter = Reporter::new(tx, LaunchPhase::Preparing, LaunchStage::Preparing);
    let cancel = AtomicBool::new(false);
    let resolved = resolve_modded_version(
        &client,
        &paths,
        &endpoints,
        Path::new(&java),
        "1.21.4",
        loader,
        Some(loader_version),
        &Platform::current(),
        &cancel,
        &mut reporter,
    )
    .unwrap();
    let _ = std::fs::remove_dir_all(&root);
    resolved
}

#[test]
#[ignore = "requires real network and a Java executable via LESS_TEST_JAVA"]
fn real_neoforge_install_and_resolve() {
    let resolved = run_install(Loader::NeoForge, "21.4.161", "modded-neoforge");
    assert!(resolved.main_class.contains("BootstrapLauncher"));
    assert!(!resolved.libraries.is_empty());
}

#[test]
#[ignore = "requires real network and a Java executable via LESS_TEST_JAVA"]
fn real_forge_install_and_resolve() {
    let resolved = run_install(Loader::Forge, "54.1.22", "modded-forge");
    assert!(resolved.main_class.contains("ForgeBootstrap"));
    assert!(resolved
        .libraries
        .iter()
        .any(|lib| lib.relative_path.contains("forge-1.21.4-54.1.22-client.jar")));
}
