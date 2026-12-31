use crate::{Account, AccountKind, Instance, Loader, LogEntry, LogLevel, Modpack, NewsItem};

/// Returns the built-in sample instances used as default seed data.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A new vector of sample [`Instance`] records covering Vanilla, Fabric, Forge and NeoForge.
///
/// # Examples
///
/// ```rust
/// let instances = less_core::seed_instances();
/// assert!(!instances.is_empty());
/// ```
pub fn seed_instances() -> Vec<Instance> {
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
            description: "Trải nghiệm sinh tồn nguyên bản tối ưu hóa hiệu năng cao. Đã cấu hình sẵn JVM flags cho độ trễ thấp và FPS ổn định.".into(),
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
            description: "Bộ modpack kết hợp Pokémon và Minecraft mượt mà trên nền tảng Fabric cùng gói tài nguyên 3D chất lượng cao.".into(),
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
            description: "Mở rộng thế giới Minecraft với hơn 250+ mod phiêu lưu, hầm ngục, boss mới và hệ thống nhiệm vụ phong phú.".into(),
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
            description: "All the Mods 10 — Tổ hợp công nghệ, phép thuật và tự động hóa quy mô lớn dành cho phiên bản Minecraft mới nhất.".into(),
            jvm_args: String::new(),
            game_args: String::new(),
        },
    ]
}

/// Returns the built-in sample modpacks used as default seed data.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A new vector of sample [`Modpack`] records.
///
/// # Examples
///
/// ```rust
/// let packs = less_core::seed_modpacks();
/// assert!(!packs.is_empty());
/// ```
pub fn seed_modpacks() -> Vec<Modpack> {
    vec![
        Modpack {
            name: "Fabulously Optimized".into(),
            loader: Loader::Fabric,
            version: "1.21.4".into(),
            downloads: "14.2M".into(),
            description: "Tối ưu FPS, hỗ trợ shaders và tính năng tương tự OptiFine.".into(),
            performance: true,
        },
        Modpack {
            name: "Cobblemon Official".into(),
            loader: Loader::Fabric,
            version: "1.20.1".into(),
            downloads: "8.7M".into(),
            description: "Bản modpack chính thức của dự án Cobblemon.".into(),
            performance: false,
        },
        Modpack {
            name: "All the Mods 10".into(),
            loader: Loader::NeoForge,
            version: "1.21.1".into(),
            downloads: "5.1M".into(),
            description: "Tổng hợp hơn 400 mod công nghệ & phép thuật đỉnh cao.".into(),
            performance: false,
        },
        Modpack {
            name: "Better MC [FORGE]".into(),
            loader: Loader::Forge,
            version: "1.20.1".into(),
            downloads: "11.4M".into(),
            description: "Minecraft đúng nghĩa nâng cấp với hàng chục biome mới.".into(),
            performance: false,
        },
        Modpack {
            name: "Create: Astral".into(),
            loader: Loader::Fabric,
            version: "1.18.2".into(),
            downloads: "2.9M".into(),
            description: "Chế tạo máy móc và du hành vũ trụ xoay quanh mod Create.".into(),
            performance: false,
        },
        Modpack {
            name: "Prominence II RPG".into(),
            loader: Loader::Fabric,
            version: "1.20.1".into(),
            downloads: "6.3M".into(),
            description: "Trải nghiệm nhập vai RPG với cây kỹ năng và chiến đấu.".into(),
            performance: false,
        },
    ]
}

/// Returns the built-in sample accounts used as default seed data.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A new vector of sample [`Account`] records.
///
/// # Examples
///
/// ```rust
/// let accounts = less_core::seed_accounts();
/// assert_eq!(accounts.len(), 2);
/// ```
pub fn seed_accounts() -> Vec<Account> {
    vec![
        Account {
            id: "acc-1".into(),
            username: "Steve_VN".into(),
            kind: AccountKind::Microsoft,
            uuid: "8667ba71-b85a-4004-af54-457a9734eed7".into(),
        },
        Account {
            id: "acc-2".into(),
            username: "Alex_Builder".into(),
            kind: AccountKind::Offline,
            uuid: "offline-0000-0000-0000-000000000001".into(),
        },
    ]
}

/// Returns the built-in sample news items used as default seed data.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A new vector of sample [`NewsItem`] entries.
///
/// # Examples
///
/// ```rust
/// let news = less_core::seed_news();
/// assert!(!news.is_empty());
/// ```
pub fn seed_news() -> Vec<NewsItem> {
    vec![
        NewsItem {
            title: "Minecraft 1.21.4 — The Garden Awakens".into(),
            tag: "MỚI".into(),
            body: "Khám phá Pale Garden, đối mặt với Creaking và thu thập vật liệu xây dựng mới. Đã hỗ trợ sẵn trong Less Launcher.".into(),
        },
        NewsItem {
            title: "Tối ưu hóa Fabric Loader 0.16.9".into(),
            tag: "2 ngày trước".into(),
            body: "Giảm 18% thời gian khởi động cho các bản modpack lớn như Better MC 4 và Cobblemon.".into(),
        },
    ]
}

/// Returns the built-in sample log entries used as default seed data.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A new vector of sample [`LogEntry`] lines.
///
/// # Examples
///
/// ```rust
/// let logs = less_core::seed_logs();
/// assert!(!logs.is_empty());
/// ```
pub fn seed_logs() -> Vec<LogEntry> {
    vec![
        LogEntry { level: LogLevel::Info, time: "17:01:02".into(), message: "[LessLauncher] Initializing desktop UI v0.0.1-alpha...".into() },
        LogEntry { level: LogLevel::Info, time: "17:01:03".into(), message: "[System] Detected OpenJDK 21.0.5 LTS (64-bit)".into() },
        LogEntry { level: LogLevel::Warn, time: "17:01:04".into(), message: "[Auth] Using local session (Mock Mode).".into() },
    ]
}
