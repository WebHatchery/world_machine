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
