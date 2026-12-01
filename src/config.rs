use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub api_token: String,
    #[serde(default = "default_dark_mode")]
    pub dark_mode: bool,
}

fn default_dark_mode() -> bool {
    true
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        let proj = ProjectDirs::from("io", "cloudboard", "cloudboard")?;
        Some(proj.config_dir().join("config.json"))
    }

    pub fn load() -> Self {
        let mut cfg = Self::config_path()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|raw| serde_json::from_str::<AppConfig>(&raw).ok())
            .unwrap_or(Self {
                api_token: String::new(),
                dark_mode: true,
            });

        if cfg.api_token.trim().is_empty() {
            if let Ok(env_token) = std::env::var("CLOUDFLARE_API_TOKEN") {
                cfg.api_token = env_token;
            }
        }

        cfg
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path()
            .ok_or_else(|| "Could not determine OS config directory".to_string())?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
        }
        let body = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize config: {e}"))?;
        fs::write(&path, body).map_err(|e| format!("Failed to write config: {e}"))?;
        Ok(())
    }
}
