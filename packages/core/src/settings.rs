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
