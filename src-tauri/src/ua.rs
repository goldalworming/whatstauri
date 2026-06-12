//! Per-OS user-agent strings.
//!
//! WhatsApp Web rejects unrecognized user agents with a "WhatsApp works with
//! Google Chrome 60+" screen, so spoofing a supported browser is MANDATORY —
//! the app is useless without it.
//!
//! Keep BOTH strings in this file only. If WhatsApp tightens its UA check in
//! the future, fixing it should be a one-line patch here.

/// WebView2 is Chromium, so a current Chrome UA is honest-ish.
#[cfg(windows)]
const UA_WINDOWS: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

/// WKWebView, so we spoof a current Safari — officially supported by WhatsApp.
#[cfg(not(windows))]
const UA_MACOS: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) \
AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Safari/605.1.15";

/// The user agent to present to WhatsApp Web for the current platform.
pub fn user_agent() -> &'static str {
    #[cfg(windows)]
    {
        UA_WINDOWS
    }
    #[cfg(not(windows))]
    {
        UA_MACOS
    }
}
