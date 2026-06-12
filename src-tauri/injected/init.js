// init.js — injected via initialization_script() so it runs before WhatsApp
// Web's own JS. Everything is wrapped so a WhatsApp DOM change can never break
// the page: any failure is logged and swallowed, never rethrown.
//
// The token "__CSS_PAYLOAD__" (including its surrounding quotes) is replaced at
// startup by Rust with a JSON-escaped string literal of the user's custom.css
// (or "" when none exists). Do not rename it without updating settings/css read.
(function () {
  "use strict";

  var CSS_PAYLOAD = "__CSS_PAYLOAD__";

  function tauri() {
    return window.__TAURI__ && window.__TAURI__.event ? window.__TAURI__ : null;
  }

  try {
    // --- (a) unread badge observer ---------------------------------------
    // WhatsApp Web encodes the unread count in document.title as "(N) WhatsApp".
    // If WhatsApp changes this format, only this regex needs patching.
    var lastCount = -1;

    function parseUnread(title) {
      var m = /^\((\d+)\)/.exec(title || "");
      return m ? parseInt(m[1], 10) : 0;
    }

    function emitUnread() {
      var t = tauri();
      if (!t) return;
      var n = parseUnread(document.title);
      if (n !== lastCount) {
        lastCount = n;
        t.event.emit("unread-changed", { count: n });
      }
    }

    function observeTitle() {
      var titleEl = document.querySelector("title");
      if (!titleEl) {
        // <title> not present yet — retry shortly.
        window.setTimeout(observeTitle, 500);
        return;
      }
      var observer = new MutationObserver(emitUnread);
      observer.observe(titleEl, { childList: true });
      // Emit once now in case the title already reads "(3) WhatsApp".
      emitUnread();
    }

    // --- (b) custom CSS injection ----------------------------------------
    function injectCss() {
      if (!CSS_PAYLOAD) return;
      var style = document.createElement("style");
      style.setAttribute("data-whatstauri", "custom-css");
      style.textContent = CSS_PAYLOAD;
      (document.head || document.documentElement).appendChild(style);
    }

    // --- (c) external link interception (defense-in-depth) ----------------
    // Rust also guards navigation; this catches target="_blank" / window.open
    // style links that never trigger a top-level navigation.
    function isExternal(href) {
      try {
        var u = new URL(href, location.href);
        if (u.protocol !== "http:" && u.protocol !== "https:") return false;
        return !/(^|\.)whatsapp\.(com|net)$/.test(u.hostname);
      } catch (_e) {
        return false;
      }
    }

    document.addEventListener(
      "click",
      function (e) {
        var t = tauri();
        if (!t) return;
        var anchor = e.target && e.target.closest ? e.target.closest("a") : null;
        if (anchor && anchor.href && isExternal(anchor.href)) {
          e.preventDefault();
          t.event.emit("open-external", { url: anchor.href });
        }
      },
      true
    );

    // --- (d) window-scoped zoom shortcuts --------------------------------
    // Captured here (NOT registered as global OS hotkeys). We preventDefault so
    // the webview's built-in zoom never fires, then ask Rust to apply + persist.
    document.addEventListener(
      "keydown",
      function (e) {
        if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
        var action = null;
        if (e.key === "+" || e.key === "=") action = "in";
        else if (e.key === "-" || e.key === "_") action = "out";
        else if (e.key === "0") action = "reset";
        if (!action) return;
        var t = tauri();
        if (!t) return;
        e.preventDefault();
        t.event.emit("zoom", { action: action });
      },
      true
    );

    // --- wire up ----------------------------------------------------------
    if (document.readyState === "loading") {
      document.addEventListener("DOMContentLoaded", function () {
        injectCss();
        observeTitle();
      });
    } else {
      injectCss();
      observeTitle();
    }
  } catch (error) {
    // Never rethrow — a broken init script must not break WhatsApp Web.
    console.warn("[whatstauri init]", error);
  }
})();
