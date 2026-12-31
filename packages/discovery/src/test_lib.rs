use std::collections::HashMap;

use less_core::Loader;
use less_hasher::sha1_bytes;
use less_update::test_support::{MockRoute, MockServer};
use serde_json::json;

use super::*;

fn route_server(path: String, body: String) -> MockServer {
    MockServer::start(move |_| {
        let mut routes = HashMap::new();
        routes.insert(path, MockRoute::ok(body.into_bytes()));
        routes
    })
}

fn temp_dir(prefix: &str) -> std::path::PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("{prefix}-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn sample_project() -> ResourceProject {
    ResourceProject {
        id: "AANobbMI".into(),
        slug: "sodium".into(),
        title: "Sodium".into(),
        author: "jellysquid3".into(),
        description: "Fast renderer".into(),
        icon_url: Some("https://cdn.example.test/icon.png".into()),
        cover_url: Some("https://cdn.example.test/cover.png".into()),
        gallery_urls: vec!["https://cdn.example.test/cover.png".into()],
        downloads: 272_412_627,
        follows: 44_240,
        categories: vec![
            "fabric".into(),
            "neoforge".into(),
            "quilt".into(),
            "optimization".into(),
        ],
        versions: vec!["1.20.1".into(), "1.21.4".into()],
        resource_type: ResourceType::Mod,
        date_created: "2021-01-03T00:53:34Z".into(),
        date_modified: "2026-12-08T17:00:43Z".into(),
        latest_version: Some("OihdIimA".into()),
        license: Some("MIT".into()),
    }
}

#[test]
fn project_loader_compatibility_and_pills() {
    let project = sample_project();
    assert_eq!(project.loaders(), vec!["fabric", "neoforge", "quilt"]);
    assert_eq!(loader_label("neoforge"), "NeoForge");
    assert_eq!(loader_label("unknown"), "Other");
    assert!(project.supports_loader(Loader::Fabric));
    assert!(project.supports_loader(Loader::NeoForge));
    assert!(!project.supports_loader(Loader::Forge));
    assert!(!project.supports_loader(Loader::Vanilla));
    assert!(!project.is_compatible(Loader::Forge));
    assert!(project.supports_version("1.20.1"));
    assert!(!project.supports_version("1.19.4"));
    assert_eq!(project.updated_date(), "2026-12-08");
    assert_eq!(loader_id(Loader::NeoForge), Some("neoforge"));
    assert_eq!(loader_from_id("fabric"), Some(Loader::Fabric));

    let mut pack = project;
    pack.resource_type = ResourceType::Resourcepack;
    assert!(pack.is_compatible(Loader::Forge));
    assert!(pack.is_compatible(Loader::Vanilla));
    assert_eq!(ResourceType::Shader.folder_name(), "shaderpacks");
    assert_eq!(ResourceType::from_code("datapack"), Some(ResourceType::Datapack));
}

#[test]
fn query_builds_facets_sort_and_pagination() {
    let mut query = ResourceQuery::new(ResourceType::Mod);
    query.query = "sodium".into();
    query.sort = ResourceSort::Downloads;
    query.game_version = Some("1.20.1".into());
    query.loader = Some(Loader::NeoForge);
    query.page = 2;
    query.page_size = 9;
    assert_eq!(query.offset(), 9);
    assert_eq!(
        query.facets_json(),
        r#"[["project_type:mod"],["versions:1.20.1"]]"#
    );
    let url = modrinth_search_url("https://api.modrinth.com/v2/", &query);
    assert!(url.starts_with("https://api.modrinth.com/v2/search?query=sodium&facets="));
    assert!(url.contains("&index=downloads&offset=9&limit=9"));
    assert!(!url.contains("neoforge"));
    assert_eq!(ResourceSort::DatePublished.modrinth_index(), "newest");
    assert_eq!(ResourceSort::DateUpdated.modrinth_index(), "updated");
    assert_eq!(ResourceSort::from_code("published"), Some(ResourceSort::DatePublished));
    assert_eq!(ResourceProvider::from_code("curseforge"), Some(ResourceProvider::CurseForge));
    assert!(!ResourceProvider::CurseForge.is_available());
}

#[test]
fn count_formatting_and_page_math() {
    assert_eq!(format_count(999), "999");
    assert_eq!(format_count(1_500), "1.5K");
    assert_eq!(format_count(2_000), "2K");
    assert_eq!(format_count(14_200_000), "14.2M");
    let page = ResourcePage {
        projects: Vec::new(),
        page: 1,
        page_size: 9,
        total_hits: 25,
    };
    assert_eq!(page.total_pages(), 3);
    assert_eq!(ResourcePage::empty(0, 0).total_pages(), 1);
}

#[test]
fn modrinth_search_parses_hits_and_sends_user_agent() {
    let mut query = ResourceQuery::new(ResourceType::Mod);
    query.query = "sodium".into();
    query.game_version = Some("1.20.1".into());
    let path = modrinth_search_url("", &query);
    let body = json!({
        "hits": [{
            "project_id": "AANobbMI",
            "slug": "sodium",
            "title": "Sodium",
            "author": "jellysquid3",
            "description": "Fast renderer",
            "categories": ["fabric", "neoforge"],
            "versions": ["1.20.1"],
            "downloads": 1234,
            "follows": 56,
            "icon_url": null,
            "featured_gallery": "https://cdn.example.test/featured.png",
            "gallery": ["https://cdn.example.test/one.png"],
            "date_created": "2021-01-03T00:53:34Z",
            "date_modified": "2026-12-08T17:00:43Z",
            "latest_version": "OihdIimA",
            "license": "MIT"
        }],
        "offset": 0,
        "limit": 9,
        "total_hits": 1
    })
    .to_string();
    let server = route_server(path, body);
    let client = ModrinthClient::with_base_url(server.base_url());
    let page = client.search(&query).unwrap();
    assert_eq!(page.total_hits, 1);
    assert_eq!(page.projects.len(), 1);
    let project = &page.projects[0];
    assert_eq!(project.id, "AANobbMI");
    assert_eq!(project.title, "Sodium");
    assert_eq!(project.resource_type, ResourceType::Mod);
    assert_eq!(
        project.cover_url.as_deref(),
        Some("https://cdn.example.test/featured.png")
    );
    assert_eq!(
        project.gallery_urls,
        vec![
            "https://cdn.example.test/featured.png".to_string(),
            "https://cdn.example.test/one.png".to_string(),
        ]
    );
    assert_eq!(project.downloads, 1234);
    let raw = server.requests().into_iter().next().unwrap();
    assert!(
        raw.to_lowercase()
            .contains(&format!("user-agent: less-launcher/{}", less_version::version())),
        "{raw}"
    );
    assert!(raw.contains("/search?query=sodium"), "{raw}");
}

#[test]
fn modrinth_search_reports_http_errors() {
    let server = MockServer::start(|_| HashMap::new());
    let client = ModrinthClient::with_base_url(server.base_url());
    let error = client
        .search(&ResourceQuery::new(ResourceType::Mod))
        .unwrap_err()
        .to_string();
    assert!(error.contains("HTTP 404"), "{error}");
}

#[test]
fn modrinth_versions_filter_and_choose_latest() {
    let path = "/project/demo/version?loaders=%5B%22fabric%22%5D&game_versions=%5B%221.20.1%22%5D".to_string();
    let body = json!([
        {
            "id": "old",
            "name": "Old",
            "version_number": "1.0.0",
            "game_versions": ["1.20.1"],
            "loaders": ["fabric"],
            "date_published": "2024-01-01T00:00:00Z",
            "files": []
        },
        {
            "id": "new",
            "name": "New",
            "version_number": "2.0.0",
            "game_versions": ["1.20.1"],
            "loaders": ["fabric"],
            "date_published": "2025-01-01T00:00:00Z",
            "files": [
                {
                    "filename": "extra.jar",
                    "url": "https://example.test/extra.jar",
                    "primary": false,
                    "size": 1,
                    "hashes": {}
                },
                {
                    "filename": "mod.jar",
                    "url": "https://example.test/mod.jar",
                    "primary": true,
                    "size": 2,
                    "hashes": {"sha1": "abc"}
                }
            ]
        }
    ])
    .to_string();
    let server = route_server(path, body);
    let client = ModrinthClient::with_base_url(server.base_url());
    let version = client
        .latest_compatible_version("demo", Some("fabric"), Some("1.20.1"))
        .unwrap();
    assert_eq!(version.id, "new");
    let file = version.best_file().unwrap();
    assert_eq!(file.filename, "mod.jar");
    assert_eq!(file.sha1.as_deref(), Some("abc"));
}

#[test]
fn download_verifies_sha1_size_and_safe_name() {
    let payload = b"mod bytes";
    let digest = sha1_bytes(payload);
    let server = MockServer::start(|_| {
        let mut routes = HashMap::new();
        routes.insert("/files/mod.jar".into(), MockRoute::ok(payload.to_vec()));
        routes
    });
    let dir = temp_dir("less-discovery-download");
    let client = ModrinthClient::with_base_url(server.base_url());
    let file = ResourceFile {
        filename: "mod.jar".into(),
        url: format!("{}/files/mod.jar", server.base_url()),
        primary: true,
        size: payload.len() as u64,
        sha1: Some(digest.clone()),
    };
    let target = download_resource_file(client.client(), &file, &dir).unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), payload);

    let bad_hash = ResourceFile {
        sha1: Some("deadbeef".into()),
        ..file.clone()
    };
    let error = download_resource_file(client.client(), &bad_hash, &dir)
        .unwrap_err()
        .to_string();
    assert!(error.contains("sha1 mismatch"), "{error}");
    assert!(!dir.join("mod.jar.part").exists());

    let bad_name = ResourceFile {
        filename: "../escape.jar".into(),
        ..file
    };
    let error = download_resource_file(client.client(), &bad_name, &dir)
        .unwrap_err()
        .to_string();
    assert!(error.contains("unsafe resource filename"), "{error}");
    let _ = std::fs::remove_dir_all(&dir);
}

