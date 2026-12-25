use std::collections::HashMap;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub(super) struct RuntimeProduct {
    pub(super) manifest: RuntimeManifestRef,
    #[serde(default)]
    pub(super) version: Option<RuntimeVersion>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct RuntimeManifestRef {
    pub(super) url: String,
    #[serde(default)]
    pub(super) sha1: Option<String>,
    #[serde(default)]
    pub(super) size: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct RuntimeVersion {
    #[serde(default)]
    pub(super) name: String,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct RuntimeManifest {
    #[serde(default)]
    pub(super) files: HashMap<String, RuntimeFile>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct RuntimeFile {
    #[serde(rename = "type", default)]
    pub(super) kind: String,
    #[serde(default)]
    pub(super) executable: bool,
    #[serde(default)]
    pub(super) target: Option<String>,
    #[serde(default)]
    pub(super) downloads: HashMap<String, RuntimeDownload>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct RuntimeDownload {
    #[serde(default)]
    pub(super) url: String,
    #[serde(default)]
    pub(super) sha1: Option<String>,
    #[serde(default)]
    pub(super) size: Option<u64>,
}
