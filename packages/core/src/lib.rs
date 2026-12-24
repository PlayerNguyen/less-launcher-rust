//! Pure domain model for Less Launcher. No UI, no I/O, no Rune dependency.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Loader {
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
    pub fn matches(&self, filter: ModpackFilter) -> bool {
        match filter {
            ModpackFilter::All => true,
            ModpackFilter::Loader(loader) => self.loader == loader,
            ModpackFilter::Performance => self.performance,
        }
    }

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountKind {
    Microsoft,
    Offline,
}

impl AccountKind {
    pub const fn label(self) -> &'static str {
        match self {
            AccountKind::Microsoft => "Microsoft",
            AccountKind::Offline => "Offline",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    pub username: String,
    pub kind: AccountKind,
    pub uuid: String,
}

impl Account {
    pub fn initials(&self) -> String {
        initials_of(&self.username)
    }

    pub fn short_uuid(&self) -> String {
        let end = self.uuid.len().min(13);
        format!("{}...", &self.uuid[..end])
    }

    pub fn offline(id: u32, username: &str) -> Account {
        let name = username.trim();
        let username = if name.is_empty() {
            format!("Player_{id:03}")
        } else {
            name.to_string()
        };
        Account {
            id: format!("acc-offline-{id}"),
            uuid: format!("offline-{id:08}-0000-0000-0000-000000000000"),
            username,
            kind: AccountKind::Offline,
        }
    }
}

pub fn initials_of(name: &str) -> String {
    let mut chars = name.chars().filter(|c| c.is_alphanumeric());
    let first = chars.next().unwrap_or('?');
    let second = chars.next().unwrap_or(first);
    let mut out = String::new();
    out.extend([first.to_ascii_uppercase(), second.to_ascii_uppercase()]);
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsernameError {
    Empty,
    Length,
    Characters,
}

impl UsernameError {
    pub const fn message(self) -> &'static str {
        match self {
            UsernameError::Empty => "Vui lòng nhập username.",
            UsernameError::Length => "Username phải có từ 3 đến 16 ký tự.",
            UsernameError::Characters => "Username chỉ được gồm chữ cái, chữ số và dấu gạch dưới.",
        }
    }
}

/// Minecraft-style offline username: 3-16 ASCII letters, digits or underscores.
pub fn validate_username(name: &str) -> Result<(), UsernameError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(UsernameError::Empty);
    }
    let len = name.chars().count();
    if !(3..=16).contains(&len) {
        return Err(UsernameError::Length);
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(UsernameError::Characters);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub const fn label(self) -> &'static str {
        match self {
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogFilter {
    All,
    Info,
    Warn,
    Error,
}

impl LogFilter {
    pub const ALL: [LogFilter; 4] = [LogFilter::All, LogFilter::Info, LogFilter::Warn, LogFilter::Error];

    pub const fn label(self) -> &'static str {
        match self {
            LogFilter::All => "ALL",
            LogFilter::Info => "INFO",
            LogFilter::Warn => "WARN",
            LogFilter::Error => "ERROR",
        }
    }

    pub fn accepts(self, level: LogLevel) -> bool {
        match self {
            LogFilter::All => true,
            LogFilter::Info => level == LogLevel::Info,
            LogFilter::Warn => level == LogLevel::Warn,
            LogFilter::Error => level == LogLevel::Error,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEntry {
    pub level: LogLevel,
    pub time: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewsItem {
    pub title: String,
    pub tag: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppSettings {
    pub java_path: String,
    pub width: u32,
    pub height: u32,
    pub jvm_args: String,
    pub auto_open_console: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        AppSettings {
            java_path: "/usr/lib/jvm/java-21-openjdk/bin/java".into(),
            width: 1280,
            height: 720,
            jvm_args: "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200 -XX:+UnlockExperimentalVMOptions".into(),
            auto_open_console: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Home,
    Instances,
    Discover,
    Accounts,
    Console,
    Settings,
}

impl Nav {
    pub const fn key(self) -> &'static str {
        match self {
            Nav::Home => "home",
            Nav::Instances => "instances",
            Nav::Discover => "discover",
            Nav::Accounts => "accounts",
            Nav::Console => "console",
            Nav::Settings => "settings",
        }
    }
}

pub fn seed_instances() -> Vec<Instance> {
    vec![
        Instance {
            id: "vanilla-1214".into(),
            name: "Vanilla SMP 1.21.4".into(),
            version: "1.21.4".into(),
            loader: Loader::Vanilla,
            ram_gb: 6,
            playtime_hours: 42.5,
            last_played: "Hôm nay".into(),
            description: "Trải nghiệm sinh tồn nguyên bản tối ưu hóa hiệu năng cao. Đã cấu hình sẵn JVM flags cho độ trễ thấp và FPS ổn định.".into(),
        },
        Instance {
            id: "fabric-cobblemon".into(),
            name: "Fabric Cobblemon".into(),
            version: "1.20.1".into(),
            loader: Loader::Fabric,
            ram_gb: 8,
            playtime_hours: 118.2,
            last_played: "Hôm qua".into(),
            description: "Bộ modpack kết hợp Pokémon và Minecraft mượt mà trên nền tảng Fabric cùng gói tài nguyên 3D chất lượng cao.".into(),
        },
        Instance {
            id: "better-mc-4".into(),
            name: "Better MC 4".into(),
            version: "1.20.1".into(),
            loader: Loader::Forge,
            ram_gb: 10,
            playtime_hours: 24.0,
            last_played: "3 ngày trước".into(),
            description: "Mở rộng thế giới Minecraft với hơn 250+ mod phiêu lưu, hầm ngục, boss mới và hệ thống nhiệm vụ phong phú.".into(),
        },
        Instance {
            id: "atm10".into(),
            name: "ATM10".into(),
            version: "1.21.1".into(),
            loader: Loader::NeoForge,
            ram_gb: 12,
            playtime_hours: 9.4,
            last_played: "Tuần trước".into(),
            description: "All the Mods 10 — Tổ hợp công nghệ, phép thuật và tự động hóa quy mô lớn dành cho phiên bản Minecraft mới nhất.".into(),
        },
    ]
}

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

pub fn seed_logs() -> Vec<LogEntry> {
    vec![
        LogEntry { level: LogLevel::Info, time: "17:01:02".into(), message: "[LessLauncher] Initializing desktop UI v0.4.2-alpha...".into() },
        LogEntry { level: LogLevel::Info, time: "17:01:03".into(), message: "[System] Detected OpenJDK 21.0.5 LTS (64-bit)".into() },
        LogEntry { level: LogLevel::Warn, time: "17:01:04".into(), message: "[Auth] Using local session (Mock Mode).".into() },
    ]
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

    #[test]
    fn initials_use_first_two_alphanumeric_characters() {
        assert_eq!(initials_of("Steve_VN"), "ST");
        assert_eq!(initials_of("alex"), "AL");
        assert_eq!(initials_of(""), "??");
    }

    #[test]
    fn offline_account_falls_back_to_generated_name() {
        let acc = Account::offline(7, "   ");
        assert_eq!(acc.username, "Player_007");
        assert_eq!(acc.kind, AccountKind::Offline);
        assert_eq!(acc.initials(), "PL");
    }

    #[test]
    fn modpack_filters_match_loader_and_performance() {
        let packs = seed_modpacks();
        assert_eq!(packs.iter().filter(|m| m.matches(ModpackFilter::Loader(Loader::Fabric))).count(), 4);
        assert_eq!(packs.iter().filter(|m| m.matches(ModpackFilter::Performance)).count(), 1);
        assert!(packs[0].matches_query("fps"));
        assert!(!packs[0].matches_query("forge"));
    }

    #[test]
    fn log_filter_accepts_matching_levels() {
        assert!(LogFilter::All.accepts(LogLevel::Error));
        assert!(LogFilter::Warn.accepts(LogLevel::Warn));
        assert!(!LogFilter::Info.accepts(LogLevel::Warn));
    }

    #[test]
    fn username_validation_accepts_minecraft_style_names() {
        assert_eq!(validate_username("Steve_VN"), Ok(()));
        assert_eq!(validate_username("Miner01"), Ok(()));
        assert_eq!(validate_username("   "), Err(UsernameError::Empty));
        assert_eq!(validate_username("ab"), Err(UsernameError::Length));
        assert_eq!(validate_username("this_name_is_too_long"), Err(UsernameError::Length));
        assert_eq!(validate_username("bad name"), Err(UsernameError::Characters));
        assert_eq!(validate_username("tiếngViệt"), Err(UsernameError::Characters));
    }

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
