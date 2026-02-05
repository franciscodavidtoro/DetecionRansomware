use crate::{ProcessInfo, Suspicion};
use chrono::Utc;
use serde_json::json;
use std::fs::{create_dir_all, File, OpenOptions};
use std::io::Write;

#[derive(Clone)]
pub struct Logger {
    file: std::sync::Arc<std::sync::Mutex<File>>,
}

impl Logger {
    pub fn new(cfg: &crate::config::Config) -> anyhow::Result<Self> {
        if let Some(parent) = cfg.log_path.parent() {
            create_dir_all(parent)?;
        }
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&cfg.log_path)?;
        Ok(Self { file: std::sync::Arc::new(std::sync::Mutex::new(file)) })
    }

    pub fn info(&self, msg: &str) -> anyhow::Result<()> {
        self.write("info", msg, None)
    }

    pub fn alert(&self, suspicion: &Suspicion) -> anyhow::Result<()> {
        let payload = json!({
            "level": "alert",
            "reason": suspicion.reason,
            "affected": suspicion.affected,
            "timestamp": suspicion.timestamp,
        });
        let mut f = self.file.lock().unwrap();
        writeln!(f, "{}", serde_json::to_string(&payload)?)?;
        Ok(())
    }

    fn write(&self, level: &str, msg: &str, _proc: Option<&ProcessInfo>) -> anyhow::Result<()> {
        let payload = json!({
            "level": level,
            "message": msg,
            "timestamp": Utc::now(),
        });
        let mut f = self.file.lock().unwrap();
        writeln!(f, "{}", serde_json::to_string(&payload)?)?;
        Ok(())
    }
}
