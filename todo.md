# The World Machine TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Separate movement from Save and gate modal shortcuts.** `src/game.rs::update` uses S
  for movement and saving, and exposes New/Load during dialogue. Give Save a non-conflicting
  shortcut and block gameplay/utility commands behind active conversations, while retaining visible
  controls.

- [ ] **P1 — Use intentional release actions and exclusive overlays.** Update `src/ui.rs`
  button/pointer handling so a drag-off cancels, one release produces one action, and
  dialogue/inspection/settings never forward clicks to the world.

- [ ] **P1 — Review world, inspection, and dialogue at 1920x1080.** Keep machine
  identity/fault/cost/action together and speaker/consequence text legible with visible
  Continue/Back. Share geometry between drawing, proximity, and picking.

- [ ] **P1 — Validate graph resource ranges.** Extend `src/data.rs::GameData::validate` to reject
  invalid capacities, requirements, and outputs before graph evaluation.

- [ ] **P1 — Report restoration and audio errors.** Handle failed repairs/activation during
  `GameSession::normalize_connected_slice` explicitly, and preserve water-audio decode diagnostics
  from `src/game.rs`; reject or clearly recover a partially invalid save.

- [ ] **P2 — Replace permanent captions with contextual route knowledge.** In
  `src/ui/world_render.rs` and `world_objects.rs`, foreground current flow, selected targets, and
  changed machine state; keep optional route explanations, history, and completed teaching behind
  reopenable Help/details.

- [ ] **P2 — Finish typed content and domain boundaries.** Move dialogue/objectives/copy,
  movement/radii/world geometry, and pipe paths into validated JSON. Move schemas/shared
  fault/resource types into data modules and return a named component evaluation result.

- [ ] **P2 — Extract large responsibilities and migrate retained suites.** Split inspection/network
  rendering and state persistence/story functions, remove dead helpers and unused parameters, and
  move policy-eligible tests/helpers through a library seam into `tests/`.

- [ ] **P2 — Verify the complete waterworks loop locally.** Use agent input from Mira through
  Junction C, the original route, Toma/Sella, intake, and Return Pump D; include save/reload, dialog
  interruption, and display-preview Keep/Revert/timeout with browser fullscreen requests stubbed
  during unattended checks.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The reference is 1280x720. Check for a capture override before changing startup behavior.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Exploration** (`src/ui.rs`, `src/ui/world_render.rs`).
  Field Notes, Current Objective and five progress markers repeat the route.
  Replace the framed tracker with one next step. Defer completed milestones. Keep
  live or trace state, movement and Interact by the visible network. Check village
  entry and return after activation.

- [ ] **Machine inspection** (`src/ui.rs`, `src/ui/world_objects.rs`).
  Condition and status repeat above the dependency block. Remove inner rules and
  show only the blocking dependency and flow consequence near Repair or Activate.
  Expand full routing on demand. Check damaged, repaired pending and active pump.

### P2

- [ ] **Dialogue and village consequences** (`src/ui.rs`).
  Mute the objective panel during conversation and remove duplicate save framing.
  Keep speaker, consequence and Continue or Close above the map. Verify long lines
  and return to movement.

- [ ] **Field log and menu** (`src/ui.rs`).
  Move Load and Clear from the persistent bar into Menu. Drop the saved-state
  plate after acknowledgement. Keep unsaved state, errors and explicit destructive
  confirmation visible. Test missing save and cancellation.
