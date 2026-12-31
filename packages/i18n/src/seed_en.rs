use less_core::{Instance, Loader, Modpack, NewsItem};

/// Returns the English sample instance records.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A new vector of English [`Instance`] seed data.
///
/// # Examples
///
/// ```rust,ignore
/// let instances = seed_en::instances();
/// ```
pub fn instances() -> Vec<Instance> {
    let now = less_date::now_unix();
    let ago = |seconds: i64| less_date::format_unix(now - seconds);
    vec![
        Instance {
            id: "vanilla-1214".into(),
            name: "Vanilla SMP 1.21.4".into(),
            version: "1.21.4".into(),
            loader: Loader::Vanilla,
            loader_version: None,
            provider: "vanilla".into(),
            ram_gb: 6,
            playtime_hours: 42.5,
            last_played: ago(0),
            description: "The original survival experience, tuned for high performance. JVM flags are preconfigured for low latency and steady FPS.".into(),
            jvm_args: String::new(),
            game_args: String::new(),
        },
        Instance {
            id: "fabric-cobblemon".into(),
            name: "Fabric Cobblemon".into(),
            version: "1.20.1".into(),
            loader: Loader::Fabric,
            loader_version: Some("0.16.9".into()),
            provider: "fabric".into(),
            ram_gb: 8,
            playtime_hours: 118.2,
            last_played: ago(86_400),
            description: "A smooth blend of Pokémon and Minecraft on Fabric with a high-quality 3D resource pack.".into(),
            jvm_args: String::new(),
            game_args: String::new(),
        },
        Instance {
            id: "better-mc-4".into(),
            name: "Better MC 4".into(),
            version: "1.20.1".into(),
            loader: Loader::Forge,
            loader_version: None,
            provider: "forge".into(),
            ram_gb: 10,
            playtime_hours: 24.0,
            last_played: ago(3 * 86_400),
            description: "Expand Minecraft with 250+ adventure mods, dungeons, new bosses and a rich quest system.".into(),
            jvm_args: String::new(),
            game_args: String::new(),
        },
        Instance {
            id: "atm10".into(),
            name: "ATM10".into(),
            version: "1.21.1".into(),
            loader: Loader::NeoForge,
            loader_version: None,
            provider: "neoforge".into(),
            ram_gb: 12,
            playtime_hours: 9.4,
            last_played: ago(7 * 86_400),
            description: "All the Mods 10 — a large-scale mix of tech, magic and automation for the latest Minecraft version.".into(),
            jvm_args: String::new(),
            game_args: String::new(),
        },
    ]
}

/// Returns the English sample modpack records.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A new vector of English [`Modpack`] seed data.
///
/// # Examples
///
/// ```rust,ignore
/// let modpacks = seed_en::modpacks();
/// ```
pub fn modpacks() -> Vec<Modpack> {
    vec![
        Modpack {
            name: "Fabulously Optimized".into(),
            loader: Loader::Fabric,
            version: "1.21.4".into(),
            downloads: "14.2M".into(),
            description: "FPS boost, shader support and OptiFine-like features.".into(),
            performance: true,
        },
        Modpack {
            name: "Cobblemon Official".into(),
            loader: Loader::Fabric,
            version: "1.20.1".into(),
            downloads: "8.7M".into(),
            description: "The official modpack of the Cobblemon project.".into(),
            performance: false,
        },
        Modpack {
            name: "All the Mods 10".into(),
            loader: Loader::NeoForge,
            version: "1.21.1".into(),
            downloads: "5.1M".into(),
            description: "Over 400 of the best tech & magic mods combined.".into(),
            performance: false,
        },
        Modpack {
            name: "Better MC [FORGE]".into(),
            loader: Loader::Forge,
            version: "1.20.1".into(),
            downloads: "11.4M".into(),
            description: "Minecraft done right, upgraded with dozens of new biomes.".into(),
            performance: false,
        },
        Modpack {
            name: "Create: Astral".into(),
            loader: Loader::Fabric,
            version: "1.18.2".into(),
            downloads: "2.9M".into(),
            description: "Build machines and travel to space around the Create mod.".into(),
            performance: false,
        },
        Modpack {
            name: "Prominence II RPG".into(),
            loader: Loader::Fabric,
            version: "1.20.1".into(),
            downloads: "6.3M".into(),
            description: "An RPG adventure with skill trees and tactical combat.".into(),
            performance: false,
        },
    ]
}

/// Returns the English sample news items.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A new vector of English [`NewsItem`] seed data.
///
/// # Examples
///
/// ```rust,ignore
/// let news = seed_en::news();
/// ```
pub fn news() -> Vec<NewsItem> {
    vec![
        NewsItem {
            title: "Minecraft 1.21.4 — The Garden Awakens".into(),
            tag: "NEW".into(),
            body: "Explore the Pale Garden, face the Creaking and collect new building materials. Ready in Less Launcher.".into(),
        },
        NewsItem {
            title: "Fabric Loader 0.16.9 optimization".into(),
            tag: "2 days ago".into(),
            body: "18% faster startup for large modpacks like Better MC 4 and Cobblemon.".into(),
        },
    ]
}
