use crate::{Account, AccountKind, Instance, Loader, LogEntry, LogLevel, Modpack, NewsItem};

pub fn seed_instances() -> Vec<Instance> {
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
            last_played: "Hôm nay".into(),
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
            last_played: "Hôm qua".into(),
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
            last_played: "3 ngày trước".into(),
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
            last_played: "Tuần trước".into(),
            description: "All the Mods 10 — Tổ hợp công nghệ, phép thuật và tự động hóa quy mô lớn dành cho phiên bản Minecraft mới nhất.".into(),
            jvm_args: String::new(),
            game_args: String::new(),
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
            access_token: String::new(),
            refresh_token: String::new(),
            xuid: String::new(),
            client_id: String::new(),
            token_expires_at: 0,
        },
        Account {
            id: "acc-2".into(),
            username: "Alex_Builder".into(),
            kind: AccountKind::Offline,
            uuid: "offline-0000-0000-0000-000000000001".into(),
            access_token: String::new(),
            refresh_token: String::new(),
            xuid: String::new(),
            client_id: String::new(),
            token_expires_at: 0,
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
        LogEntry { level: LogLevel::Info, time: "17:01:02".into(), message: "[LessLauncher] Initializing desktop UI v0.0.1-alpha...".into() },
        LogEntry { level: LogLevel::Info, time: "17:01:03".into(), message: "[System] Detected OpenJDK 21.0.5 LTS (64-bit)".into() },
        LogEntry { level: LogLevel::Warn, time: "17:01:04".into(), message: "[Auth] Using local session (Mock Mode).".into() },
    ]
}
