//! End-to-end launch and Microsoft auth tests against local mock HTTP servers.

#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use less_auth::{LaunchAuth, MicrosoftAuthConfig, MicrosoftAuthenticator, auth_for_account};
use less_core::{Account, AccountKind, seed_instances};
use less_hasher::sha1_bytes;
use less_http_client::HttpClient;
use less_minecraft::Platform;

use crate::{
    LaunchEndpoints, LaunchPhase, LaunchRequest, LaunchSession, LaunchStage, LaunchUpdate,
    LaunchUpdateKind,
};

fn native_jar() -> Vec<u8> {
    let cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(cursor);
    let options = zip::write::SimpleFileOptions::default();
    writer.start_file("libfoo.so", options).unwrap();
    writer.write_all(b"native-data").unwrap();
    writer.start_file("META-INF/MANIFEST.MF", options).unwrap();
    writer.write_all(b"ignored").unwrap();
    writer.finish().unwrap().into_inner()
}

fn temp_root(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "less-launch-e2e-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn write_fake_java(root: &Path) -> PathBuf {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("fake-java.sh");
        fs::write(
            &script,
            "#!/bin/sh\necho \"fake-java-ran: $@\"\nexit 0\n",
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        script
    }
    #[cfg(not(unix))]
    {
        let script = root.join("fake-java.bat");
        fs::write(&script, "@echo fake-java-ran: %*\r\n@exit /b 0\r\n").unwrap();
        script
    }
}

fn fixture(base: &str, runtime_archive: Option<&[u8]>) -> (HashMap<String, Vec<u8>>, u64) {
    fixture_with_runtime(base, runtime_archive, 25, "java-runtime-epsilon")
}

fn fixture_with_runtime(
    base: &str,
    runtime_archive: Option<&[u8]>,
    java_major: u32,
    component: &str,
) -> (HashMap<String, Vec<u8>>, u64) {
    let client_jar = b"client-jar-bytes".to_vec();
    let lib_jar = b"library-jar-bytes".to_vec();
    let native = native_jar();
    let log_xml = b"<Configuration/>".to_vec();
    let asset_object = b"asset-object-bytes".to_vec();
    let asset_hash = sha1_bytes(&asset_object);
    let asset_prefix = &asset_hash[..2];
    let asset_index = serde_json::json!({
        "objects": {
            "sounds/test.ogg": { "hash": asset_hash, "size": asset_object.len() }
        }
    })
    .to_string()
    .into_bytes();

    let version_json = serde_json::json!({
        "id": "26.4.1",
        "type": "release",
        "mainClass": "net.minecraft.client.main.Main",
        "assets": "36",
        "assetIndex": {
            "id": "36",
            "url": format!("{base}/assets/36.json"),
            "sha1": sha1_bytes(&asset_index),
            "size": asset_index.len(),
            "totalSize": asset_object.len()
        },
        "downloads": {
            "client": {
                "url": format!("{base}/client.jar"),
                "sha1": sha1_bytes(&client_jar),
                "size": client_jar.len()
            }
        },
        "logging": {
            "client": {
                "argument": "-Dlog4j.configurationFile=${path}",
                "type": "log4j2-xml",
                "file": {
                    "id": "client-1.12.xml",
                    "url": format!("{base}/log.xml"),
                    "sha1": sha1_bytes(&log_xml),
                    "size": log_xml.len()
                }
            }
        },
        "javaVersion": { "component": component, "majorVersion": java_major },
        "libraries": [
            {
                "name": "test:lib:1.0",
                "downloads": {
                    "artifact": {
                        "url": format!("{base}/lib.jar"),
                        "sha1": sha1_bytes(&lib_jar),
                        "size": lib_jar.len()
                    }
                }
            },
            {
                "name": "test:natives:1.0",
                "downloads": {
                    "classifiers": {
                        "natives-linux": {
                            "url": format!("{base}/native.jar"),
                            "sha1": sha1_bytes(&native),
                            "size": native.len()
                        }
                    }
                },
                "natives": { "linux": "natives-linux", "osx": "natives-osx", "windows": "natives-windows" },
                "extract": { "exclude": ["META-INF/"] }
            }
        ],
        "arguments": {
            "jvm": [
                "-Djava.library.path=${natives_directory}",
                "-cp",
                "${classpath}"
            ],
            "game": [
                "--username", "${auth_player_name}",
                "--uuid", "${auth_uuid}",
                "--accessToken", "${auth_access_token}",
                "--userType", "${user_type}",
                "--gameDir", "${game_directory}",
                "--assetsDir", "${assets_root}",
                "--assetIndex", "${assets_index_name}",
                "--version", "${version_name}"
            ]
        }
    })
    .to_string()
    .into_bytes();

    let manifest = serde_json::json!({
        "latest": { "release": "26.4.1", "snapshot": "26.4.1" },
        "versions": [{
            "id": "26.4.1",
            "type": "release",
            "url": format!("{base}/26.4.1.json"),
            "sha1": sha1_bytes(&version_json)
        }]
    })
    .to_string()
    .into_bytes();

    let mut routes = HashMap::new();
    routes.insert("/mc/version_manifest_v2.json".to_string(), manifest);
    routes.insert("/26.4.1.json".to_string(), version_json);
    routes.insert("/client.jar".to_string(), client_jar.clone());
    routes.insert("/lib.jar".to_string(), lib_jar.clone());
    routes.insert("/native.jar".to_string(), native.clone());
    routes.insert("/assets/36.json".to_string(), asset_index.clone());
    routes.insert(
        format!("/resources/{asset_prefix}/{asset_hash}"),
        asset_object.clone(),
    );
    routes.insert("/log.xml".to_string(), log_xml.clone());

    let mut expected_total = (client_jar.len()
        + lib_jar.len()
        + native.len()
        + asset_index.len()
        + asset_object.len()
        + log_xml.len()) as u64;

    if let Some(runtime_java) = runtime_archive {
        let java_path = format!(
            "jre.bundle/Contents/Home/bin/{}",
            less_jre::java_executable_name()
        );
        let manifest_json = serde_json::json!({
            "files": {
                "jre.bundle": { "type": "directory" },
                "jre.bundle/Contents": { "type": "directory" },
                "jre.bundle/Contents/Home": { "type": "directory" },
                "jre.bundle/Contents/Home/bin": { "type": "directory" },
                java_path: {
                    "type": "file",
                    "executable": true,
                    "downloads": {
                        "raw": {
                            "url": format!("{base}/runtime-java"),
                            "sha1": sha1_bytes(runtime_java),
                            "size": runtime_java.len()
                        }
                    }
                }
            }
        })
        .to_string()
        .into_bytes();
        let platform_key = host_runtime_platform_key();
        let version_name = format!("{java_major}.0.0-test");
        let catalog_json = serde_json::json!({
            platform_key: {
                component: [{
                    "manifest": {
                        "url": format!("{base}/runtime-manifest.json"),
                        "sha1": sha1_bytes(&manifest_json),
                        "size": manifest_json.len()
                    },
                    "version": { "name": version_name }
                }]
            }
        })
        .to_string()
        .into_bytes();
        routes.insert("/runtime-catalog.json".to_string(), catalog_json);
        routes.insert("/runtime-manifest.json".to_string(), manifest_json);
        routes.insert("/runtime-java".to_string(), runtime_java.to_vec());
        expected_total += runtime_java.len() as u64;
    }

    (routes, expected_total)
}

fn fixture_routes(base: &str) -> HashMap<String, Vec<u8>> {
    fixture(base, None).0
}

fn test_endpoints(server: &MockServer) -> LaunchEndpoints {
    LaunchEndpoints {
        manifest_url: format!("{}/mc/version_manifest_v2.json", server.base_url),
        resources_base_url: format!("{}/resources", server.base_url),
        libraries_base_url: format!("{}/libraries", server.base_url),
        java_runtime_manifest_url: format!("{}/runtime-catalog.json", server.base_url),
        adoptium_api_base_url: format!("{}/adoptium", server.base_url),
        fabric_meta_base_url: format!("{}/fabric", server.base_url),
        forge_maven_base_url: format!("{}/forge", server.base_url),
        neoforge_maven_base_url: format!("{}/neoforge", server.base_url),
    }
}

fn test_instance(id: &str, name: &str) -> less_core::Instance {
    let mut instance = seed_instances().remove(0);
    instance.id = id.into();
    instance.name = name.into();
    instance.version = "26.4.1".into();
    instance
}

fn offline_request(
    instance: less_core::Instance,
    root: &Path,
    endpoints: LaunchEndpoints,
) -> LaunchRequest {
    LaunchRequest::new(instance, LaunchAuth::offline("Steve", "uuid-steve"))
        .with_data_root(root)
        .with_endpoints(endpoints)
        .with_platform(Platform::linux())
}

fn run_request(request: LaunchRequest) -> Vec<LaunchUpdate> {
    let mut session = LaunchSession::new();
    session.begin_request(0.0, request).unwrap();
    wait_for_launch(&mut session, Duration::from_secs(20))
}

fn run_launch_once(
    instance: less_core::Instance,
    root: &Path,
    endpoints: LaunchEndpoints,
) -> Vec<LaunchUpdate> {
    run_request(offline_request(instance, root, endpoints))
}

fn assert_stopped(session: &LaunchSession, stop_update: &LaunchUpdate) {
    assert_eq!(stop_update.phase, LaunchPhase::Idle);
    assert_eq!(session.phase(), LaunchPhase::Idle);
    assert!(!session.is_active());
}

fn assert_no_failure(updates: &[LaunchUpdate]) {
    let failed: Vec<&str> = updates
        .iter()
        .filter(|update| update.kind == LaunchUpdateKind::Failed)
        .map(|update| update.message.as_str())
        .collect();
    assert!(failed.is_empty(), "launch failed: {failed:?}");
}

fn logs_text(updates: &[LaunchUpdate]) -> String {
    updates
        .iter()
        .filter(|update| update.kind != LaunchUpdateKind::Progress)
        .map(|update| update.message.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn host_runtime_platform_key() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "mac-os-arm64",
        ("macos", _) => "mac-os",
        ("windows", "aarch64") => "windows-arm64",
        ("windows", "x86") => "windows-x86",
        ("windows", _) => "windows-x64",
        ("linux", "x86") => "linux-i386",
        _ => "linux",
    }
}

fn fake_runtime_java() -> Vec<u8> {
    b"#!/bin/sh\necho \"runtime-java-ran: $@\"\nexit 0\n".to_vec()
}

fn wait_for_launch(session: &mut LaunchSession, timeout: Duration) -> Vec<crate::LaunchUpdate> {
    let mut updates = Vec::new();
    let deadline = Instant::now() + timeout;
    loop {
        let batch = session.poll(0.0);
        updates.extend(batch);
        if updates.iter().any(|update| {
            matches!(
                update.kind,
                LaunchUpdateKind::Finished | LaunchUpdateKind::Failed
            )
        }) {
            break;
        }
        if Instant::now() >= deadline {
            panic!(
                "launch timed out; phase={:?} logs={:?}",
                session.phase(),
                updates
                    .iter()
                    .filter(|update| update.kind != LaunchUpdateKind::Progress)
                    .map(|update| update.message.clone())
                    .collect::<Vec<_>>()
            );
        }
        thread::sleep(Duration::from_millis(10));
    }
    updates
}

#[test]
fn launches_vanilla_from_manifest_with_fake_java_and_appdata_storage() {
    let root = temp_root("full");
    fs::create_dir_all(&root).unwrap();
    let server = MockServer::start(fixture_routes);
    let fake_java = write_fake_java(&root);

    let mut instance = test_instance("vanilla-test", "Test World");
    instance.ram_gb = 4;
    let endpoints = test_endpoints(&server);
    let request = offline_request(instance, &root, endpoints.clone())
        .with_java_path(&fake_java)
        .with_resolution(1280, 720)
        .with_jvm_args(["-XX:+UseG1GC"])
        .with_ram_mb(4096);

    let mut session = LaunchSession::new();
    let initial = session.begin_request(0.0, request).unwrap();
    assert_eq!(initial.phase, LaunchPhase::Preparing);
    let updates = wait_for_launch(&mut session, Duration::from_secs(20));

    assert_no_failure(&updates);
    let joined = logs_text(&updates);
    assert!(joined.contains("launched successfully"), "logs:\n{joined}");
    assert!(joined.contains("fake-java-ran:"), "game stdout missing:\n{joined}");
    assert!(joined.contains("--username Steve"), "logs:\n{joined}");
    assert!(joined.contains("--uuid uuid-steve"), "logs:\n{joined}");
    assert!(joined.contains("--accessToken 0"), "logs:\n{joined}");
    assert!(joined.contains("--assetIndex 36"), "logs:\n{joined}");
    assert!(joined.contains("--version 26.4.1"), "logs:\n{joined}");
    assert!(joined.contains("--userType legacy"), "logs:\n{joined}");
    assert!(joined.contains("-Xmx4096M"), "logs:\n{joined}");
    assert!(joined.contains("-XX:+UseG1GC"), "logs:\n{joined}");
    assert!(joined.contains("-Dlog4j.configurationFile="), "logs:\n{joined}");
    let game_dir = root.join("instances/vanilla-test");
    assert!(
        joined.contains(&format!("--gameDir {}", game_dir.display())),
        "logs:\n{joined}"
    );
    assert!(
        joined.contains(&format!(
            "-Dlog4j.configurationFile={}",
            root.join("assets/log_configs/client-1.12.xml").display()
        )),
        "logs:\n{joined}"
    );
    assert!(
        joined.contains(&format!("-Djava.library.path={}", game_dir.join("natives").display())),
        "logs:\n{joined}"
    );
    assert!(updates.iter().any(|update| update.phase == LaunchPhase::Running));
    assert_eq!(session.phase(), LaunchPhase::Idle);

    // All downloaded/generated files live under the AppData root.
    let hash = sha1_bytes(b"asset-object-bytes");
    assert_eq!(fs::read(root.join("versions/26.4.1/26.4.1.jar")).unwrap(), b"client-jar-bytes");
    assert_eq!(fs::read(root.join("libraries/test/lib/1.0/lib-1.0.jar")).unwrap(), b"library-jar-bytes");
    assert!(root.join("libraries/test/natives/1.0/natives-1.0-natives-linux.jar").is_file());
    assert!(root.join("assets/indexes/36.json").is_file());
    assert_eq!(fs::read(root.join(format!("assets/objects/{}/{}", &hash[..2], hash))).unwrap(), b"asset-object-bytes");
    assert_eq!(fs::read(root.join("assets/log_configs/client-1.12.xml")).unwrap(), b"<Configuration/>");
    assert_eq!(fs::read(game_dir.join("natives/libfoo.so")).unwrap(), b"native-data");
    assert!(!game_dir.join("natives/META-INF/MANIFEST.MF").exists());
    let log_path = root.join("logs/client.log");
    let log_text = fs::read_to_string(&log_path).unwrap();
    assert!(log_text.contains("[INFO] [Launcher] Resolved Minecraft 26.4.1"), "log:\n{log_text}");
    assert!(log_text.contains("[INFO] [Game] fake-java-ran:"), "log:\n{log_text}");
    assert!(
        log_text.contains("[INFO] [Client] Minecraft 26.4.1 (Vanilla) launched successfully!"),
        "log:\n{log_text}"
    );
    assert!(
        log_text.contains("[INFO] [Process] Minecraft exited normally with code 0."),
        "log:\n{log_text}"
    );

    // Partial/staging files stay under cache/tmp and are cleaned up.
    let leftovers: Vec<_> = fs::read_dir(root.join("cache/tmp"))
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            !name.starts_with(".write-test-")
        })
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(leftovers.is_empty(), "leftover scratch files: {leftovers:?}");
    assert!(root.join("logs").is_dir());
    assert!(root.join("runtime").is_dir());
    assert!(root.join("instances").is_dir());
    assert!(!root.join(".minecraft").exists());

    // Progress included download bytes and stage distinction.
    let progress: Vec<_> = updates
        .iter()
        .filter_map(|update| update.progress.clone())
        .collect();
    assert!(!progress.is_empty());
    assert!(progress.iter().any(|p| p.stage == LaunchStage::Downloading));
    assert!(progress.iter().any(|p| p.stage == LaunchStage::Extracting));
    assert!(
        progress.iter().any(|p| p.total_bytes > 0 && p.completed_bytes <= p.total_bytes),
        "progress snapshots: {progress:?}"
    );

    // Second launch reuses all cached files without requesting them again.
    let client_hits = server.hit_count("/client.jar");
    let lib_hits = server.hit_count("/lib.jar");
    let native_hits = server.hit_count("/native.jar");
    let index_hits = server.hit_count("/assets/36.json");
    let log_hits = server.hit_count("/log.xml");
    assert_eq!(client_hits, 1);
    assert_eq!(lib_hits, 1);
    assert_eq!(native_hits, 1);
    assert_eq!(index_hits, 1);
    assert_eq!(log_hits, 1);

    let mut again = test_instance("vanilla-test", "Test World");
    again.ram_gb = 4;
    let request_again = offline_request(again, &root, endpoints)
        .with_java_path(&fake_java)
        .with_resolution(1280, 720)
        .with_jvm_args(["-XX:+UseG1GC"])
        .with_ram_mb(4096);
    let mut session = LaunchSession::new();
    session.begin_request(0.0, request_again).unwrap();
    let updates = wait_for_launch(&mut session, Duration::from_secs(20));
    assert_no_failure(&updates);
    assert_eq!(server.hit_count("/client.jar"), client_hits);
    assert_eq!(server.hit_count("/lib.jar"), lib_hits);
    assert_eq!(server.hit_count("/native.jar"), native_hits);
    assert_eq!(server.hit_count("/assets/36.json"), index_hits);
    assert_eq!(server.hit_count("/log.xml"), log_hits as usize);
    let final_progress = updates
        .iter()
        .filter_map(|update| update.progress.clone())
        .last()
        .or_else(|| updates.iter().rev().find_map(|u| u.progress.clone()));
    assert!(final_progress.is_some());

    // Verify cache hit completed bytes count through the last download-oriented snapshot.
    let max_completed = updates
        .iter()
        .filter_map(|update| update.progress.as_ref())
        .map(|snapshot| snapshot.completed_bytes)
        .max()
        .unwrap_or(0);
    let (_, expected_total) = fixture(&server.base_url, None);
    assert_eq!(
        max_completed, expected_total,
        "cache hits should count toward completed bytes"
    );
    assert!(
        updates
            .iter()
            .filter_map(|update| update.progress.as_ref())
            .all(|snapshot| snapshot.speed_bytes_per_sec.is_none()),
        "cached second launch must not report network speed"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn downloads_missing_runtime_and_counts_it_in_progress_total() {
    // Use a Java major that is not installed on developer/CI machines so the test always
    // exercises the official runtime download instead of an existing system JDK.
    const TEST_JAVA_MAJOR: u32 = 999;
    const TEST_COMPONENT: &str = "java-runtime-test";
    let root = temp_root("runtime");
    fs::create_dir_all(&root).unwrap();
    let runtime_java = fake_runtime_java();
    let runtime_for_server = runtime_java.clone();
    let server = MockServer::start(move |base| {
        fixture_with_runtime(
            base,
            Some(&runtime_for_server),
            TEST_JAVA_MAJOR,
            TEST_COMPONENT,
        )
        .0
    });
    let (_, expected_total) = fixture_with_runtime(
        &server.base_url,
        Some(&runtime_java),
        TEST_JAVA_MAJOR,
        TEST_COMPONENT,
    );
    let endpoints = test_endpoints(&server);
    let updates = run_launch_once(
        test_instance("runtime-test", "Runtime Test"),
        &root,
        endpoints.clone(),
    );
    assert_no_failure(&updates);
    let joined = logs_text(&updates);
    assert!(
        joined.contains(&format!("Installed Java {TEST_JAVA_MAJOR}")),
        "logs:\n{joined}"
    );
    assert!(joined.contains("runtime-java-ran:"), "logs:\n{joined}");
    let component_dir = root.join("runtime").join(TEST_COMPONENT);
    assert!(
        component_dir
            .join("jre.bundle/Contents/Home/bin")
            .join(less_jre::java_executable_name())
            .is_file()
    );
    assert!(component_dir.join(".less-runtime-complete").is_file());
    let max_total = updates
        .iter()
        .filter_map(|update| update.progress.as_ref())
        .map(|snapshot| snapshot.total_bytes)
        .max()
        .unwrap_or(0);
    assert_eq!(max_total, expected_total, "runtime bytes missing from progress total");
    assert_eq!(server.hit_count("/runtime-java"), 1);
    let catalog_hits = server.hit_count("/runtime-catalog.json");
    let manifest_hits = server.hit_count("/runtime-manifest.json");
    assert_eq!(catalog_hits, 1);
    assert_eq!(manifest_hits, 1);

    // The installed official runtime is reused by the next launch without downloading again.
    let updates = run_launch_once(
        test_instance("runtime-test", "Runtime Test"),
        &root,
        endpoints,
    );
    assert_no_failure(&updates);
    assert_eq!(server.hit_count("/runtime-java"), 1);
    assert_eq!(server.hit_count("/runtime-catalog.json"), catalog_hits);
    assert_eq!(server.hit_count("/runtime-manifest.json"), manifest_hits);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn verify_every_launch_toggle_controls_cache_rehashing() {
    let root = temp_root("verify-toggle");
    fs::create_dir_all(&root).unwrap();
    let server = MockServer::start(fixture_routes);
    let fake_java = write_fake_java(&root);
    let endpoints = test_endpoints(&server);
    let make_request = || {
        offline_request(
            test_instance("verify-test", "Verify Test"),
            &root,
            endpoints.clone(),
        )
        .with_java_path(&fake_java)
    };

    let updates = run_request(make_request());
    assert_no_failure(&updates);
    let client_path = root.join("versions/26.4.1/26.4.1.jar");
    let original = fs::read(&client_path).unwrap();
    assert_eq!(original, b"client-jar-bytes");
    assert_eq!(server.hit_count("/client.jar"), 1);

    // Corrupt the cached file without changing its size.
    let corrupted = vec![b'x'; original.len()];
    fs::write(&client_path, &corrupted).unwrap();

    // Default (off): size check is enough, no re-hash and no network re-download.
    let updates = run_request(make_request());
    assert_no_failure(&updates);
    assert_eq!(server.hit_count("/client.jar"), 1);
    assert_eq!(fs::read(&client_path).unwrap(), corrupted);
    assert!(
        updates
            .iter()
            .filter_map(|update| update.progress.as_ref())
            .all(|snapshot| snapshot.stage != LaunchStage::Verifying)
    );

    // Toggle on: SHA-1 mismatch is detected, file is redownloaded and restored.
    let updates = run_request(make_request().with_verify_every_launch(true));
    assert_no_failure(&updates);
    assert_eq!(server.hit_count("/client.jar"), 2);
    assert_eq!(fs::read(&client_path).unwrap(), original);
    assert!(
        updates
            .iter()
            .filter_map(|update| update.progress.as_ref())
            .any(|snapshot| snapshot.completed_bytes > 0)
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn stop_kills_running_game_promptly() {
    let root = temp_root("stop-running");
    fs::create_dir_all(&root).unwrap();
    let server = MockServer::start(fixture_routes);
    #[cfg(unix)]
    let fake_java = {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("sleeping-java.sh");
        fs::write(&script, "#!/bin/sh\nexec sleep 30\n").unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        script
    };
    let request = offline_request(
        test_instance("sleep-test", "Sleep Test"),
        &root,
        test_endpoints(&server),
    )
    .with_java_path(&fake_java);
    let mut session = LaunchSession::new();
    session.begin_request(0.0, request).unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        for update in session.poll(0.0) {
            if update.kind == LaunchUpdateKind::Failed {
                panic!("launch failed: {}", update.message);
            }
        }
        if session.phase() == LaunchPhase::Running {
            break;
        }
        assert!(Instant::now() < deadline, "game never reached Running");
        thread::sleep(Duration::from_millis(10));
    }
    let started = Instant::now();
    let stop_update = session.stop().unwrap();
    assert!(
        started.elapsed() < Duration::from_millis(150),
        "stop blocked for {:?}",
        started.elapsed()
    );
    assert_stopped(&session, &stop_update);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn stop_cancels_while_downloading_without_blocking() {
    use std::net::TcpListener;
    use std::sync::Arc;
    let root = temp_root("cancel");
    // A route that never sends a body: the worker blocks on the socket while the UI thread stops.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let worker_stop = stop.clone();
    let handle = thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        let mut held = Vec::new();
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => held.push(stream),
                Err(_) => thread::sleep(Duration::from_millis(10)),
            }
        }
        drop(held);
    });
    let endpoints = LaunchEndpoints {
        manifest_url: format!("http://{addr}/manifest.json"),
        ..LaunchEndpoints::default()
    };
    let request = offline_request(
        test_instance("cancel-test", "Cancel Test"),
        &root,
        endpoints,
    );
    let mut session = LaunchSession::new();
    session.begin_request(0.0, request).unwrap();
    let started = Instant::now();
    let stop_update = session.stop().unwrap();
    assert!(started.elapsed() < Duration::from_millis(100));
    assert_stopped(&session, &stop_update);
    let _ = fs::remove_dir_all(&root);
    stop.store(true, Ordering::SeqCst);
    let _ = handle.join();
}
pub struct MockServer {
    pub base_url: String,
    pub hits: Arc<Mutex<HashMap<String, usize>>>,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl MockServer {
    pub fn start<F>(build_routes: F) -> Self
    where
        F: FnOnce(&str) -> HashMap<String, Vec<u8>>,
    {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let base_url = format!("http://{addr}");
        let routes = Arc::new(build_routes(&base_url));
        let hits = Arc::new(Mutex::new(HashMap::new()));
        let stop = Arc::new(AtomicBool::new(false));
        listener.set_nonblocking(true).unwrap();
        let worker_routes = routes.clone();
        let worker_hits = hits.clone();
        let worker_stop = stop.clone();
        let handle = thread::spawn(move || {
            while !worker_stop.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => serve(stream, &worker_routes, &worker_hits),
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        MockServer {
            base_url,
            hits,
            stop,
            handle: Some(handle),
        }
    }

    pub fn hit_count(&self, path: &str) -> usize {
        self.hits.lock().unwrap().get(path).copied().unwrap_or(0)
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn serve(
    mut stream: TcpStream,
    routes: &HashMap<String, Vec<u8>>,
    hits: &Arc<Mutex<HashMap<String, usize>>>,
) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut request = Vec::new();
    let mut buffer = [0u8; 2048];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                request.extend_from_slice(&buffer[..read]);
                if let Some(position) = request.windows(4).position(|window| window == b"\r\n\r\n") {
                    let header_end = position + 4;
                    let header_text = String::from_utf8_lossy(&request[..header_end]);
                    let content_length = header_text
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .unwrap_or(0);
                    while request.len() < header_end + content_length {
                        match stream.read(&mut buffer) {
                            Ok(0) => break,
                            Ok(read) => request.extend_from_slice(&buffer[..read]),
                            Err(_) => break,
                        }
                    }
                    break;
                }
                if request.len() > 64 * 1024 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&request);
    let path = text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    *hits.lock().unwrap().entry(path.to_string()).or_insert(0) += 1;
    let (status, body) = match routes.get(path) {
        Some(body) => ("200 OK", body.clone()),
        None => ("404 Not Found", format!("missing route {path}").into_bytes()),
    };
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(&body);
    let _ = stream.flush();
}
#[test]
fn device_code_flow_authenticates_xbox_xsts_minecraft_and_profile() {
    let server = MockServer::start(|base| {
        let mut routes = HashMap::new();
        routes.insert(
            "/device".to_string(),
            serde_json::json!({
                "device_code": "device-123",
                "user_code": "ABCD-EFGH",
                "verification_uri": format!("{base}/verify"),
                "expires_in": 60,
                "interval": 0,
                "message": "Enter ABCD-EFGH"
            })
            .to_string()
            .into_bytes(),
        );
        routes.insert(
            "/token".to_string(),
            serde_json::json!({
                "access_token": "ms-access-token",
                "refresh_token": "ms-refresh-token",
                "expires_in": 3600,
                "token_type": "Bearer"
            })
            .to_string()
            .into_bytes(),
        );
        routes.insert(
            "/xbox".to_string(),
            serde_json::json!({
                "Token": "xbl-token",
                "DisplayClaims": { "xui": [{ "uhs": "uhs-123" }] }
            })
            .to_string()
            .into_bytes(),
        );
        routes.insert(
            "/xsts".to_string(),
            serde_json::json!({
                "Token": "xsts-token",
                "DisplayClaims": { "xui": [{ "uhs": "uhs-123" }] }
            })
            .to_string()
            .into_bytes(),
        );
        routes.insert(
            "/minecraft".to_string(),
            serde_json::json!({ "access_token": "mc-access-token", "expires_in": 3600 })
                .to_string()
                .into_bytes(),
        );
        routes.insert(
            "/profile".to_string(),
            serde_json::json!({ "id": "uuid-alex", "name": "Alex" })
                .to_string()
                .into_bytes(),
        );
        routes
    });
    let base = server.base_url.clone();
    let config = MicrosoftAuthConfig {
        client_id: "test-client".into(),
        device_code_url: format!("{base}/device"),
        token_url: format!("{base}/token"),
        xbox_live_url: format!("{base}/xbox"),
        xsts_url: format!("{base}/xsts"),
        minecraft_login_url: format!("{base}/minecraft"),
        minecraft_profile_url: format!("{base}/profile"),
    };
    let authenticator = MicrosoftAuthenticator::new(HttpClient::new(), config);
    let mut shown_code = None;
    let session = authenticator
        .authenticate_device_code(
            |device| {
                shown_code = Some(device.user_code.clone());
                assert_eq!(device.device_code, "device-123");
            },
            &AtomicBool::new(false),
        )
        .unwrap();
    assert_eq!(shown_code.as_deref(), Some("ABCD-EFGH"));
    assert_eq!(session.username, "Alex");
    assert_eq!(session.uuid, "uuid-alex");
    assert_eq!(session.access_token, "mc-access-token");
    assert_eq!(session.refresh_token, "ms-refresh-token");

}

#[test]
fn account_mapping_uses_offline_credentials_or_device_flow() {
    let offline = Account::offline(1, "Steve");
    assert_eq!(
        auth_for_account(&offline),
        LaunchAuth::offline("Steve", &offline.uuid)
    );
    let microsoft = Account {
        id: "acc-ms".into(),
        username: "Alex".into(),
        kind: AccountKind::Microsoft,
        uuid: "uuid-alex".into(),
        access_token: String::new(),
        refresh_token: String::new(),
        xuid: String::new(),
        client_id: String::new(),
        token_expires_at: 0,
    };
    assert_eq!(auth_for_account(&microsoft), LaunchAuth::MicrosoftDeviceFlow);
    let persisted = Account {
        access_token: "mc-token".into(),
        refresh_token: "ms-refresh".into(),
        xuid: "xuid-1".into(),
        client_id: "client".into(),
        token_expires_at: 123,
        ..microsoft.clone()
    };
    assert_eq!(
        auth_for_account(&persisted),
        LaunchAuth::Microsoft {
            username: "Alex".into(),
            uuid: "uuid-alex".into(),
            access_token: "mc-token".into(),
            refresh_token: "ms-refresh".into(),
            xuid: "xuid-1".into(),
            client_id: "client".into(),
            expires_at: 123,
        }
    );
}
