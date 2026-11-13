// Brücke zu Funktionen der Plattform: Dateien sichern, Zwischenablage,
// externe Links, Service Worker. Im Browser über Web-APIs, in der
// Tauri-Hülle über deren Plugins (Dialog, Dateisystem, Opener).
(function () {
  "use strict";
  const native = () => !!window.__TAURI_INTERNALS__ && !!window.__TAURI__;

  function download(name, mime, text) {
    const url = URL.createObjectURL(new Blob([text], { type: mime + ";charset=utf-8" }));
    const a = document.createElement("a");
    a.href = url;
    a.download = name;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 4000);
  }

  function legacyCopy(text) {
    const t = document.createElement("textarea");
    t.value = text;
    t.setAttribute("readonly", "");
    t.style.cssText = "position:fixed;left:-99px;top:0;width:1px;height:1px;opacity:0";
    document.body.appendChild(t);
    t.select();
    let ok = false;
    try { ok = document.execCommand("copy"); } catch (e) { ok = false; }
    t.remove();
    return ok;
  }

  window.ipaGlue = {
    isNative: native,

    // Die Android-Webansicht kann nicht drucken.
    canPrint: () => !(native() && /Android/i.test(navigator.userAgent)),

    // Ergebnis: "saved", "cancelled" oder "error".
    async saveFile(name, mime, text) {
      try {
        const T = window.__TAURI__;
        if (native() && T.dialog && T.fs) {
          const ext = name.includes(".") ? name.split(".").pop() : "txt";
          const path = await T.dialog.save({ defaultPath: name, filters: [{ name: ext.toUpperCase(), extensions: [ext] }] });
          if (!path) return "cancelled";
          await T.fs.writeTextFile(path, text);
          return "saved";
        }
        download(name, mime, text);
        return "saved";
      } catch (e) {
        console.error(e);
        return "error";
      }
    },

    async copyText(text) {
      try {
        if (navigator.clipboard && window.isSecureContext) {
          await navigator.clipboard.writeText(text);
          return true;
        }
      } catch (e) { /* weiter unten */ }
      return legacyCopy(text);
    },

    async copyRich(html, text) {
      try {
        if (navigator.clipboard && window.ClipboardItem && window.isSecureContext) {
          await navigator.clipboard.write([new ClipboardItem({
            "text/html": new Blob([html], { type: "text/html" }),
            "text/plain": new Blob([text], { type: "text/plain" }),
          })]);
          return true;
        }
      } catch (e) { /* weiter unten */ }
      return this.copyText(text);
    },

    openExternal(url) {
      const T = window.__TAURI__;
      if (native() && T.opener && T.opener.openUrl) {
        T.opener.openUrl(url).catch(console.error);
      } else {
        window.open(url, "_blank", "noopener,noreferrer");
      }
    },

    registerSw() {
      if (native() || !("serviceWorker" in navigator) || !window.isSecureContext) return;
      navigator.serviceWorker.register("sw.js").then(() => navigator.serviceWorker.ready).then((reg) => {
        // Die Dateien mit Prüfsumme im Namen kennt nur die Seite selbst.
        const urls = performance.getEntriesByType("resource").map((e) => e.name)
          .filter((u) => u.startsWith(location.origin) && /\.(js|wasm|css)$/.test(new URL(u).pathname));
        if (reg.active) reg.active.postMessage({ type: "assets", urls });
      }).catch(console.error);
    },
  };
})();
