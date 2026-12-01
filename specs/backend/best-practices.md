# Best Practices

> Actual tooling: Trunk + Sycamore + flat `./ui` and `./engine` crates. Canonical rules: `specs/compiled-spec.md`.

1. **WASM optimization** — `trunk build --release`; release profile uses `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`. `wasm-opt` is currently disabled in the app shell due local fetch timeout; re-enable when available.
2. **PWA/offline** — The service worker precaches shell + translation files and discovers hashed JS/WASM/CSS from the app shell at install. Bump cache name on visible bundle/text changes. The manifest has `display: standalone`.
3. **Physics determinism** — Rapier2D `enhanced-determinism`, fixed 60 Hz step, `f32` state. Physics has no DOM/UI dependency; the engine's `headless-pendulum` example is the deterministic regression harness.
4. **Architecture** — root is a virtual workspace defaulting to the `ui` member; `./engine/physics` owns the simulation, `./engine/experiment` owns tools/params/results; `./ui` owns Sycamore UI, i18n, storage. State machine phases: Setup/Running/Results.
5. **UI text externalization** — All user-facing strings in the English/Malay text bundles, loaded into typed `I18n` signal; English embedded via `include_str!` for first offline load. No hardcoded UI strings in Rust/JS.
6. **GitHub Pages** — `trunk build --release --public-url /<repo-name>/`, publish the built static output via the Pages workflow. Trunk handles base paths; no manual `base href` editing.