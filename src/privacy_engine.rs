/// Lightweight privacy engine — tracks blocked requests and provides
/// URL-level heuristic blocking (no network interception in wry,
/// so we filter at navigation time).

#[derive(Debug, Clone, serde::Serialize)]
pub struct PrivacyStats {
    pub ads_blocked: u32,
    pub trackers_blocked: u32,
    pub https_upgrades: u32,
}

pub struct PrivacyEngine {
    stats: PrivacyStats,
    block_ads: bool,
    force_https: bool,
    /// Known tracker / ad domains (simple heuristic list).
    blocked_patterns: Vec<&'static str>,
}

impl PrivacyEngine {
    pub fn new(block_ads: bool, force_https: bool) -> Self {
        Self {
            stats: PrivacyStats {
                ads_blocked: 0,
                trackers_blocked: 0,
                https_upgrades: 0,
            },
            block_ads,
            force_https,
            blocked_patterns: vec![
                "doubleclick.net",
                "google-analytics.com",
                "googlesyndication.com",
                "googleadservices.com",
                "facebook.com/tr",
                "connect.facebook.net",
                "analytics.",
                "tracker.",
                "adservice.",
                "ads.",
                "pagead",
                "ad.doubleclick",
                "amazon-adsystem.com",
                "scorecardresearch.com",
                "taboola.com",
                "outbrain.com",
            ],
        }
    }

    /// Check if a URL should be blocked. Returns true if blocked.
    pub fn should_block(&mut self, url: &str) -> bool {
        if !self.block_ads {
            return false;
        }
        let lower = url.to_lowercase();
        for pattern in &self.blocked_patterns {
            if lower.contains(pattern) {
                self.stats.ads_blocked += 1;
                self.stats.trackers_blocked += 1;
                return true;
            }
        }
        false
    }

    /// Upgrade HTTP to HTTPS if enabled. Returns the (possibly upgraded) URL.
    pub fn maybe_upgrade_https(&mut self, url: &str) -> String {
        if self.force_https && url.starts_with("http://") && !url.starts_with("http://localhost") {
            self.stats.https_upgrades += 1;
            url.replacen("http://", "https://", 1)
        } else {
            url.to_string()
        }
    }

    /// Process a URL through privacy checks. Returns None if blocked,
    /// or Some(upgraded_url) if allowed.
    pub fn process_url(&mut self, url: &str) -> Option<String> {
        if self.should_block(url) {
            return None;
        }
        Some(self.maybe_upgrade_https(url))
    }

    pub fn stats(&self) -> PrivacyStats {
        self.stats.clone()
    }

    pub fn set_block_ads(&mut self, enabled: bool) {
        self.block_ads = enabled;
    }

    pub fn set_force_https(&mut self, enabled: bool) {
        self.force_https = enabled;
    }

    pub fn reset_stats(&mut self) {
        self.stats = PrivacyStats {
            ads_blocked: 0,
            trackers_blocked: 0,
            https_upgrades: 0,
        };
    }
}
