// Service Worker: macht die App offline nutzbar.
// Seite: Netz zuerst (damit Updates ankommen), sonst Cache. Alles andere:
// Cache zuerst. Dateien mit Prüfsumme im Namen meldet die Seite selbst an.
const CACHE = "ipa-editor-v1";
const STATIC = [
  "./",
  "glue.js",
  "manifest.webmanifest",
  "icons/icon.svg",
  "icons/icon-192.png",
  "icons/icon-512.png",
  "fonts/Charis-Regular.woff2",
  "fonts/Charis-Bold.woff2",
  "fonts/Charis-Italic.woff2",
  "fonts/Charis-BoldItalic.woff2",
  "fonts/NotoSans-Regular.woff2",
  "fonts/NotoSans-Bold.woff2",
  "fonts/NotoSans-Italic.woff2",
  "fonts/NotoSans-BoldItalic.woff2",
];

self.addEventListener("install", (e) => {
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(STATIC)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (e) => {
  e.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

self.addEventListener("message", (e) => {
  if (!e.data || e.data.type !== "assets") return;
  const keep = new Set(e.data.urls);
  e.waitUntil(caches.open(CACHE).then(async (c) => {
    await Promise.all(e.data.urls.map(async (u) => {
      if (!(await c.match(u))) await c.add(u).catch(() => {});
    }));
    // Alte Fassungen von JS, WASM und CSS entfernen.
    for (const req of await c.keys()) {
      if (/\.(js|wasm|css)$/.test(new URL(req.url).pathname) && !keep.has(req.url) && !req.url.endsWith("/glue.js")) {
        await c.delete(req);
      }
    }
  }));
});

self.addEventListener("fetch", (e) => {
  const req = e.request;
  if (req.method !== "GET" || new URL(req.url).origin !== location.origin) return;
  if (req.mode === "navigate") {
    // Nur die App selbst wird für den Offline-Start gemerkt, nicht die Datenschutzseite.
    const path = new URL(req.url).pathname;
    const base = new URL("./", location.href).pathname;
    if (path !== base && path !== base + "index.html") return;
    e.respondWith(
      fetch(req).then((res) => {
        if (res.ok) {
          const copy = res.clone();
          caches.open(CACHE).then((c) => c.put("./", copy));
        }
        return res;
      }).catch(() => caches.match("./"))
    );
    return;
  }
  e.respondWith(
    caches.match(req).then((hit) => hit || fetch(req).then((res) => {
      if (res.ok) {
        const copy = res.clone();
        caches.open(CACHE).then((c) => c.put(req, copy));
      }
      return res;
    }))
  );
});
