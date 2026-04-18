/* ═══════════════════════════════════════════════════════════════
   Bennerdo Browser — Frontend Logic (Rust/wry edition)
   Communicates with Rust via window.ipc.postMessage()
   ═══════════════════════════════════════════════════════════════ */

(function () {
  'use strict';

  let currentTabId = '__INITIAL_TAB_ID__';
  let settings = {};
  let statsInterval = null;

  // ── IPC helpers ───────────────────────────────────────────────
  function ipcSend(cmd, args) {
    const msg = args ? JSON.stringify({ cmd, args }) : JSON.stringify({ cmd });
    if (window.ipc) {
      window.ipc.postMessage(msg);
    }
  }

  // Rust calls this to deliver responses
  window.__ipcReceive = function (response) {
    if (!response || !response.type) return;

    switch (response.type) {
      case 'Tabs':
        renderTabs(response.data);
        break;
      case 'TabCreated':
        currentTabId = response.data.tab_id;
        ipcSend('GetTabs');
        break;
      case 'TabSwitched':
        navigateFrame(response.data.url);
        ipcSend('GetTabs');
        break;
      case 'NavigateTo':
        navigateFrame(response.data.url);
        showLoadingBar();
        ipcSend('GetTabs');
        break;
      case 'PrivacyStats':
        updatePrivacyStats(response.data);
        break;
      case 'Settings':
        settings = response.data;
        populateSettingsPanel();
        break;
      case 'SearchUrl':
        if (response.data && response.data.url) {
          ipcSend('Navigate', { tab_id: currentTabId, url: response.data.url });
        }
        break;
      case 'Error':
        console.error('[IPC Error]', response.data.message);
        break;
    }
  };

  // Rust calls this when a navigation should happen in the content frame
  window.__navigateContent = function (url) {
    navigateFrame(url);
  };

  // ── Content frame navigation ───────────────────────────────────
  function navigateFrame(url) {
    const frame = document.getElementById('content-frame');
    const startPage = document.getElementById('start-page');
    if (!frame) return;

    if (!url || url === 'about:blank') {
      frame.style.display = 'none';
      if (startPage) startPage.style.display = 'flex';
      return;
    }

    if (startPage) startPage.style.display = 'none';
    frame.style.display = 'block';
    frame.src = url;
    showLoadingBar();

    // Update URL bar
    const urlBar = document.getElementById('url-bar');
    if (urlBar && document.activeElement !== urlBar) {
      urlBar.value = url;
    }
  }

  // ── Tab rendering ──────────────────────────────────────────────
  function renderTabs(tabs) {
    const container = document.getElementById('tabs-container');
    if (!container) return;
    container.innerHTML = '';

    tabs.forEach(function(tab) {
      const card = document.createElement('div');
      card.className = 'tab-card' + (tab.active ? ' active' : '');

      const header = document.createElement('div');
      header.className = 'tab-header';

      const favicon = document.createElement('img');
      favicon.className = 'tab-favicon' + (tab.loading ? ' loading' : '');
      favicon.src = 'data:image/svg+xml,' + encodeURIComponent(
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect fill="%2300d9ff" width="16" height="16" rx="3"/></svg>'
      );
      favicon.width = 16;
      favicon.height = 16;
      header.appendChild(favicon);

      const title = document.createElement('div');
      title.className = 'tab-title';
      title.textContent = tab.title || 'New Tab';
      header.appendChild(title);

      const closeBtn = document.createElement('button');
      closeBtn.className = 'tab-close';
      closeBtn.textContent = '×';
      closeBtn.onclick = function (e) {
        e.stopPropagation();
        ipcSend('CloseTab', { tab_id: tab.id });
      };
      header.appendChild(closeBtn);
      card.appendChild(header);

      const urlEl = document.createElement('div');
      urlEl.className = 'tab-url';
      urlEl.textContent = formatUrl(tab.url);
      card.appendChild(urlEl);

      card.onclick = function () {
        currentTabId = tab.id;
        ipcSend('SwitchTab', { tab_id: tab.id });
      };

      container.appendChild(card);

      if (tab.active) {
        currentTabId = tab.id;
        updateNavButtons(tab);
        const urlBar = document.getElementById('url-bar');
        if (urlBar && document.activeElement !== urlBar) {
          urlBar.value = tab.url;
        }
      }
    });
  }

  function formatUrl(url) {
    try {
      const u = new URL(url);
      return u.hostname + u.pathname;
    } catch (_) {
      return url || '';
    }
  }

  function updateNavButtons(tab) {
    const back = document.getElementById('back-btn');
    const fwd = document.getElementById('forward-btn');
    if (back) back.disabled = !tab.can_go_back;
    if (fwd) fwd.disabled = !tab.can_go_forward;
  }

  // ── Loading bar ────────────────────────────────────────────────
  function showLoadingBar() {
    const bar = document.getElementById('loading-bar');
    if (!bar) return;
    bar.classList.remove('active');
    void bar.offsetWidth; // force reflow
    bar.classList.add('active');
    setTimeout(function() { bar.classList.remove('active'); }, 2000);
  }

  // ── Privacy stats ──────────────────────────────────────────────
  function updatePrivacyStats(data) {
    const total = (data.ads_blocked || 0) + (data.trackers_blocked || 0);
    const valEl = document.getElementById('trackers-blocked');
    const badge = document.getElementById('page-blocks');
    if (valEl) valEl.textContent = total.toString();
    if (badge) badge.textContent = total.toString();
  }

  // ── Settings panel ─────────────────────────────────────────────
  function openSettings() {
    ipcSend('GetSettings');
    document.getElementById('settings-overlay').classList.add('active');
  }

  function closeSettings() {
    document.getElementById('settings-overlay').classList.remove('active');
  }

  function populateSettingsPanel() {
    if (!settings) return;

    // Homepage
    const hp = document.getElementById('setting-homepage');
    if (hp) hp.value = settings.homepage || '';

    // Search engine radio
    setRadio('searchEngine', settings.search_engine || 'google');

    // Privacy toggles
    setToggleState('setting-blockAds', settings.block_ads);
    setToggleState('setting-forceHttps', settings.force_https);
    setToggleState('setting-blockThirdPartyCookies', settings.block_third_party_cookies);
    setToggleState('setting-sendDoNotTrack', settings.send_do_not_track);

    // Quick menu toggles
    setToggleState('toggle-ads', settings.block_ads);
    setToggleState('toggle-https', settings.force_https);
  }

  function setRadio(name, value) {
    const input = document.querySelector('input[name="' + name + '"][value="' + value + '"]');
    if (input) input.checked = true;
  }

  function setToggleState(id, value) {
    const el = document.getElementById(id);
    if (el) el.classList.toggle('active', !!value);
  }

  function setupToggle(elementId, settingKey) {
    const el = document.getElementById(elementId);
    if (!el) return;
    el.addEventListener('click', function () {
      el.classList.toggle('active');
      const enabled = el.classList.contains('active');
      settings[settingKey] = enabled;
      ipcSend('SetSetting', { key: settingKey, value: enabled });

      // Sync quick toggles ↔ panel toggles
      if (settingKey === 'block_ads' || settingKey === 'blockAds') {
        setToggleState('toggle-ads', enabled);
        setToggleState('setting-blockAds', enabled);
      }
      if (settingKey === 'force_https' || settingKey === 'forceHttps') {
        setToggleState('toggle-https', enabled);
        setToggleState('setting-forceHttps', enabled);
      }
    });
  }

  // ── Init ───────────────────────────────────────────────────────
  function init() {
    // Window controls
    document.getElementById('minimize-btn').addEventListener('click', function () {
      ipcSend('WindowMinimize');
    });
    document.getElementById('maximize-btn').addEventListener('click', function () {
      ipcSend('WindowMaximize');
    });
    document.getElementById('close-btn').addEventListener('click', function () {
      ipcSend('WindowClose');
    });

    // New tab
    document.getElementById('new-tab-btn').addEventListener('click', function () {
      ipcSend('CreateTab', { url: null });
    });

    // Navigation
    document.getElementById('back-btn').addEventListener('click', function () {
      ipcSend('GoBack', { tab_id: currentTabId });
    });
    document.getElementById('forward-btn').addEventListener('click', function () {
      ipcSend('GoForward', { tab_id: currentTabId });
    });
    document.getElementById('reload-btn').addEventListener('click', function () {
      ipcSend('Reload', { tab_id: currentTabId });
      showLoadingBar();
    });

    // URL bar
    document.getElementById('url-bar').addEventListener('keydown', function (e) {
      if (e.key === 'Enter') {
        var raw = e.target.value.trim();
        if (!raw) return;
        // Check if it's a URL or a search query
        if (/^https?:\/\//.test(raw) || (raw.includes('.') && !raw.includes(' '))) {
          ipcSend('Navigate', { tab_id: currentTabId, url: raw });
        } else {
          ipcSend('GetSearchUrl', { query: raw });
        }
      }
    });

    // Menu dropdown
    var menuBtn = document.getElementById('menu-btn');
    var menu = document.getElementById('settings-menu');
    menuBtn.addEventListener('click', function (e) {
      e.stopPropagation();
      menu.classList.toggle('active');
    });
    document.addEventListener('click', function (e) {
      if (!menu.contains(e.target) && e.target !== menuBtn) {
        menu.classList.remove('active');
      }
    });

    // Menu items
    document.getElementById('menu-new-tab').addEventListener('click', function () {
      menu.classList.remove('active');
      ipcSend('CreateTab', { url: null });
    });
    document.getElementById('menu-settings').addEventListener('click', function () {
      menu.classList.remove('active');
      openSettings();
    });
    document.getElementById('menu-about').addEventListener('click', function () {
      menu.classList.remove('active');
      alert('Bennerdo Browser v1.0.0 (Rust Edition)\n\nFast. Private. Lightweight.\n\nBuilt with Rust + wry\nMade with ❤️ by Bennerdo');
    });

    // Quick toggles
    setupToggle('toggle-ads', 'block_ads');
    setupToggle('toggle-https', 'force_https');

    // Settings panel
    document.getElementById('settings-close-btn').addEventListener('click', closeSettings);
    document.getElementById('settings-overlay').addEventListener('click', function (e) {
      if (e.target === e.currentTarget) closeSettings();
    });
    document.addEventListener('keydown', function (e) {
      if (e.key === 'Escape') closeSettings();
    });

    // Settings nav
    document.querySelectorAll('.settings-nav-item[data-section]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        document.querySelectorAll('.settings-nav-item').forEach(function (b) { b.classList.remove('active'); });
        document.querySelectorAll('.settings-section').forEach(function (s) { s.classList.remove('active'); });
        btn.classList.add('active');
        var sec = document.getElementById('section-' + btn.getAttribute('data-section'));
        if (sec) sec.classList.add('active');
      });
    });

    // Settings inputs
    var hpInput = document.getElementById('setting-homepage');
    if (hpInput) {
      hpInput.addEventListener('change', function () {
        ipcSend('SetSetting', { key: 'homepage', value: hpInput.value });
      });
    }

    // Search engine radios
    document.querySelectorAll('input[name="searchEngine"]').forEach(function (radio) {
      radio.addEventListener('change', function () {
        if (radio.checked) {
          ipcSend('SetSetting', { key: 'search_engine', value: radio.value });
        }
      });
    });

    // Privacy toggles in settings panel
    setupToggle('setting-blockAds', 'block_ads');
    setupToggle('setting-forceHttps', 'force_https');
    setupToggle('setting-blockThirdPartyCookies', 'block_third_party_cookies');
    setupToggle('setting-sendDoNotTrack', 'send_do_not_track');

    // Reset settings
    document.getElementById('reset-settings-btn').addEventListener('click', function () {
      if (confirm('Reset all settings to defaults?')) {
        ipcSend('ResetSettings');
      }
    });

    // Content frame load events
    var frame = document.getElementById('content-frame');
    if (frame) {
      frame.addEventListener('load', function () {
        var bar = document.getElementById('loading-bar');
        if (bar) bar.classList.remove('active');

        // Try to get the page title
        try {
          var title = frame.contentDocument ? frame.contentDocument.title : '';
          var url = frame.src || '';
          ipcSend('PageLoaded', { url: url, title: title });
        } catch (_) {
          // Cross-origin — can't access contentDocument
          ipcSend('PageLoaded', { url: frame.src || '', title: '' });
        }
        ipcSend('GetTabs');
      });
    }

    // Load initial data
    ipcSend('GetSettings');
    ipcSend('GetTabs');

    // Poll privacy stats every 3s
    statsInterval = setInterval(function () {
      ipcSend('GetPrivacyStats');
    }, 3000);
  }

  // Boot
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
