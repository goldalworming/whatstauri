# WhatsTauri

A lightweight **WhatsApp Web** desktop wrapper built with **Tauri 2** — a small,
native-feeling replacement for Electron-based wrappers like
[`oOthkOo/whatsapp-desktop`](https://github.com/oOthkOo/whatsapp-desktop).

Instead of bundling a whole copy of Chromium, WhatsTauri loads
`https://web.whatsapp.com` in the operating system's own webview (WebView2 on
Windows, WKWebView on macOS). The result is a binary measured in **single-digit
megabytes** rather than ~85 MB.

> ⚠️ **This shrinks the _installer_, not the RAM.** Memory use stays in the
> ~1 GB range, on par with the Electron build — see
> [Memory usage (RAM)](#memory-usage-ram--the-honest-trade-off) for measurements.

> **Build status:** compiles and runs on **Rust 1.88.0**
> (`x86_64-pc-windows-msvc`); the NSIS installer and QR-login screen are verified
> on Windows 11. The exact version is pinned for a toolchain reason explained
> under [Getting started](#getting-started).

> **Supported platforms: Windows (WebView2) and macOS (WKWebView) only.**
> There is no Linux support.

> **Unofficial client.** This project is not affiliated with WhatsApp or Meta.
> Using an unofficial client may carry Terms-of-Service risk; that risk is yours.

---

## Features

- Loads WhatsApp Web directly in the system webview with a **spoofed,
  WhatsApp-supported User-Agent** (otherwise WhatsApp shows "browser not
  supported").
- **Persistent session** — log in once with the QR code; you stay logged in
  across quit + relaunch.
- **Close-to-tray** — the window's close button hides to the system tray; the
  app keeps running so notifications still arrive. Quitting is only ever done
  from the tray's *Quit* item.
- **System tray** with *Show*, *Start minimized*, *Start on login*, and *Quit*.
- **Unread badge** — tray tooltip on every platform, native dock badge on macOS,
  and a rendered taskbar **overlay icon** on Windows.
- **External links open in your default browser**, never inside the WhatsApp
  window (guarded both in Rust and in the injected script).
- **Zoom** with `Ctrl/Cmd` `+` / `-` / `0`; the level persists across restarts.
- **Custom CSS** — drop a `custom.css` file in the app config dir to restyle
  WhatsApp Web.
- **Single instance** — launching the app again focuses the existing window.
- **Start on login** (optional) and **window size/position restore**.

---

## Requirements

### Runtime

- **Windows 10/11** with the **WebView2 Runtime** (preinstalled on current
  Windows; the installer will pull it in if missing).
- **macOS** — WKWebView ships with the OS.

### Building from source

- [Rust](https://rustup.rs) (stable, `x86_64-pc-windows-msvc` or the macOS
  toolchain).
- **Windows:** Visual Studio Build Tools with the *Desktop development with C++*
  workload (provides the MSVC linker).
- **macOS:** Xcode Command Line Tools.
- [Node.js](https://nodejs.org) + [pnpm](https://pnpm.io) for the Tauri CLI.

---

## Getting started

```bash
pnpm install

# Run in development (opens WhatsApp Web; first build downloads the Rust deps)
pnpm tauri dev

# Produce a release installer
pnpm tauri build
```

> **Toolchain note (forward-dated sandboxes / very new Rust):** On a current
> stable Rust toolchain this project builds with no special steps. In an
> environment whose newest stable is unusually new (e.g. rustc ≥ 1.96), the
> transitive `time` 0.3.48 crate hits a coherence regression (E0119) that the
> rest of the dependency tree's MSRV (≥ 1.88) collides with. Two committed
> guards handle this:
>
> - `src-tauri/rust-toolchain.toml` pins **Rust 1.88.0** (delete it to use your
>   own stable).
> - `scripts/fix-time-crate.ps1` applies a tiny, behaviour-preserving patch to
>   the cached `time` crate (concrete impl target instead of an unnormalizable
>   private projection). It is idempotent and a no-op on unaffected setups —
>   run it once if you ever see the `From<HourBase>` E0119 error.

`pnpm tauri build` produces:

- **Windows:** an NSIS installer (`.exe`) under
  `src-tauri/target/release/bundle/nsis/`, plus the standalone
  `whatstauri.exe`.
- **macOS:** a `.app` bundle and a `.dmg` under
  `src-tauri/target/release/bundle/`.

### Binary sizes

Measured from a local release build (your numbers will vary slightly by
toolchain version):

| Artifact | Size |
|---|---|
| `whatstauri.exe` (Windows x64, release, stripped + LTO) | **4.67 MB** (4,896,768 bytes) |
| NSIS installer (`WhatsTauri_0.1.0_x64-setup.exe`) | **1.49 MB** (1,566,447 bytes) |
| macOS `.app` | _measure on macOS with `pnpm tauri build`_ |
| macOS `.dmg` | _measure on macOS with `pnpm tauri build`_ |

_(Windows figures measured from a local release build with Rust 1.88.0.)_

For comparison, the Electron-based `whatsapp-desktop` is roughly **~85 MB**
installed. WhatsTauri's installer is **~1.5 MB** — about **55× smaller** —
because it ships only the app code; the webview is provided by the OS.

---

## Memory usage (RAM) — the honest trade-off

A small installer does **not** mean a small memory footprint. WhatsTauri's RAM
use is dominated by the **WebView2 process tree** rendering WhatsApp Web — the
exact same heavy web app the official client renders — so it lands in the **same
~1 GB ballpark as the Electron-based apps**, not lower.

Measured side by side in Windows Task Manager:

![WhatsTauri vs. official WhatsApp memory usage in Task Manager](whatstauri.webp)

| Process tree | Processes | Total RAM |
|---|---|---|
| Official **WhatsApp** (WebView2) | 9 | **~1,134 MB** |
| **WhatsTauri** (WebView2) | 7 | **~1,003 MB** |
| Firefox (reference) | 13 | ~1,037 MB |

The takeaway:

- ✅ **What Tauri saves:** disk footprint and download size — no bundled
  Chromium, so a **~1.5 MB** installer instead of **~85 MB**.
- ❌ **What Tauri does _not_ save:** runtime RAM. The system WebView (which *is*
  Chromium, via WebView2) still spins up a full multi-process browser engine to
  run WhatsApp Web, so memory stays around **~1 GB** — comparable to the Electron
  build, and similar to keeping a browser tab open.

In short: a wrapper — Tauri **or** Electron — cannot reduce WhatsApp Web's RAM
cost, because that cost lives in rendering the web app, not in the wrapper. Tauri
wins decisively on **disk/installer size**, and ties on **memory**.

---

## Configuration

### Custom CSS

Create a `custom.css` file in the app config directory; it is injected on the
next launch:

- **Windows:** `%APPDATA%\com.whatstauri.app\custom.css`
- **macOS:** `~/Library/Application Support/com.whatstauri.app/custom.css`

Example — hide the "Download WhatsApp" banner and tighten the chat list:

```css
[data-testid="intro-md-beta-logo-dark"] { display: none; }
```

### Settings

Settings (start minimized, start on login, zoom) are stored in `settings.json`
in the same config directory and managed entirely through the tray menu and
keyboard shortcuts — there is no settings window.

### Session / profile data

The webview's profile (so your login survives restarts) lives at:

- **Windows:** `%LOCALAPPDATA%\com.whatstauri.app\EBWebView\`
- **macOS:** `~/Library/WebKit/com.whatstauri.app/`

Deleting these directories logs you out.

---

## Notifications

WhatsTauri does **not** re-implement notifications. WhatsApp Web uses the
standard Web Notification API, which both WebView2 and WKWebView pass through to
the OS natively.

- **Windows:** notifications work out of the box via WebView2.
- **macOS:** the app must be **code-signed** for notifications to be delivered
  (an ad-hoc signature is sufficient for local use). Unsigned local builds may
  not show notifications.

---

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl`/`Cmd` `+` | Zoom in |
| `Ctrl`/`Cmd` `-` | Zoom out |
| `Ctrl`/`Cmd` `0` | Reset zoom |

These are **window-scoped** (captured by the injected script while the window is
focused), not global OS hotkeys.

---

## Security model

The WhatsApp Web origin is treated as untrusted. It is granted **only**
`core:event:allow-emit` / `core:event:allow-listen` (see
`src-tauri/capabilities/remote.json`) — no filesystem, shell, or process
access. Every event payload coming from the page (unread count, external link
URL, zoom action) is validated and clamped in Rust before use.

---

## How it works

| Concern | Where |
|---|---|
| Window + remote URL + UA + navigation guard | `src-tauri/src/lib.rs`, `ua.rs` |
| Injected page script (badge observer, CSS, link/zoom capture) | `src-tauri/injected/init.js` |
| Tray icon + menu, close-to-tray | `src-tauri/src/tray.rs`, `lib.rs` |
| Unread badge (tooltip / dock / overlay) | `src-tauri/src/badge.rs` |
| Zoom shortcuts | `src-tauri/src/shortcuts.rs` |
| Persisted settings | `src-tauri/src/settings.rs` |

Plugins used: `single-instance`, `autostart`, `window-state`, `opener`,
`store`.

---

## Known issues

- **WhatsApp may change its UA check or title format at any time.** The
  User-Agent strings live in one place (`src-tauri/src/ua.rs`) for a one-line
  patch; the unread-count regex lives in `src-tauri/injected/init.js`.
- **Voice/video calls** depend on the system webview's WebRTC stack. Test and
  grant microphone/camera permission when prompted. WebView2 generally handles
  this well; verify the mic-permission flow on WKWebView.
- **macOS notifications require signing** (see above).
- The bundled `src/index.html` is a minimal offline notice page; WhatsApp Web's
  own error UI is what you'll normally see when offline.

---

## License

Provided as-is for personal use. Not affiliated with WhatsApp or Meta.
