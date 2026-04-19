#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod ipc;
mod privacy_engine;
mod settings;
mod tab_manager;

use ipc::{IpcCommand, IpcResponse, PrivacyStatsInfo, TabInfo};
use privacy_engine::PrivacyEngine;
use settings::BrowserSettings;
use tab_manager::TabManager;

use std::cell::RefCell;
use std::rc::Rc;

use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

/// All shared app state.
struct AppState {
    tabs: TabManager,
    privacy: PrivacyEngine,
    settings: BrowserSettings,
}

fn main() -> wry::Result<()> {
    // Load settings
    let settings = BrowserSettings::load();
    let privacy = PrivacyEngine::new(settings.block_ads, settings.force_https);
    let mut tabs = TabManager::new();
    let first_tab_id = tabs.create_tab(Some(&settings.homepage));

    let state = Rc::new(RefCell::new(AppState {
        tabs,
        privacy,
        settings,
    }));

    // Build the event loop
    let event_loop = EventLoopBuilder::<String>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    // Create frameless window
    let window = WindowBuilder::new()
        .with_title("Bennerdo Browser")
        .with_inner_size(LogicalSize::new(1400.0, 900.0))
        .with_min_inner_size(LogicalSize::new(800.0, 600.0))
        .with_decorations(false)
        .build(&event_loop)
        .expect("Failed to create window");

    // Embed frontend assets
    let html = include_str!("../frontend/index.html");
    let css = include_str!("../frontend/styles.css");
    let js = include_str!("../frontend/app.js");

    // Build the full HTML with inlined CSS & JS
    let full_html = html
        .replace(
            "/* __INJECT_CSS__ */",
            css,
        )
        .replace(
            "/* __INJECT_JS__ */",
            js,
        )
        .replace(
            "__INITIAL_TAB_ID__",
            &first_tab_id,
        );

    // IPC handler
    let state_for_ipc = Rc::clone(&state);
    let proxy_for_ipc = proxy.clone();

    let webview = WebViewBuilder::new()
        .with_html(&full_html)
        .with_transparent(false)
        .with_ipc_handler(move |msg| {
            let body = msg.body();

            // Intercept window control commands — they need the proxy, not handle_ipc
            if let Ok(cmd) = serde_json::from_str::<serde_json::Value>(body) {
                if let Some(c) = cmd.get("cmd").and_then(|v| v.as_str()) {
                    match c {
                        "WindowMinimize" => { let _ = proxy_for_ipc.send_event("minimize".into()); return; }
                        "WindowMaximize" => { let _ = proxy_for_ipc.send_event("maximize".into()); return; }
                        "WindowClose"    => { let _ = proxy_for_ipc.send_event("close".into()); return; }
                        _ => {}
                    }
                }
            }

            let response = handle_ipc(&state_for_ipc, body);

            // If we need to navigate, send a user event to the event loop
            match &response {
                IpcResponse::NavigateTo { url } => {
                    let _ = proxy_for_ipc.send_event(format!("navigate:{}", url));
                }
                IpcResponse::TabSwitched { url } => {
                    let _ = proxy_for_ipc.send_event(format!("navigate:{}", url));
                }
                IpcResponse::TabCreated { tab_id: _ } => {
                    // After creating, also send the tabs update
                    let tabs_response = {
                        let st = state_for_ipc.borrow();
                        let tabs: Vec<TabInfo> = st
                            .tabs
                            .get_tabs()
                            .iter()
                            .map(|t| TabInfo {
                                id: t.id.clone(),
                                url: t.url.clone(),
                                title: t.title.clone(),
                                loading: t.loading,
                                can_go_back: t.can_go_back,
                                can_go_forward: t.can_go_forward,
                                active: t.active,
                            })
                            .collect();
                        IpcResponse::Tabs(tabs)
                    };
                    let _ = proxy_for_ipc.send_event(format!(
                        "eval:{}",
                        tabs_response.to_js_callback()
                    ));
                }
                _ => {}
            }

            // Send the response back to JS
            let _ = proxy_for_ipc.send_event(format!("eval:{}", response.to_js_callback()));
        })
        .with_navigation_handler(move |url| {
            // Allow all navigations from the shell (data: URLs, blob:, etc.)
            // In a more advanced version we'd filter here
            if url.starts_with("data:") || url.starts_with("blob:") || url.starts_with("about:") {
                return true;
            }
            true
        })
        .with_devtools(cfg!(debug_assertions))
        .build(&window)?;

    // Handle window control events
    let state_for_loop = Rc::clone(&state);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {
                println!("Bennerdo Browser started!");
            }

            Event::UserEvent(msg) => {
                if let Some(url) = msg.strip_prefix("navigate:") {
                    // Process through privacy engine
                    let processed = {
                        let mut st = state_for_loop.borrow_mut();
                        st.privacy.process_url(url)
                    };
                    if let Some(safe_url) = processed {
                        let js = format!(
                            "if (window.__navigateContent) window.__navigateContent('{}')",
                            safe_url.replace('\'', "\\'")
                        );
                        webview.evaluate_script(&js).ok();
                    }
                } else if let Some(script) = msg.strip_prefix("eval:") {
                    webview.evaluate_script(script).ok();
                } else if msg == "minimize" {
                    window.set_minimized(true);
                } else if msg == "maximize" {
                    if window.is_maximized() {
                        window.set_maximized(false);
                    } else {
                        window.set_maximized(true);
                    }
                } else if msg == "close" {
                    *control_flow = ControlFlow::Exit;
                }
            }

            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }

            _ => {}
        }
    });
}

/// Process an IPC command from JS and return a response.
fn handle_ipc(state: &Rc<RefCell<AppState>>, body: &str) -> IpcResponse {
    let cmd: IpcCommand = match serde_json::from_str(body) {
        Ok(c) => c,
        Err(e) => {
            return IpcResponse::Error {
                message: format!("Invalid IPC command: {}", e),
            }
        }
    };

    let mut st = state.borrow_mut();

    match cmd {
        // ── Tab management ──────────────────────────────────────────
        IpcCommand::CreateTab { url } => {
            let tab_id = st.tabs.create_tab(url.as_deref());
            IpcResponse::TabCreated { tab_id }
        }

        IpcCommand::CloseTab { tab_id } => {
            if let Some(next_id) = st.tabs.close_tab(&tab_id) {
                if let Some(url) = st.tabs.active_url() {
                    return IpcResponse::TabSwitched { url };
                }
                let _ = next_id;
            }
            IpcResponse::Ok
        }

        IpcCommand::SwitchTab { tab_id } => {
            if let Some(url) = st.tabs.switch_tab(&tab_id) {
                IpcResponse::TabSwitched { url }
            } else {
                IpcResponse::Error {
                    message: "Tab not found".into(),
                }
            }
        }

        IpcCommand::GetTabs => {
            let tabs: Vec<TabInfo> = st
                .tabs
                .get_tabs()
                .iter()
                .map(|t| TabInfo {
                    id: t.id.clone(),
                    url: t.url.clone(),
                    title: t.title.clone(),
                    loading: t.loading,
                    can_go_back: t.can_go_back,
                    can_go_forward: t.can_go_forward,
                    active: t.active,
                })
                .collect();
            IpcResponse::Tabs(tabs)
        }

        // ── Navigation ──────────────────────────────────────────────
        IpcCommand::Navigate { tab_id, url } => {
            let final_url = normalize_url(&url, &st.settings);
            if let Some(nav_url) = st.tabs.navigate(&tab_id, &final_url) {
                IpcResponse::NavigateTo { url: nav_url }
            } else {
                IpcResponse::Error {
                    message: "Tab not found".into(),
                }
            }
        }

        IpcCommand::GoBack { tab_id } => {
            if let Some(url) = st.tabs.go_back(&tab_id) {
                IpcResponse::NavigateTo { url }
            } else {
                IpcResponse::Ok
            }
        }

        IpcCommand::GoForward { tab_id } => {
            if let Some(url) = st.tabs.go_forward(&tab_id) {
                IpcResponse::NavigateTo { url }
            } else {
                IpcResponse::Ok
            }
        }

        IpcCommand::Reload { tab_id: _ } => {
            if let Some(url) = st.tabs.active_url() {
                IpcResponse::NavigateTo { url }
            } else {
                IpcResponse::Ok
            }
        }

        IpcCommand::PageLoaded { url, title } => {
            if let Some(id) = st.tabs.active_tab_id().map(|s| s.to_string()) {
                st.tabs.update_tab_info(&id, &url, &title);
            }
            IpcResponse::Ok
        }

        // ── Privacy ─────────────────────────────────────────────────
        IpcCommand::GetPrivacyStats => {
            let s = st.privacy.stats();
            IpcResponse::PrivacyStats(PrivacyStatsInfo {
                ads_blocked: s.ads_blocked,
                trackers_blocked: s.trackers_blocked,
                https_upgrades: s.https_upgrades,
            })
        }

        // ── Settings ────────────────────────────────────────────────
        IpcCommand::GetSettings => {
            let val = serde_json::to_value(&st.settings).unwrap_or_default();
            IpcResponse::Settings(val)
        }

        IpcCommand::SetSetting { key, value } => {
            let mut partial = serde_json::Map::new();
            partial.insert(key.clone(), value.clone());
            st.settings
                .apply_partial(&serde_json::Value::Object(partial));

            // Sync privacy engine
            if key == "block_ads" || key == "blockAds" {
                st.privacy
                    .set_block_ads(value.as_bool().unwrap_or(true));
            }
            if key == "force_https" || key == "forceHttps" {
                st.privacy
                    .set_force_https(value.as_bool().unwrap_or(true));
            }
            IpcResponse::Ok
        }

        IpcCommand::SetSettings { updates } => {
            st.settings.apply_partial(&updates);
            IpcResponse::Ok
        }

        IpcCommand::ResetSettings => {
            st.settings.reset();
            let val = serde_json::to_value(&st.settings).unwrap_or_default();
            IpcResponse::Settings(val)
        }

        IpcCommand::GetSearchUrl { query } => {
            let url = st.settings.search_url(&query);
            IpcResponse::SearchUrl { url }
        }

        // ── Window controls (handled via user events) ───────────────
        IpcCommand::WindowMinimize | IpcCommand::WindowMaximize | IpcCommand::WindowClose => {
            // These are handled by sending user events; the IPC handler
            // can't directly access the window, so we return Ok and let
            // the event loop handle it via the proxy.
            IpcResponse::Ok
        }
    }
}

/// Normalize user input into a proper URL.
fn normalize_url(input: &str, settings: &BrowserSettings) -> String {
    let trimmed = input.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    // Looks like a domain?
    if trimmed.contains('.') && !trimmed.contains(' ') {
        return format!("https://{}", trimmed);
    }
    // Otherwise treat as search query
    settings.search_url(trimmed)
}
