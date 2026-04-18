use std::collections::HashMap;
use uuid::Uuid;

/// Represents a single browser tab's state.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Tab {
    pub id: String,
    pub url: String,
    pub title: String,
    pub loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub active: bool,
    #[serde(skip)]
    pub history: Vec<String>,
    #[serde(skip)]
    pub history_index: i32,
}

impl Tab {
    fn new(url: &str) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            url: url.to_string(),
            title: "New Tab".to_string(),
            loading: false,
            can_go_back: false,
            can_go_forward: false,
            active: false,
            history: vec![url.to_string()],
            history_index: 0,
        }
    }
}

/// Manages all open tabs and tracks which one is active.
pub struct TabManager {
    tabs: HashMap<String, Tab>,
    active_tab_id: Option<String>,
    /// Insertion order so we can iterate in order.
    order: Vec<String>,
}

impl TabManager {
    pub fn new() -> Self {
        Self {
            tabs: HashMap::new(),
            active_tab_id: None,
            order: Vec::new(),
        }
    }

    /// Create a new tab and make it active. Returns the new tab's ID.
    pub fn create_tab(&mut self, url: Option<&str>) -> String {
        let url = url.unwrap_or("https://www.google.com");
        let mut tab = Tab::new(url);
        tab.active = true;

        // Deactivate current
        if let Some(ref current_id) = self.active_tab_id {
            if let Some(t) = self.tabs.get_mut(current_id) {
                t.active = false;
            }
        }

        let id = tab.id.clone();
        self.active_tab_id = Some(id.clone());
        self.order.push(id.clone());
        self.tabs.insert(id.clone(), tab);
        id
    }

    /// Close a tab. Returns the ID of the tab to switch to (if any).
    pub fn close_tab(&mut self, tab_id: &str) -> Option<String> {
        self.tabs.remove(tab_id);
        self.order.retain(|id| id != tab_id);

        if self.active_tab_id.as_deref() == Some(tab_id) {
            // Switch to last remaining tab, or create a new one
            if let Some(next_id) = self.order.last().cloned() {
                self.active_tab_id = Some(next_id.clone());
                if let Some(t) = self.tabs.get_mut(&next_id) {
                    t.active = true;
                }
                Some(next_id)
            } else {
                // No tabs left — create a fresh one
                let new_id = self.create_tab(None);
                Some(new_id)
            }
        } else {
            self.active_tab_id.clone()
        }
    }

    /// Switch to a given tab. Returns its current URL.
    pub fn switch_tab(&mut self, tab_id: &str) -> Option<String> {
        // Deactivate current
        if let Some(ref current_id) = self.active_tab_id {
            if let Some(t) = self.tabs.get_mut(current_id) {
                t.active = false;
            }
        }
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            tab.active = true;
            self.active_tab_id = Some(tab_id.to_string());
            Some(tab.url.clone())
        } else {
            None
        }
    }

    /// Navigate the active (or specified) tab to a new URL.
    pub fn navigate(&mut self, tab_id: &str, url: &str) -> Option<String> {
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            // Truncate forward history
            let idx = tab.history_index as usize;
            tab.history.truncate(idx + 1);
            tab.history.push(url.to_string());
            tab.history_index += 1;
            tab.url = url.to_string();
            tab.can_go_back = tab.history_index > 0;
            tab.can_go_forward = false;
            tab.loading = true;
            Some(url.to_string())
        } else {
            None
        }
    }

    /// Go back in the active tab's history.
    pub fn go_back(&mut self, tab_id: &str) -> Option<String> {
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            if tab.history_index > 0 {
                tab.history_index -= 1;
                let url = tab.history[tab.history_index as usize].clone();
                tab.url = url.clone();
                tab.can_go_back = tab.history_index > 0;
                tab.can_go_forward = (tab.history_index as usize) < tab.history.len() - 1;
                return Some(url);
            }
        }
        None
    }

    /// Go forward in the active tab's history.
    pub fn go_forward(&mut self, tab_id: &str) -> Option<String> {
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            if (tab.history_index as usize) < tab.history.len() - 1 {
                tab.history_index += 1;
                let url = tab.history[tab.history_index as usize].clone();
                tab.url = url.clone();
                tab.can_go_back = tab.history_index > 0;
                tab.can_go_forward = (tab.history_index as usize) < tab.history.len() - 1;
                return Some(url);
            }
        }
        None
    }

    /// Mark the active tab as done loading, update its title/URL.
    pub fn update_tab_info(&mut self, tab_id: &str, url: &str, title: &str) {
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            tab.url = url.to_string();
            tab.title = if title.is_empty() {
                "New Tab".to_string()
            } else {
                title.to_string()
            };
            tab.loading = false;
        }
    }

    /// Get all tabs in insertion order.
    pub fn get_tabs(&self) -> Vec<&Tab> {
        self.order
            .iter()
            .filter_map(|id| self.tabs.get(id))
            .collect()
    }

    /// Get the active tab's ID.
    pub fn active_tab_id(&self) -> Option<&str> {
        self.active_tab_id.as_deref()
    }

    /// Get the active tab's URL.
    pub fn active_url(&self) -> Option<String> {
        self.active_tab_id
            .as_ref()
            .and_then(|id| self.tabs.get(id))
            .map(|t| t.url.clone())
    }
}
