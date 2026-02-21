pub const LOG_FIELD_NAMES: [&str; 8] = [
    "timestamp",
    "thread",
    "module",
    "level",
    "run_id",
    "error_code",
    "message",
    "context",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub timestamp: String,
    pub thread: String,
    pub module: String,
    pub level: String,
    pub run_id: String,
    pub error_code: String,
    pub message: String,
    pub context: String,
}

impl LogEntry {
    pub fn to_kv_line(&self) -> String {
        format!(
            "timestamp={} thread={} module={} level={} run_id={} error_code={} message={} context={}",
            self.timestamp,
            self.thread,
            self.module,
            self.level,
            self.run_id,
            self.error_code,
            self.message,
            self.context
        )
    }
}
