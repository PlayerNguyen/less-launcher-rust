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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_filter_accepts_matching_levels() {
        assert!(LogFilter::All.accepts(LogLevel::Error));
        assert!(LogFilter::Warn.accepts(LogLevel::Warn));
        assert!(!LogFilter::Info.accepts(LogLevel::Warn));
    }
}
