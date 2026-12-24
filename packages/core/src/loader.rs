use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Loader {
    #[default]
    Vanilla,
    Fabric,
    Forge,
    NeoForge,
}

impl Loader {
    pub const ALL: [Loader; 4] = [Loader::Vanilla, Loader::Fabric, Loader::Forge, Loader::NeoForge];

    pub const fn label(self) -> &'static str {
        match self {
            Loader::Vanilla => "Vanilla",
            Loader::Fabric => "Fabric",
            Loader::Forge => "Forge",
            Loader::NeoForge => "NeoForge",
        }
    }

    pub const fn next(self) -> Loader {
        match self {
            Loader::Vanilla => Loader::Fabric,
            Loader::Fabric => Loader::Forge,
            Loader::Forge => Loader::NeoForge,
            Loader::NeoForge => Loader::Vanilla,
        }
    }
}

impl fmt::Display for Loader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loader_cycles_through_all_variants() {
        let mut l = Loader::Vanilla;
        for _ in 0..4 {
            l = l.next();
        }
        assert_eq!(l, Loader::Vanilla);
        assert_eq!(Loader::NeoForge.label(), "NeoForge");
    }
}
