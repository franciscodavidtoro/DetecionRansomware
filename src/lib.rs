pub mod config;
pub mod detector_comportamiento;
pub mod detector_pid;
pub mod logger;
pub mod monitor_fs;
pub mod monitor_proc;
pub mod motor_decision;
pub mod notificador;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FileEventType {
    Created,
    Modified,
    Renamed,
    Deleted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEvent {
    pub path: String,
    pub event: FileEventType,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub user: Option<String>,
    pub exe_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suspicion {
    pub reason: String,
    pub affected: Vec<String>,
    pub timestamp: DateTime<Utc>,
}
