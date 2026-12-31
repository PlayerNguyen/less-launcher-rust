use std::fs;
use std::path::PathBuf;

use less_minecraft::{AuthInfo, LaunchOptions, LaunchPaths, ResolvedVersion};
use less_paths::AppPaths;

use super::*;

fn temp_root(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "less-launch-legacy-macos-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn temp_setup(tag: &str, version: &str) -> (PathBuf, AppPaths, LaunchOptions) {
    let root = temp_root(tag);
    let paths = AppPaths::from_root(&root).unwrap();
    let launch_paths = LaunchPaths::new("java", root.join("minecraft"), root.join("game"));
    let options = LaunchOptions::new(version, launch_paths);
    (root, paths, options)
}

fn resolved_version(assets: &str, main_class: &str, args: Option<&str>) -> ResolvedVersion {
    ResolvedVersion {
        id: "1.2.2".into(),
        kind: "release".into(),
        main_class: main_class.into(),
        java_major: 8,
        java_component: Some("jre-legacy".into()),
        assets: assets.into(),
        asset_index: None,
        log_config: None,
        log_argument: None,
        client: None,
        libraries: Vec::new(),
        arguments: None,
        minecraft_arguments: args.map(str::to_string),
    }
}

#[test]
fn detects_legacy_awt_versions_on_supported_hosts() {
    let legacy = resolved_version(
        "pre-1.6",
        LEGACY_LAUNCHER_CLASS,
        Some("${auth_player_name} ${auth_session}"),
    );
    assert!(should_apply(&legacy, true));
    assert!(!should_apply(&legacy, false));
    assert!(!should_apply(
        &resolved_version("legacy", LEGACY_LAUNCHER_CLASS, Some("${auth_player_name}")),
        true
    ));
    assert!(!should_apply(
        &resolved_version("pre-1.6", "net.minecraft.client.main.Main", None),
        true
    ));
    assert!(!should_apply(
        &resolved_version(
            "pre-1.6",
            LEGACY_LAUNCHER_CLASS,
            Some("--tweakClass cpw.mods.fml.common.launcher.FMLTweaker")
        ),
        true
    ));
}

#[test]
fn extracts_agent_jar_and_adds_tweak_class_arguments() {
    let (root, paths, mut options) = temp_setup("attach", "1.2.2");

    attach_agent(&mut options, &paths).unwrap();

    assert_eq!(
        options.extra_game_args,
        vec![
            "--tweakClass".to_string(),
            "less.legacyfix.LegacyColorTweaker".to_string()
        ]
    );
    assert_eq!(options.extra_classpath.len(), 1);
    let jar = &options.extra_classpath[0];
    assert_eq!(
        jar,
        &root
            .join("cache")
            .join("legacy-color-fix")
            .join("less-legacy-color-fix.jar")
    );
    let bytes = fs::read(jar).unwrap();
    assert_eq!(bytes, AGENT_JAR);
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    assert!(archive
        .by_name("less/legacyfix/LegacyColorTweaker.class")
        .is_ok());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn launch_command_contains_tweaker_classpath_and_tweak_class() {
    let (root, paths, options) = temp_setup("command", "1.2.2");
    let mut options = options.with_auth(AuthInfo::offline("Steve", "uuid-steve"));
    attach_agent(&mut options, &paths).unwrap();
    let resolved = resolved_version(
        "pre-1.6",
        LEGACY_LAUNCHER_CLASS,
        Some("${auth_player_name} --gameDir ${game_directory}"),
    );

    let command = less_minecraft::build_launch_command(&resolved, &options).unwrap();

    let jar = options.extra_classpath[0].to_string_lossy().to_string();
    assert!(command.classpath.iter().any(|p| p == &options.extra_classpath[0]));
    let cp_index = command.jvm_args.iter().position(|arg| arg == "-cp").unwrap();
    assert!(command.jvm_args[cp_index + 1].contains(&jar));
    assert!(command
        .game_args
        .windows(2)
        .any(|pair| pair == ["--tweakClass", "less.legacyfix.LegacyColorTweaker"]));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn apply_skips_unaffected_versions() {
    let (root, paths, mut options) = temp_setup("skip", "1.21.4");
    let resolved = resolved_version(
        "19",
        "net.minecraft.client.main.Main",
        Some("${auth_player_name}"),
    );

    assert!(!apply(&mut options, &paths, &resolved).unwrap());
    assert!(options.extra_classpath.is_empty());
    assert!(options.extra_game_args.is_empty());
    let _ = fs::remove_dir_all(&root);
}
