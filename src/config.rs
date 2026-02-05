use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub log_path: PathBuf,
    pub sensitivity: u8,
}

impl Config {
    pub fn load_default() -> anyhow::Result<Self> {
        // For demo purposes we return a simple default. In production read from toml/yaml.
        Ok(Self {
            log_path: PathBuf::from("logs/ransom_detector.log"),
            sensitivity: 5,
        })
    }
}
