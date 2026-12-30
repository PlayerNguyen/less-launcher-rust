use serde::{Deserialize, Serialize};

use crate::Loader;

/// Persisted Minecraft game instance owned by a player profile.
///
/// Missing fields in older `profile.json` files fall back to [`Instance::default`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub version: String,
    pub loader: Loader,
    /// Optional loader version (for example the Fabric Loader version).
    pub loader_version: Option<String>,
    /// Stable id of the instance provider that created this instance (for example `vanilla`).
    pub provider: String,
    pub ram_gb: u8,
    pub playtime_hours: f32,
    pub last_played: String,
    pub description: String,
    /// Extra per-instance JVM arguments appended to the active Java profile arguments.
    pub jvm_args: String,
    /// Extra per-instance game arguments appended when launching.
    pub game_args: String,
}

impl Default for Instance {
    fn default() -> Self {
        Instance {
            id: String::new(),
            name: String::new(),
            version: String::new(),
            loader: Loader::Vanilla,
            loader_version: None,
            provider: "vanilla".into(),
            ram_gb: DEFAULT_RAM_GB,
            playtime_hours: 0.0,
            last_played: String::new(),
            description: String::new(),
            jvm_args: String::new(),
            game_args: String::new(),
        }
    }
}

impl Instance {
    pub fn ram_label(&self) -> String {
        format!("{} GB", self.ram_gb)
    }

    pub fn playtime_label(&self) -> String {
        format!("{:.1} giờ", self.playtime_hours)
    }

    pub fn meta_label(&self) -> String {
        format!("MC {} • {} GB RAM", self.version, self.ram_gb)
    }

    pub fn clamp_ram(&mut self) {
        self.ram_gb = self.ram_gb.clamp(MIN_RAM_GB, MAX_RAM_GB);
    }
}

pub const MIN_RAM_GB: u8 = 2;
pub const MAX_RAM_GB: u8 = 16;
pub const DEFAULT_RAM_GB: u8 = 6;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed_instances;

    #[test]
    fn ram_is_clamped_to_supported_range() {
        let mut inst = seed_instances().remove(0);
        inst.ram_gb = 1;
        inst.clamp_ram();
        assert_eq!(inst.ram_gb, MIN_RAM_GB);
        inst.ram_gb = 99;
        inst.clamp_ram();
        assert_eq!(inst.ram_gb, MAX_RAM_GB);
    }

    #[test]
    fn instance_roundtrips_through_json() {
        let mut inst = seed_instances().remove(0);
        inst.provider = "vanilla".into();
        let encoded = serde_json::to_string(&inst).unwrap();
        let decoded: Instance = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, inst);

        // Older instance JSON without `provider` falls back to the vanilla provider.
        let legacy: Instance = serde_json::from_str(
            r#"{ "id": "old", "name": "Old", "version": "1.20.1" }"#,
        )
        .unwrap();
        assert_eq!(legacy.provider, "vanilla");
        assert_eq!(legacy.loader, Loader::Vanilla);
        assert_eq!(legacy.ram_gb, DEFAULT_RAM_GB);
    }
}
