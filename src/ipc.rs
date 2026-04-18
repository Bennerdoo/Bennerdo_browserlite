use serde::{Deserialize, Serialize};

/// Commands sent from the JS frontend to the Rust backend.
#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", content = "args")]
pub enum IpcCommand {
    // Tab management
    CreateTab { url: Option<String> },
    CloseTab { tab_id: String },
    SwitchTab { tab_id: String },
    GetTabs,

    // Navigation
    Navigate { tab_id: String, url: String },
    GoBack { tab_id: String },
    GoForward { tab_id: String },
    Reload { tab_id: String },

    // Navigation event from content webview
    PageLoaded { url: String, title: String },

    // Privacy
    GetPrivacyStats,

    // Settings
    GetSettings,
    SetSetting { key: String, value: serde_json::Value },
    SetSettings { updates: serde_json::Value },
    ResetSettings,
    GetSearchUrl { query: String },

    // Window controls
    WindowMinimize,
    WindowMaximize,
    WindowClose,
}

/// Responses sent from Rust back to the JS frontend.
#[derive(Debug, Serialize)]
#[serde(tag = "type", content = "data")]
pub enum IpcResponse {
    Tabs(Vec<TabInfo>),
    TabCreated { tab_id: String },
    TabSwitched { url: String },
    NavigateTo { url: String },
    PrivacyStats(PrivacyStatsInfo),
    Settings(serde_json::Value),
    SearchUrl { url: String },
    Ok,
    Error { message: String },
}

#[derive(Debug, Serialize)]
pub struct TabInfo {
    pub id: String,
    pub url: String,
    pub title: String,
    pub loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct PrivacyStatsInfo {
    pub ads_blocked: u32,
    pub trackers_blocked: u32,
    pub https_upgrades: u32,
}

impl IpcResponse {
    /// Serialize to a JS callback string: `window.__ipcCallback(JSON)`
    pub fn to_js_callback(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_else(|_| "{}".into());
        format!("window.__ipcReceive({})", json)
    }
}
