"use strict";

var BUILD_VERSION = null;

var SHELL_PATHS = [
  "/",
  "/index.html",
  "/manifest.webmanifest",
  "/pkg/version.json",
  "/icons/icon.svg",
  "/icons/icon-192.png",
  "/icons/icon-512.png",
  "/icons/icon-512-maskable.png",
];

var DEV = !BUILD_VERSION;
var SHELL_CACHE = DEV ? null : "gpui-starter-shell-" + BUILD_VERSION;
var RUNTIME_CACHE = "gpui-starter-runtime";

self.addEventListener("install", function (event) {
  if (DEV) {
    self.skipWaiting();
    return;
  }
  event.waitUntil(
    (async function () {
      var cache = await caches.open(SHELL_CACHE);
      await cache.addAll(
        SHELL_PATHS.map(function (p) {
          return new Request(p, { cache: "reload" });
        })
      );
      await self.skipWaiting();
    })()
  );
});

self.addEventListener("activate", function (event) {
  event.waitUntil(
    (async function () {
      var keep = DEV ? [] : [SHELL_CACHE, RUNTIME_CACHE];
      var names = await caches.keys();
      await Promise.all(
        names.map(function (n) {
          if (keep.indexOf(n) === -1) return caches.delete(n);
        })
      );
      await self.clients.claim();
      if (DEV) return;
      var clients = await self.clients.matchAll({ includeUncontrolled: true });
      clients.forEach(function (c) {
        c.postMessage({ type: "update-available", version: BUILD_VERSION });
      });
    })()
  );
});

self.addEventListener("fetch", function (event) {
  if (DEV) return;
  var req = event.request;
  if (req.method !== "GET") return;
  var url = new URL(req.url);
  if (url.origin !== self.location.origin) return;

  var isShell =
    SHELL_PATHS.indexOf(url.pathname) !== -1 ||
    url.pathname.indexOf("/pkg/") === 0;
  if (isShell) {
    event.respondWith(
      caches.open(SHELL_CACHE).then(function (cache) {
        return cache.match(req, { ignoreSearch: true }).then(function (hit) {
          return (
            hit ||
            fetch(req).then(function (res) {
              if (res && res.ok) cache.put(req, res.clone());
              return res;
            })
          );
        });
      })
    );
    return;
  }
  event.respondWith(
    fetch(req)
      .then(function (res) {
        if (res && res.ok && res.type === "basic") {
          caches.open(RUNTIME_CACHE).then(function (cache) {
            cache.put(req, res.clone());
          });
        }
        return res;
      })
      .catch(function () {
        return caches.match(req, { ignoreSearch: true }).then(function (hit) {
          return hit || Response.error();
        });
      })
  );
});

self.addEventListener("message", function (event) {
  var data = event.data;
  if (!data || typeof data.type !== "string") return;
  if (data.type === "get-version") {
    event.source &&
      event.source.postMessage({ type: "sw-version", version: BUILD_VERSION });
    return;
  }
  if (data.type !== "check-update" || DEV) return;
  event.waitUntil(
    (async function () {
      try {
        var res = await fetch("./pkg/version.json", { cache: "no-store" });
        if (!res.ok) return;
        var info = await res.json();
        if (info && info.version && info.version !== BUILD_VERSION) {
          event.source &&
            event.source.postMessage({
              type: "update-available",
              version: info.version,
            });
        }
      } catch (e) {
      }
    })()
  );
});
