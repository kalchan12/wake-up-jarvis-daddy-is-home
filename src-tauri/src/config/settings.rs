use serde::{Deserialize, Serialize};

/// Application configuration loaded from a JSON file.
/// All settings are user-configurable and persisted on disk.
/// TODO: Implement file-based load/save with a watcher for hot-reload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub ai_provider: String,
    pub api_key: Option<String>,
    pub voice_enabled: bool,
    pub wake_word: String,
    pub default_browser: String,
    pub theme: String,
    pub language: String,
    pub logging_level: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ai_provider: "opencode".into(),
            api_key: None,
            voice_enabled: false,
            wake_word: "jarvis".into(),
            default_browser: "xdg-open".into(),
            theme: "dark".into(),
            language: "en".into(),
            logging_level: "info".into(),
        }
    }
}

impl Settings {
    const CONFIG_PATH: &'static str = "jarvis_config.json";

    /// Load settings from the config file, or return defaults if not found.
    pub fn load() -> Option<Self> {
        let path = std::path::Path::new(Self::CONFIG_PATH);
        if path.exists() {
            match std::fs::read_to_string(path) {
                Ok(content) => serde_json::from_str(&content).ok(),
                Err(_) => None,
            }
        } else {
            None
        }
    }

    /// Save current settings to the config file.
    pub fn save(&self) -> Result<(), String> {
        let content = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(Self::CONFIG_PATH, content).map_err(|e| e.to_string())
    }
}
