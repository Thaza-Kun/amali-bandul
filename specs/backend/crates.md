# Crates

> Canonical rules: `specs/compiled-spec.md`.

## Workspace layout

The repository root is a **virtual Cargo workspace** (no root package):

- `members = ["ui", "engine"]`
- `default-members = ["ui"]` — a plain `cargo build` / `cargo run` at the root builds and runs the UI only; `cargo build --workspace` builds both.

```
./
├── ui/                 # Sycamore app binary; Trunk target
└── engine/             # browser-independent library
    ├── physics/        # Rapier2D simulation, fixed 60 Hz stepping, swing detection
    └── experiment/     # measure tools, params, readings, results and export
```

There is no build logic in the root beyond workspace configuration.

## Engine (`./engine`)

Library crate; root module re-exports both modules. Depends only on `rapier2d`, `serde` and `serde_json`; no DOM/UI dependency.

- **`physics`** — the physics engine: deterministic Rapier2D 0.22 (`dim2`, `f32`, `enhanced-determinism`, `wasm-bindgen`), fixed 60 Hz timestep, threshold-crossing/swing detection and the bounded 5 s swing-sample history.
- **`experiment`** — the measure tools and experiment data: `MeasureTool`, `Rule`, `Stopwatch`, `Protractor`, `PendulumBob` presets, `Params` with variable roles, `ConfirmRow`, results (period/g, summary) and CSV/JSON export.

### Examples

Both are host-target Cargo examples in the engine crate; neither touches the DOM or WASM:

- **`headless-pendulum`** — drives `physics` alone with a fixed default parameter set at 60 Hz and prints threshold crossings, swing count, elapsed time and period. The deterministic regression harness.
- **`experiment-pendulum`** — drives one full trial through `experiment`: params and variable roles, measure-tool readings, period/g/error summary and CSV/JSON export.

Run them from the workspace root with `cargo run -p engine --example headless-pendulum` and `cargo run -p engine --example experiment-pendulum`. The root defaults to `ui`, so the `-p engine` selector is required.

## UI (`./ui`)

Binary crate and Trunk target.

- **sycamore** 0.9 — reactive DOM/SVG UI.
- **wasm-bindgen/web-sys/js-sys** — browser APIs: clipboard, download, storage, timers.
- **trunk** — builds and bundles the static app.
- **engine** path dependency — direct Rust calls into both engine modules, same WASM module, no JS bridge.
- Owns i18n, `localStorage` persistence and the UI state machine.
