# Compiled specification (canonical)

Single source of truth where the spec files disagree or are silent.
Source precedence: this file > `ui/wireframe/*.puml` (authoritative layout and labels) > `ui/user-journey.md` (flow) > `backend/*` (domain/tooling) > `deployment/deployment.md` (intent).

## 1. Product contract

Single-page pendulum lab for a 390×844 phone, also keyboard-usable on desktop. Measure the period for different bobs / lengths / release angles, estimate `g`, compare with 9.81 m/s².
Stack: Sycamore 0.9 + SVG DOM UI in the flat `./ui` crate, browser-independent `./engine` library (Rapier2D 0.22, `dim2`, `f32`, `enhanced-determinism`, fixed 60 Hz), Trunk static bundle, GitHub Pages, installable PWA, offline after first load.

Crate layout: the repository root is a virtual workspace with `members = ["ui", "engine", "worksheet"]` and `default-members = ["ui"]`, so a plain `cargo build` at the root builds the UI only and `cargo build --workspace` builds all. `./worksheet` is a browser-only `ruviz-web` + Sycamore library. It exposes a framework-agnostic `Graphing` builder and a `SycamoreAdapter`/`GraphingAdapter` DOM binding; examples are `interactive` (SVG), `sycamore_adapter` (SVG through the adapter), and `interactive_web_canvas_session` (canvas), all offering hover values, drag-to-pan and wheel zoom. `./engine/physics` holds the physics engine (simulation, 60 Hz stepping, swing detection, bounded swing-sample history); `./engine/experiment` holds the measure tools, params/readings and results/export. The engine has no DOM dependency; the UI depends on it by path and calls it directly in the same WASM module. The engine ships two host-target examples: `headless-pendulum` (physics-only deterministic run printing crossings/count/time/period) and `experiment-pendulum` (full params → measure tools → results/export flow). Because the root defaults to `ui`, run them with `cargo run -p engine --example <name>`.

## 2. Canonical UI contract

| Region | Contents | Rules |
|---|---|---|
| Sticky topbar | Experiment name, language toggle (🌐) | EN/MS; choice persists |
| Main (`experiment-setup.puml`) | Values: stopwatch `MM:SS.cc`, count; pendulum SVG (stand, rod, bob, one-sided threshold); length in cm, angle in ° | Centred; no setup panel |
| Sticky bottom bar (all states) | ⚙ **Setup**, **Results**, **Reset**, **Start/Stop** | Results enabled once ≥1 reading exists; Start becomes Stop while Running |
| Setup modal (`modal-setup.puml`) | Variables list: Bob 🔓, Length 🔒, Release Angle 🔓 with current values and constant/manipulated roles | Opens from Setup button |
| Variable modals (`modal-bob-selection.puml`, `modal-angle.puml`, `modal-variable.puml`) | Visual tool (bob cards / sliding 1 mm ruler / inverted protractor pivoted at the top), −/input/+, role toggle, **Select** | Edits commit to `pendulum_params` immediately; label is **Select / Pilih** in both languages |
| Stop modal (new; no wireframe yet) | Frozen reading: time `MM:SS.cc`, swing count; **Confirm**, **Discard** | Opens automatically on Stop; Confirm adds the reading, Discard drops it; both close, reset the simulation, and return to the stopped state |
| Results modal (`modal-result.puml`) | Table: `trial`, manipulated vars, constant vars, `time_s`, `swings`, `period_s`; **Continue**, **Analysis** | Opened by bottom-bar Results button; Continue starts a new experiment (Setup); Analysis opens the Analysis view |
| Analysis view (`analysis.puml`) | Second page: empty graph paper, same readings table, empty **x**/**y** buttons above **Back** | Buttons start empty; selecting x and y labels the axes and plots each reading as a point; Back returns to the Results modal |

Table column order: manipulated variables first (leftmost) in canonical order Bob → Length → Release Angle, then constants in that same order, then `time_s`, `swings`, `period_s`. Wireframe example (`length_m` manipulated; `bob`, `angle_deg` constant) follows this rule. All action labels, including Results, Confirm, Discard, Continue, Analysis, Back, x, y and Skip, come from the text bundles.

## 3. First-open guidance

When no saved `pendulum_params` exists, the Setup modal opens automatically and walks Bob → Length → Release Angle, highlighting the active row. Select advances, Back returns, Skip dismisses with defaults. Completing or skipping persists `pendulum_params` and closes to the Setup view. Guidance never reappears once params exist. It is a guided path over the existing modals, not a phase.

## 4. State machine

Phases: `Setup` (stopped), `Running`, `Results`. The Stop modal and Setup/Variable modals are overlays; Analysis is a view under Results.

| From | Trigger | To | Guards / effects |
|---|---|---|---|
| Setup | Start | Running | Fresh simulation from current params; stopwatch 0 and stopped; count 0; history cleared |
| Running | Stop | Running (Stop modal open) | Freeze physics/time; show frozen reading |
| Stop modal | Confirm | Setup (stopped) | Append the current reading to the table; close modal; reset simulation |
| Stop modal | Discard | Setup (stopped) | Drop the just-stopped reading — no row is added and no existing row is deleted; close modal; reset simulation |
| Running (≥1 reading) | Results | Results | Open results modal; table ordered per §2 |
| Results | Analysis | Analysis view | Empty grid with empty x/y buttons + same table; both selections plot the readings; Back returns to Results |
| Results | Continue | Setup | Clear readings/results/simulation; keep params and language |
| Any | Reset | Setup | Same clear as Continue |
| Any | Setup → Select on a variable | Current phase | Params commit immediately; if Running, reset the simulation so readings cannot mix parameter sets |

Both Stop-modal actions return to the stopped Setup state with a fresh simulation; Start begins the next trial. `swings == 0` (e.g. release angle at/below threshold) disables Confirm and shows a translated "no complete oscillation" message; no division by zero. Earlier flow wording "Confirming → Save" means the Running → Results transition; there is no separate Confirming phase in the canonical model.

## 5. Data model and storage

Types below live in `./engine/experiment`; the simulation and swing samples live in `./engine/physics`.
`MeasureTool` = `precision()`, `min_value()`, `max_value()`, `read()`, `clamp(v)`, plus `snap(v) = clamp(round(v / precision) * precision)` for confirm-table edits.

| Type | Canonical fields |
|---|---|
| `Rule` | precision 0.001 m, min 0, max 0.700 m (the 1.0 m sketch is superseded by the implemented clamp) |
| `Stopwatch` | precision 0.01 s, min 0, max 3600 s, `elapsed`, `running`; `tick(dt)` saturates, `reset()` zeros and stops |
| `Protractor` | instrument range 0–180°, precision 1°; accepted `release_angle` range 0–90° |
| `PendulumBob` | `name: String`, `mass` (kg), `radius` (m). The sketch's `&'static str` cannot deserialize owned saved JSON. Presets: 100g/0.1/0.0125, 30g/0.03/0.015, 20g/0.02/0.015 |
| `Params` | bob, length_m, release_angle_deg, swing_threshold_deg (default 0° = vertical, no UI control), per-variable roles, `version: u32` (default 1) |
| `ConfirmRow` | one readings-table row: id, bob, length_m, angle_deg, time_s, swings, period_s, g_ms2, error_pct |
| `SwingSample` | t_s, direction, count; ring buffer trimmed to 5 s, diagnostic only |
| `Results` | mean_period_s, g_ms2, error_pct, trials_analysed |

Persistence: `localStorage` keys `pendulum_params` and `lang`; tolerate unknown/missing fields (`#[serde(default)]`), corrupt JSON → defaults, no panic, no destructive migration.

## 6. Measurement and results

1. Start places the bob at `release_angle_deg` with zero velocity; stopwatch stopped, count 0.
2. First **inward** crossing of `swing_threshold_deg` (angle magnitude decreasing toward vertical) starts the stopwatch at `t = 0` and resets count to 0. Time before it is excluded; the timer is never started manually.
3. One **complete oscillation** = outward crossing through the threshold toward the release side plus the following inward return. Each increments count by 1; a partial cycle does not count; opposite-side crossings are ignored (one-sided sensor).
4. Stop freezes `time_s = stopwatch.elapsed`, `swings = count`.
5. `period_s = time_s / swings`, guard `swings >= 1`.
6. Per trial: `g = 4π² · L / T²` with that trial's `L` in metres; `error_pct = |g − 9.81| / 9.81 × 100`.
7. Summary over valid trials: mean of `period_s`, mean of per-trial `g`, error from that mean, `trials_analysed = count`. The wireframe tables show trials only; the summary is computed and available to exports, with no separate summary widget specified.

Rounding: time 0.01 s, length 0.001 m (0.1 cm), angle 1°, period 0.01 s, g 0.01 m/s², error 0.1%. Store full `f32`; UI/params in degrees.

## 7. Physics stepping and failure modes

- Fixed 1/60 s accumulator; cap catch-up to 0.25 s (≤15 steps) per frame. Discard wall-clock gap after tab hide / throttled rAF instead of simulating it.
- No wall-clock input to physics: same params + same step count → same trajectory/count.
- Release angle ≤ threshold, stopwatch at 3600 s, or `swings == 0` → invalid trial, never NaN or division by zero.
- Changing a revolute-joint anchor requires re-verifying that the bob initially swings.

## 8. Analysis axes

- Selectable axis variables: `trial`, `length_m`, `bob`, `angle_deg`, `time_s`, `swings`, `period_s`. A `bob` axis plots mass in kg, labelled with the preset name.
- Both x and y start **empty**: no default variable is assigned and the graph paper shows only the empty grid. Choosing a variable fills that axis button with its name.
- Once both axes are selected, the graph plots one point per reading using that row's x and y values. Selecting only one axis leaves the grid empty.
- The selection survives Back to Results; Continue/Reset clears both axes back to empty and does not change readings.

## 9. Internationalisation and accessibility

- All user-facing strings, including errors, `aria-label`s and modal/analysis buttons, live in the English and Malay text bundles; English embedded for first offline load. No hardcoded UI strings in Rust/JS.
- Fallback: current language → English → key name, never blank or crashing; invalid saved `lang` → English.
- Keyboard: Tab order topbar → main → bottom bar; visible focus; Enter/Space activate; Escape closes a modal and restores focus to its opener; modals trap Tab; −/+ and arrow keys step by one unit, Home/End set min/max; x/y pickers fully keyboard-operable.
- Touch targets ≥44×44 CSS px; respect safe-area insets; no horizontal overflow at 390×844; graph paper has a translated text description; announcements reserved for phase/readings changes, not every timer tick.

## 10. PWA and deployment

- Build `trunk build --release --public-url /makmal-bandul/` in CI; publish the static output via the Pages workflow on push to `master`. Trunk owns base paths.
- Manifest: standalone display, `.` start_url/scope, 192 and 512 icons, theme/background `#2b2d42`. Its `version` is derived at build time from the `./ui` crate's package version — never hardcoded; the build fails on mismatch.
- Cache name `makmal-bandul-vN` derives from the same version: `N` is major concatenated with minor (crate 1.2.x → v12). Any visible change requires a version bump; no hand-editing of either version field.
- Service worker precaches shell, text bundles and hashed assets discovered from the app shell; activates by deleting old caches. Cache-first for hashed assets, network-first with cache fallback for shell/JSON; quota failure skips caching rather than breaking the page.
- Offline after one successful online load; HTTPS via GitHub Pages. `wasm-opt` currently off (≈1.2 MB wasm); re-enable when fetchable.

## 11. Exports

Engine capability (`./engine/experiment` owns CSV/JSON export); no export button appears in the current wireframes. JSON: `{ version, params, trials[], results }`; CSV columns: `trial,length_m,angle_deg,bob,time_s,swings,period_s,g_ms2,error_pct`, one row per valid trial, rounded per §6. If exposed in UI, clipboard/download failure shows a translated message and keeps the results view.

## 12. Gap register

| Gap / conflict in sources | Resolution |
|---|---|
| Crate layout/ownership underspecified; root was treated as the UI binary | §1: virtual workspace, `ui` as default member, `engine/physics` + `engine/experiment` |
| No headless verification entry point specified | §1/§13: engine examples `headless-pendulum` and `experiment-pendulum`, run with `-p engine` |
| Bottom bar says `results` in wireframe, "Confirm (finish)" in journey | §2: **Results**, enabled once a reading exists |
| Wireframe pointed at a misspelled results modal | corrected to the existing `modal-result.puml` |
| Stop-modal Discard: "removes the current reading" vs "previous reading" | §4: drop just-stopped reading; no table row added or deleted |
| Confirming phase still named in journey note | §4: removed; it means Running → Results |
| Results summary (mean/g/error) has no visible widget | §6: computed and exported; wireframe tables stay trial-only |
| Analysis x/y semantics and defaults undefined | §8: empty axes by default; both selections plot one point per reading; mass mapping and persistence |
| First-open guidance newly added to flow | §3: onboarding path over existing modals |
| Manifest/cache version hardcoded or drifting | §10: derive from crate version, fail on mismatch |
| Period formula and count rule contradictory in earlier notes | §6: `time / swings`, one count per complete oscillation |
| Stopwatch start undefined | §6.2: automatic on first inward crossing |
| Length 1.0 m vs 0.700 m; 180° protractor vs release limit | §5: 0.700 m; instrument 0–180°, release 0–90° |
| `&'static str` bob name and missing `snap()`/type shapes | §5: owned `String`, `snap()`, full row/params/results shapes |
| Zero swings / max stopwatch / background-tab catch-up | §4 guard, §7 caps and invalid-trial rules |
| Keyboard friendliness was a bare requirement | §9 concrete criteria |
| Offline expectation undefined | §10: first load online, then offline |
| Export schema undefined | §11 |

## 13. Acceptance checklist

- `cargo fmt --check`, native tests, `cargo check --target wasm32-unknown-unknown`, `trunk build --release` pass; root `cargo build` builds only `ui`, `--workspace` builds both.
- `cargo run -p engine --example headless-pendulum` and `cargo run -p engine --example experiment-pendulum` build and run on the host target with deterministic output.
- At 390×844 and 1280×900: no page errors, no horizontal overflow, bar pinned; first-open guidance Bob→Length→Release Angle works with Select/Back/Skip and persists params.
- Start → Stop → reading modal (Confirm adds, Discard drops with table unchanged, both reset to the stopped Setup state) → Results → Analysis (x/y start empty; selecting both plots one point per reading; Back retains the axes) → Continue reaches Setup and clears the axes; Malay switch translates every label; offline reload works.
- Deterministic replay: same params give same count/period; timer starts on first crossing, count advances only on complete oscillations; 5 s history pruned.
- Guards: 0 swings cannot reach results; corrupt `pendulum_params`/`lang` fall back safely; changing params while Running resets the simulation.
- Live Pages URL returns 200 with `/makmal-bandul/`-prefixed hashed assets; manifest version and cache name match the `./ui` crate version.
