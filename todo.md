# TODO

## UI_STYLE review — 2026-09-20

Audit and planning only; rechecked against `dcdd671` on master. No game changes
or fresh captures were made. The four shared guidance files below match their
canonical `rust_management/docs/` copies by SHA-256. Read
`AGENTS.md`, `UI_STYLE.md`, `CODE_STANDARDS.md`, `GAME_DEVELOPMENT_GUIDE.md`,
`README.md`, and `docs/GDD.md`; no project `PROJECT_AGENTS.md` exists. Inspected
the UI, world rendering/geometry, session transitions, input dispatcher, capture
fixtures, page metadata, and relevant toolkit layout/text helpers.

Evidence: visually reviewed all seven story captures in `docs/verification/`
(`ui_opening.png`, `ui_before_first_repair.png`, `ui_after_first_repair.png`,
`ui_after_first_activation.png`, `ui_village_consequence.png`,
`ui_waterworks_arrival.png`, `ui_after_waterworks_activation.png`), each at
1280×720. They show the connected cutaway implemented by the current code;
their freshness was not established by running a build. Also inspected
`ui_gameplay.png`: it depicts obsolete separate-room gameplay and must not be
used as evidence of the current layout. No live native/browser interaction,
minimum-size, display-scaling, or touch verification was performed.

Implement in the order below: composition first, then responsive geometry,
contextual content and input/feedback. Retain the continuous source-to-village
circuit, distinct repair/activation steps, visible constraints and consequences,
and discoverable help/save/recovery. The earlier prompt and eligibility tasks
are merged into UI-03/UI-06; the remaining standards backlog is preserved below.
The existing UI-01–09 identifiers and standards backlog are retained; there
were no completed checkboxes in the incoming TODO. This follow-up merges
additional dialogue-state, dependency-discovery and capture-isolation findings
into those tasks instead of creating parallel work items. No runtime tests or
publish were run for this TODO-only audit.

### Verified findings — screenshots and/or code

- [ ] **UI-01 — Recompose normal play around the circuit and current action.**
  **Where:** exploration and machine selection; `src/ui.rs::{draw_header,
  draw_hud, progress, explore_hint, save_bar}`, `src/ui/world_render.rs::draw_frame`,
  `README.md`, `docs/GDD.md`.
  **Observed:** the seven captures show a full-width title/tagline/badge banner,
  bordered map title, and permanent FIELD NOTES stack with objective, five-step
  tracker, interaction/inspection and save panels. CLEAR remains bright red.
  The actual map is only 828×516 inside a 1280×720 canvas (about 46% of its area).
  Equal framing and repeated headings compete with tracing pipes; gameplay and
  save management share the same encompassing panel. The embedded-art count is
  implementation information, not a player decision (template-style demo residue).
  **Change:** first record the seven-question screen brief from UI_STYLE §1 for
  exploration, inspection and dialogue in the GDD, including viewport policy.
  Reduce branding to a quiet title, remove redundant map/FIELD NOTES/CURRENT
  OBJECTIVE headings and decorative nested borders, move day/progress history
  into reopenable notes, and remove the asset count from player UI. Consolidate
  the next objective and nearby action into one supporting region; replace the
  permanent save row with a separate, quiet, labelled menu entry. Keep SAVE,
  LOAD, NEW and CLEAR reachable there, with explicit descriptions and a way to
  cancel destructive choices. Reclaim the freed space for the world.
  **Accept/verify:** at 1280×720 and the minimum chosen in UI-02, the circuit is
  the dominant region and the current action is apparent within roughly one
  second; no more than 2–3 regions demand strong attention. Capture opening,
  selected junction and completed return; tap through menu/save/load/clear-cancel
  and back to play. Utilities are visibly separate from gameplay decisions.

- [ ] **UI-02 — Make world framing and controls usable below the virtual resolution.**
  **Where:** all states; `src/ui.rs::{MAP_RECT, HUD_RECT, PAD_ORIGIN, PAD_SIZE,
  movement_input, button}`, `src/ui/world_objects.rs::{screen_point, building,
  machine}`, `src/ui/world_render.rs::world_rect`, `src/game.rs::{update, draw}`,
  `src/main.rs::window_conf`, `game_page.json`. Depends on UI-01.
  **Observed:** code uniformly letterboxes a fixed 1280×720 composition with no
  responsive reflow or world zoom. Inspector controls are 30 logical pixels
  high, utility controls 32, and the movement pad 44; at an 800×450 canvas they
  would scale to 18.75, 20 and 27.5 respectively. These are code calculations,
  not device measurements. Opening capture shows the pad obscuring the player
  at spawn. README/GDD do not declare a supported minimum.
  **Change:** declare 1280×720 normal and a tested minimum (use 800×450 landscape
  as the initial validation target). Collapse supporting content into a
  dismissible sheet before shrinking text; reserve clear space for movement and
  primary actions. Use toolkit layout/pointer/camera helpers for one shared world
  transform instead of independent x/y scaling and mixed fixed-size glyphs.
  Preserve a readable whole-circuit overview; if detail needs zoom, provide
  visible zoom and reset/overview controls and touch-accessible panning. Size
  required targets to at least 44×44 logical screen/CSS pixels after scaling,
  with non-overlapping hit areas; use readable text rather than fitting all prose
  into the old rectangles.
  **Accept/verify:** test actual canvas sizes 1280×720, 1024×768 and 800×450,
  embedded and fullscreen, at 100% and 150% display scaling. Walk from spawn
  through the complete circuit using only the pad and buttons; the player and
  current target remain visible, inspector actions remain reachable, and any
  zoom/reset/resize keeps rendering and interaction aligned. Establish portrait
  behavior by inspection rather than assuming letterboxing makes it usable.

- [ ] **UI-03 — Give machine inspection enough room for diagnosis and one next action.**
  **Where:** junction, intake and return pump; `src/ui.rs::{inspection, condition,
  status_detail, inspection_status_color}`, `src/state.rs::{inspect_component,
  repair_component, activate_component}`, `src/machine.rs`. Depends on UI-01/02.
  **Observed:** the inspector squeezes CONDITION, STATUS, ROUTE, dependencies
  and FLOW into a 190-high card; its multi-line detail block is only 58 high.
  `ui_after_first_repair.png` does not display the FLOW line supplied by code.
  The pre-repair junction simultaneously says MISCONFIGURED and “All requirements
  met; output is propagating” in green, requiring the player to reconcile fault
  and flow. Activation describes restoring the original route but does not put
  its village-overflow consequence beside ACTIVATE. Disabled actions lack a
  specific adjacent reason; eligibility is duplicated in rendering code.
  **Change:** expose a session-owned inspection/action model containing current
  fault, flow/route, next legal action, prerequisite and known consequence, used
  by both renderer and dispatcher. Lead with the repairable problem and relevant
  next action (REPAIR, then ACTIVATE); distinguish “flowing but misconfigured”
  from healthy operation. Put known route effects and prerequisites beside the
  action; do not invent repair costs or remove existing constraints. Merge
  redundant CONDITION/STATUS prose, retain exact relevant output, and disclose
  longer dependency details through a labelled expandable area with scrolling.
  Explain Sella/intake story gates at INTERACT before a failed tap.
  **Accept/verify:** capture faulty, repaired-but-not-activated, active and gated
  states at normal/minimum sizes. Read every detail without clipping; exercise
  REPAIR → ACTIVATE and premature intake/return-pump attempts by touch. A player
  can explain what is wrong, why a button is disabled, and which route will
  change. Preserve repair/activation ordering regressions after test migration.

- [ ] **UI-04 — Frame dialogue around its speaker and truthful current consequences.**
  **Where:** Toma/Mira/Sella conversations; `src/ui.rs::{draw_dialogue,
  draw_game_ui, explore_hint, draw_movement_pad}`,
  `src/state.rs::{talk_to, sync_story}`, world layout from UI-02.
  **Observed:** the 1174×188 dialogue overlay covers the dry fountain and Toma
  in `ui_village_consequence.png`, obscuring the subject of the conversation.
  The background continues showing objective/progress and redundant conversation
  instructions; SAVE is grouped beside CONTINUE and part of the pad protrudes.
  **Additional code finding (not live reproduced):** Sella is reachable before
  junction activation, but her non-completion dialogue always says the restored
  route is filling the intake. Toma tests only `witnessed_village_consequence`,
  so revisiting him after return-pump activation still produces the dry-channel
  accusation. Historical flags are being presented as current water state,
  undermining the otherwise visible cause and effect.
  **Change:** reserve or reframe a dialogue area that keeps the speaker and
  relevant fountain/intake visible. Suppress inactive movement controls and
  background tutorial/action clutter while dialogue is open. Remove SAVE from
  the conversation action row; retain save access through the separate utility
  route with deliberate modal behavior. Make CONTINUE/final CLOSE the clear
  primary control without losing any dialogue lines.
  Select state-appropriate dialogue using current intake/village flow and story
  progress: distinguish the untouched route, dry village and partial return.
  Retain the earlier consequence as clearly past-tense history where relevant;
  do not block free exploration simply to avoid an out-of-order conversation.
  **Accept/verify:** capture the longest supported lines for all three NPCs at
  normal/minimum sizes. Tap through to final CLOSE and return to walking;
  background controls do not fire. Toma's dry fountain and Sella's receiving
  intake remain visually understandable while reading their dialogue.
  Also walk directly to Sella from a new game before repairing Junction C, then
  revisit all three NPCs after the partial return and after loading that save.
  Dialogue must agree with the visible water and never claim an unperformed
  repair. Add focused dialogue-state regression cases after test migration.

- [ ] **UI-05 — Replace permanent diagram captions with contextual route information.**
  **Where:** opening through partial return; `src/ui/world_render.rs::{draw_districts,
  draw_network, draw_people, draw_target}`, `src/ui/world_objects.rs::{label_box,
  machine}`, story flags in `src/state.rs`. Depends on UI-02/03.
  **Observed:** fixed 184×25 caption boxes request 8-unit source/route prose;
  machine names request 9-unit text. These are nominal code sizes, not measured
  rendered sizes: toolkit centered-text fitting has a 10-unit minimum. The
  captures still show very small labels. All branches, future return captions and the
  complete five-step progression appear at opening. In captures the village
  heading intersects the source branch and fountain text crowds the channel
  house label. The same route is described on-map and in the inspector.
  **Additional code finding:** Return Pump D names Generator A as a dependency,
  and `assets/data/connections.json` supplies its power, but `draw_network` draws
  neither that generator nor its power connection. The README/GDD describe a
  traceable circuit; the current map cannot explain this named requirement.
  **Change:** retain the full physical circuit and concise destination names
  needed for navigation, but remove caption boxes around every fact. Reveal
  explanatory route/dependency text for the nearby/selected machine or via a
  labelled tap-accessible trace mode. Quiet undiscovered return-system detail
  until Sella/intake progression earns it; do not hide visible pipes or known
  consequences. Give each current fact one home, with critical flow/dry states
  also legible through world shape/text rather than color alone. Reposition
  remaining labels after the world is enlarged.
  In the return-pump dependency disclosure, show Generator A's current supply
  and connection through a tap-accessible trace or inset. Keep this contextual
  rather than adding a permanent power dashboard, and do not invent a new
  repair interaction for the currently non-interactive generator.
  **Accept/verify:** compare opening, first activation and partial-return captures
  at normal/minimum sizes. A touch player can trace source → junction → either
  destination, discover detail without hover, and identify the dry village after
  all temporary feedback has gone. Labels do not cover pipes, people or each other.
  A player inspecting Return Pump D can locate both its intake and power source,
  understand which requirements are met, and dismiss the trace by touch.

- [ ] **UI-06 — Teach the actual controls briefly and keep help reopenable.**
  **Where:** first movement/talk/inspection and later exploration;
  `src/ui.rs::explore_hint`, `src/world.rs::WorldTarget::prompt`,
  `src/state.rs::sync_story`, `README.md`, `game_page.json`. Depends on UI-01/03.
  **Observed:** opening repeats “Talk to Mira” in objective and proximity copy,
  neither naming INTERACT; away from a target, movement instruction prose returns
  permanently. There is no help disclosure action. README claims a distinct
  INSPECT button although the actual entry control is INTERACT.
  **Change:** introduce short first-use prompts naming MOVE, INTERACT, REPAIR,
  ACTIVATE and CONTINUE/CLOSE as appropriate. Dismiss each learned instruction,
  leave a concise nearby-target label and action, and add visible reopenable HELP.
  Remove obsolete marked-exit/room wording from interaction errors; align the
  README/page controls with the final visible UI. Coordinate copy with the JSON
  migration below rather than creating another hardcoded copy system.
  **Accept/verify:** at normal/minimum sizes complete Mira → junction repair and
  activation → Toma → Sella → intake → return-pump repair and activation using
  touch alone, reopen help, and load an existing save. Completed instructions
  stay dismissed without hiding controls or leaving returning players stranded.

- [ ] **UI-07 — Distinguish action results from current machine state.**
  **Where:** interaction, repairs, activation, saves; `src/game.rs::{apply_action,
  draw, save_game}`, `src/state.rs::{record, sync_story}`, world machine rendering.
  **Observed (code):** successful INTERACT, repair and activation all emit the
  same “The world state changed” toast, including merely opening an inspector.
  Machine rotor animation uses time unconditionally even for inactive machinery.
  The journal is persisted but has no reading UI; the saved label only tests
  slot existence and can imply that subsequent changes were saved.
  **Change:** reserve short, object-specific feedback for actual changes (repaired
  versus route activated); opening a panel needs no generic success toast.
  Reflect fault/operation in world motion and shape without relying only on
  color or animation. Keep current route/output as persistent state and make
  important event details retrievable in the deferred notes view. In the utility
  menu, distinguish an existing save from progress saved since the last action.
  Keep actionable save/load failures readable until acknowledged or revisited.
  **Accept/verify:** perform both repairs/activations and save → move/act → load
  at normal/minimum sizes; wait beyond the three-second toast duration and still
  identify the route and outcome. Opening inspection causes no change alert.
  Check notification placement during dialogue and errors; overlap is currently
  unverified, so adjust placement only against observed results.

- [ ] **UI-08 — Require intentional button presses and consistent modal input.**
  **Where:** all buttons and utility/dialogue states; `src/ui.rs::{button,
  background_pointer}`, `src/game.rs::{update, apply_action}`. Depends on the
  new layout; coordinate with the existing keyboard-dispatch task below.
  **Observed (code):** `button` fires on release over a rectangle without checking
  that the press began there. A movement drag ending over an action can therefore
  be interpreted as a click; actual browser touch reproduction remains pending.
  **Change:** adopt toolkit pointer/button gesture ownership and cancellation,
  tracking the press origin and suppressing underlying actions for open modals.
  Release outside cancels; a held movement gesture cannot activate another
  control merely by ending over it. Keep mutations in the dispatcher.
  **Accept/verify:** at normal/minimum sizes test tap, press-drag-away, drag from
  MOVE onto INTERACT, and release over menu/repair actions; only intended taps
  fire once. Repeat across dialogue open/close and resize, with real touch or
  explicitly identified browser touch emulation. Add focused behavior coverage
  through public APIs after the existing test migration, not screenshot tests.

### Further inspection and acceptance evidence — not verified defects

- [ ] **UI-09 — Close visual and interaction evidence gaps after the composition changes.**
  **Where:** `scripts/capture_ui.ps1`, `GameSession::capture_fixture` in
  `src/state.rs`, `docs/verification/`, README verification notes, generated browser
  canvas from `game_page.json`. Depends on UI-01–08.
  **Gap/change:** current captures establish only static 1280×720 appearance;
  they do not prove freshness, gesture behavior, responsive readability, or error
  recovery. Refresh the seven current fixtures and retire/replace obsolete
  `ui_gameplay.png` evidence. Add only supported missing states: intake gated by
  Sella, return pump before/after repair, expanded detail/help/menu, longest
  dialogue and real save/load failure recovery. Check portrait canvas behavior,
  embedded resizing, 100%/150% display scaling, notification overlap and touch
  cancellation before claiming defects or fixes in those areas.
  **Capture limitation confirmed in code:** `GameSession::capture_fixture`
  seeds flags/positions and invokes session methods directly; it does not walk
  the touch route or pass repairs through `Game::apply_action`. Thus captures
  omit the normal action toasts and can bypass discovery/gating mistakes.
  `Game::new` also reads the existing save inventory, which the fixtures do not
  reset: the opening screenshot's SAVED label is not proof that its displayed
  scene was saved. Make future captures use isolated disposable persistence
  without clearing real player saves, and explicitly exercise empty/existing
  save states. Run the UI-04 early-Sella and post-return revisit paths separately
  from seeded fixtures, including real dispatcher feedback.
  **Accept/verify:** record actual canvas dimensions, platform, build, scene and
  input method; run UI_STYLE §9 at 1280×720, 1024×768 and the declared minimum
  (initial target 800×450). Complete the full touch route from UI-06, including
  inspection dismissal, help and utility recovery. Store captures directly in
  `docs/verification/`, replacing equivalent states. After meaningful game
  changes run `./publish.ps1` without parameters and report its result/blocker,
  plus relevant behavior tests and any remaining native/browser limitations.

## Existing shared-standards backlog

- [ ] Migrate the five `src/**/tests.rs` suites and their helpers into `tests/`; expose intentional game-logic APIs through `src/lib.rs` and use that library from `main.rs`. Remove all test-module declarations from `src/`, preserve the 27 existing behavioral tests, and consolidate related cases toward five per feature or explain distinct coverage that needs more (§11).
- [ ] Extend `GameData::validate` in `src/data.rs` to reject duplicate district/connection/reaction IDs, missing machine dependencies and milestone/reaction references, invalid reaction conditions, and invalid capacities/requirements/outputs. Add table-driven invalid-data regressions through the public loading/validation API after the test migration (§5.3).
- [ ] Move dialogue, objectives, journal messages, UI labels, notifications, and gameplay configuration from `src/state.rs`, `src/game.rs`, `src/world.rs`, and rendering modules into typed JSON under `assets/`. Include movement speed, interaction radii, world geometry, and pipe paths; share loaded positions between collision, proximity, and drawing. Keep toolkit loading and add semantic validation (§5.3).
- [ ] Split `src/ui.rs::inspection` and `src/ui/world_render.rs::draw_network`, which exceed the 100-line function maximum. Extract cohesive UI modules from the 710-line `src/ui.rs` and persistence/story modules from the 644-line `src/state.rs`; remove the shadowed `deps` binding and keep the source gate exception-free (§2.2, §4.1, §10.3).
- [ ] Move machine definition schemas and shared resource/fault types from `src/machine.rs` into named data modules so `src/data.rs` no longer depends on the simulation domain. Keep graph evaluation and mutations in the engine module (§2.1).
- [ ] Remove unused `StoryPhase::objective` and `MachineWorld::active_component_count`, and replace the ignored `_scene` parameters in `src/world.rs` with scene-independent APIs while preserving legacy save deserialization. Resolve test-only `set_enabled`/`reroute_water` through intentional public APIs or test helpers during migration, removing unexplained `#[allow(dead_code)]` attributes (§1.4, §10.2, §11.4).
- [ ] Handle discarded errors from water audio decoding in `src/game.rs` and graph restoration in `GameSession::normalize_connected_slice`. Log optional audio failures with the asset name; propagate or explicitly recover failed repair/activation operations instead of silently accepting partially restored saves (§6).
- [ ] Separate the `S` movement binding from the save shortcut in `src/game.rs::update`, and gate keyboard actions consistently with dialogue-modal controls so `N`/`L` cannot restart/load behind an open conversation. Document any changed shortcuts alongside their visible controls and add dispatcher regressions after test migration (§5.1, §7.5, §11).
- [ ] Replace the tuple returned by `src/machine.rs::evaluate_component` with a named evaluation result containing status and outputs; update simulation callers without changing deterministic propagation (§4.4).

## Settings and display

- [x] Add player-accessible Settings with a persisted Fullscreen toggle and timed Keep/Revert preview.
- [ ] Verify browser gesture entry, Keep, Revert, timeout recovery, saved
  preference after reload, and native startup preference.
