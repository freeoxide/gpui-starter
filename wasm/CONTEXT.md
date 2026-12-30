# wasm: the browser build and its test server

## Inputs

- The root library, built with the `full` feature by default.
- `index.html`, `sw.js`, `manifest.webmanifest` and `icons/`.
- `sqlite/worker.js`: our storage worker. It speaks the protocol in
  `../src/services/storage/protocol.rs`.
- `sqlite/sqlite3*`: vendored SQLite. Do not edit it by hand.

## Process

1. `just wasm-serve` runs `build.sh`, then `serve.sh` at `http://127.0.0.1:8642/`.
2. `just wasm-release` builds the optimized version, then `precompress.mjs`.

`serve_http.py` sends the COOP and COEP headers that threads need. Serve the
page from the root of the domain, because `sw.js` caches absolute paths.

## Outputs

`pkg/`, which is not committed.

## Check

`just wasm-check` and `just wasm-check-showcase`, then open the page.
