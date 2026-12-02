# User Journey

The app is a single-page pendulum lab. The wireframes in `specs/ui/wireframe/` are the authoritative UI layout.

> Canonical formulas, guards, state transitions and failure-mode rules are in `specs/compiled-spec.md`; where this flow is silent, that document decides.

## Flow

1. **Setup (default)** — The experiment view shows stopwatch/count, pendulum, and length/angle readouts. Bottom bar: Setup, Confirm (finish, enabled once a reading exists), Reset, Start/Stop.
2. **First-open guidance** — On first open (no saved `pendulum_params`), the Setup modal opens automatically and walks the student through variable selection in order: Bob → Length → Release Angle. Each step highlights the active variable row; the student picks a value and presses Select to advance. Back returns to the previous variable; Skip dismisses guidance and leaves defaults. Completing or skipping persists `pendulum_params` and closes the modal to the Setup view. Guidance does not reappear once params exist.
3. **Setup modal** — Setup opens Variables: Bob, Length, Release Angle. Each row shows its current value and constant/manipulated role.
4. **Variable modal** — Selecting a variable opens its visual tool, a stepper/input, a constant/manipulated toggle, and Select. Edits commit immediately to `pendulum_params`.
5. **Running** — Start creates a fresh `Simulation` with current params. Physics advances at fixed 60 Hz steps. The stopwatch starts automatically on the first inward threshold crossing; after that, the swing count increments once per complete oscillation over the threshold (outward crossing plus the return crossing).
6. **Stop modal** — While running, the Start button becomes Stop. Pressing Stop freezes physics/time and opens a modal showing the current reading (time and swing count) with **Confirm** and **Discard**. **Confirm** adds the current reading to the readings table; **Discard** drops the just-stopped reading (no row is added). Both close the modal, reset the simulation, and return to the stopped state; press Start to begin the next trial.
7. **Results** — The bottom-bar Results button opens `modal-result.puml`: a table of all readings (manipulated variables leftmost, then constants, then time/swing/period) with **Continue** and **Analysis** buttons. **Analysis** opens the `analysis.puml` page (empty graph paper on top, the same readings table below, and a bottom bar with **x**/**y** buttons above **Back**; **x**/**y** start empty; picking a variable fills its button, and once both are chosen the readings appear as points on the graph); **Continue** closes the modal and starts a new experiment (Setup).

## Notes

- `swing_threshold` exists in params/export/physics (default 0° = vertical) but has no wireframe or UI control; changing it requires code/data, not the current UI.
- All user-facing strings come from the English and Malay text bundles; English is embedded for first offline load.
