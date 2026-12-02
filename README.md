# Makmal Bandul

A single-page pendulum lab for a 390×844 phone (and keyboard-usable on desktop). The browser app is
Sycamore 0.9 + SVG; the browser-independent `engine` crate uses Rapier2D at a fixed 60 Hz.

## Layout

- `ui/` — Sycamore binary, cargo-sycamore target, text bundles, CSS, PWA templates.
- `engine/` — `physics` (simulation, swing detection, 5 s history) and `experiment` (measure
  tools, readings, results, CSV/JSON export), plus two host examples.
- Root is a virtual workspace: `cargo build` builds only `ui`; `cargo build --workspace` builds both.

## Commands

Run from the workspace root unless noted.

```bash
cargo fmt --check
cargo test --workspace
cargo check --workspace --target wasm32-unknown-unknown
cargo run -p engine --example headless-pendulum
cargo run -p engine --example experiment-pendulum
cargo sycamore build --release --manifest-path ui/Cargo.toml
```

`ui/Sycamore.toml` already sets the public URL, so `cargo sycamore build --release` from `ui/`
works too.

For local development: `cd ui && cargo sycamore serve`.

## PWA generation

`ui/build.rs` renders `ui/public/index.html`, `ui/public/manifest.json`, and `ui/public/sw.js`
from `ui/templates/` at build time. It reads `public-url` from `ui/Sycamore.toml` and derives
the service-worker cache name `amali-bandul-v<major>.<minor>` from `ui/Cargo.toml`. Edit the
templates, never the generated files.

cargo-sycamore copies assets and then generates its own SPA shell; the `prepublish-hooks` entry
in `ui/Sycamore.toml` copies the rendered `index.html` back over it. The service worker
precaches the shell and icons listed in `STATIC_ASSETS`, deletes older `amali-bandul-v*` caches,
and falls back to the shell when offline. Offline reload works after one online load.

## Deployment

`.github/workflows/pages.yml` builds on every push to `main` and publishes `ui/dist/public` to
GitHub Pages at `/amali-bandul/`. cargo-sycamore owns all base paths.
