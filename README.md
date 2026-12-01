# Makmal Bandul

A single-page pendulum lab for a 390×844 phone (and keyboard-usable on desktop). The browser app is
Sycamore 0.9 + SVG; the browser-independent `engine` crate uses Rapier2D at a fixed 60 Hz.

## Layout

- `ui/` — Sycamore binary, Trunk target, text bundles, CSS, PWA templates.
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
cd ui && trunk build --release --public-url /makmal-bandul/
```

`ui/Trunk.toml` already sets the public URL, so `trunk build --release` from `ui/` works too.

For local development: `cd ui && trunk serve`.

## PWA versioning

`ui/generate-pwa.sh` derives the manifest `version` and cache name `makmal-bandul-vN` from
`ui/Cargo.toml` (`N` = major concatenated with minor). `ui/public/manifest.webmanifest` and
`ui/public/sw.js` are generated, never hand-edited. After a version bump:

```bash
cd ui && ./generate-pwa.sh --write
```

Trunk's pre-build hook runs `./generate-pwa.sh --check` and fails if the generated files do not
match the crate version. The service worker precaches the shell, text bundles and hashed assets
found in `index.html`, deletes older `makmal-bandul-v*` caches, uses cache-first for hashed assets
and network-first with cache fallback for the shell/JSON. Offline reload works after one online load.

## Deployment

`.github/workflows/pages.yml` builds on every push to `master` and publishes `ui/dist` to GitHub
Pages at `/makmal-bandul/`. Trunk owns all base paths.
