use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserSettings {
    // General
    pub homepage: String,
    pub new_tab_page: String,     // "homepage" | "blank" | "speed-dial"
    pub startup_behavior: String, // "last-session" | "homepage" | "blank"

    // Search
    pub search_engine: String, // "google" | "duckduckgo" | "bing" | "brave" | "startpage"

    // Appearance
    pub theme: String,    // "dark" | "light" | "system"
    pub font_size: String, // "small" | "medium" | "large"
    pub show_bookmarks_bar: bool,

    // Privacy & Security
    pub block_ads: bool,
    pub force_https: bool,
    pub block_third_party_cookies: bool,
    pub send_do_not_track: bool,
    pub block_fingerprinting: bool,

    // Downloads
    pub download_path: String,
    pub ask_before_download: bool,

    // Content
    pub default_zoom: u32,
    pub javascript: bool,
    pub images: bool,
    pub notifications: bool,
    pub popups: bool,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        let download_path = dirs::download_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .to_string_lossy()
            .to_string();

        Self {
            homepage: "https://www.google.com".into(),
            new_tab_page: "speed-dial".into(),
            startup_behavior: "homepage".into(),
            search_engine: "google".into(),
            theme: "dark".into(),
            font_size: "medium".into(),
            show_bookmarks_bar: false,
            block_ads: true,
            force_https: true,
            block_third_party_cookies: true,
            send_do_not_track: true,
            block_fingerprinting: false,
            download_path,
            ask_before_download: true,
            default_zoom: 100,
            javascript: true,
            images: true,
            notifications: false,
            popups: false,
        }
    }
}

impl BrowserSettings {
    /// Returns the path to the settings JSON file.
    fn config_path() -> PathBuf {
        let mut p = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        p.push("bennerdo-browser");
        fs::create_dir_all(&p).ok();
        p.push("settings.json");
        p
    }

    /// Load settings from disk, falling back to defaults.
    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(data) = fs::read_to_string(&path) {
                if let Ok(settings) = serde_json::from_str::<BrowserSettings>(&data) {
                    return settings;
                }
            }
        }
        Self::default()
    }

    /// Persist current settings to disk.
    pub fn save(&self) {
        let path = Self::config_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            fs::write(path, json).ok();
        }
    }

    /// Apply a partial JSON update (merge fields).
    pub fn apply_partial(&mut self, partial: &serde_json::Value) {
        if let Ok(mut base) = serde_json::to_value(&*self) {
            if let serde_json::Value::Object(ref map) = partial {
                if let serde_json::Value::Object(ref mut base_map) = base {
                    for (k, v) in map {
                        base_map.insert(k.clone(), v.clone());
                    }
                }
            }
            if let Ok(merged) = serde_json::from_value::<BrowserSettings>(base) {
                *self = merged;
            }
        }
        self.save();
    }

    /// Build the search URL for a given query.
    pub fn search_url(&self, query: &str) -> String {
        let encoded = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("q", query)
            .finish();
        let base = match self.search_engine.as_str() {
            "duckduckgo" => "https://duckduckgo.com/?",
            "bing" => "https://www.bing.com/search?",
            "brave" => "https://search.brave.com/search?",
            "startpage" => "https://www.startpage.com/search?",
            _ => "https://www.google.com/search?",
        };
        format!("{}{}", base, encoded)
    }

    /// Reset to defaults and save.
    pub fn reset(&mut self) {
        *self = Self::default();
        self.save();
    }
}
