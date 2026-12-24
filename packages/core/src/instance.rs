use crate::Loader;

#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub version: String,
    pub loader: Loader,
    pub ram_gb: u8,
    pub playtime_hours: f32,
    pub last_played: String,
    pub description: String,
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
}
