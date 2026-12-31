use crate::Loader;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModpackFilter {
    All,
    Loader(Loader),
    Performance,
}

impl ModpackFilter {
    pub const ALL: [ModpackFilter; 5] = [
        ModpackFilter::All,
        ModpackFilter::Loader(Loader::Fabric),
        ModpackFilter::Loader(Loader::Forge),
        ModpackFilter::Loader(Loader::NeoForge),
        ModpackFilter::Performance,
    ];

    /// Returns the display label for this modpack filter.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A localized label such as `Tất cả`, `Fabric` or `Tối ưu FPS`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// assert_eq!(less_core::ModpackFilter::All.label(), "Tất cả");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            ModpackFilter::All => "Tất cả",
            ModpackFilter::Loader(Loader::Fabric) => "Fabric",
            ModpackFilter::Loader(Loader::Forge) => "Forge",
            ModpackFilter::Loader(Loader::NeoForge) => "NeoForge",
            ModpackFilter::Loader(Loader::Vanilla) => "Vanilla",
            ModpackFilter::Performance => "Tối ưu FPS",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Modpack {
    pub name: String,
    pub loader: Loader,
    pub version: String,
    pub downloads: String,
    pub description: String,
    pub performance: bool,
}

impl Modpack {
    /// Checks whether this modpack satisfies the given filter.
    ///
    /// # Arguments
    ///
    /// * `filter` - Modpack filter to test against.
    ///
    /// # Returns
    ///
    /// `true` when the pack matches the filter's loader or performance flag.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let visible = pack.matches(ModpackFilter::Loader(Loader::Fabric));
    /// ```
    pub fn matches(&self, filter: ModpackFilter) -> bool {
        match filter {
            ModpackFilter::All => true,
            ModpackFilter::Loader(loader) => self.loader == loader,
            ModpackFilter::Performance => self.performance,
        }
    }

    /// Checks whether this modpack matches a case-insensitive search query.
    ///
    /// # Arguments
    ///
    /// * `query` - Search text matched against name, loader label and description; empty queries
    ///   match everything.
    ///
    /// # Returns
    ///
    /// `true` when any searchable field contains the trimmed lowercase query.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// assert!(pack.matches_query("fps"));
    /// ```
    pub fn matches_query(&self, query: &str) -> bool {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return true;
        }
        self.name.to_lowercase().contains(&needle)
            || self.loader.label().to_lowercase().contains(&needle)
            || self.description.to_lowercase().contains(&needle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed_modpacks;

    #[test]
    fn modpack_filters_match_loader_and_performance() {
        let packs = seed_modpacks();
        assert_eq!(packs.iter().filter(|m| m.matches(ModpackFilter::Loader(Loader::Fabric))).count(), 4);
        assert_eq!(packs.iter().filter(|m| m.matches(ModpackFilter::Performance)).count(), 1);
        assert!(packs[0].matches_query("fps"));
        assert!(!packs[0].matches_query("forge"));
    }
}
