# Goal: Turn the Existing Simulation into the First Playable RPG Vertical Slice

Work in the existing **The World Machine** Rust project. The current project is
not a throwaway prototype: it already contains a useful deterministic machine
simulation, data loading, persistence, and headless tests. Preserve and reuse
that foundation.

However, the current player-facing build is not the intended game. It presents
the machine network as a full-screen field-log/dashboard and lets the player
advance between named areas with UI buttons. That proves a simulation, but it
does not prove the documented exploration RPG.

Build the smallest complete, playable vertical slice in which the player
controls a character, physically explores a few small locations, talks to NPCs,
interacts with machinery in the world, and returns to see persistent physical
and social consequences.

The core fantasy remains:

> Understand the machine. Repair it. Change the world.

## Authority and scope

Treat these documents as the product intent, in this order:

1. `The World Machine — Codex Project Bootstrap Prompt.md`
2. `The World Machine — First Vertical Slice Prompt.md`
3. `docs/GDD.md`, `docs/story.md`, and `docs/progression.md`
4. The existing architecture and implementation

`docs/vertical_slice.md` and `README.md` currently describe the architecture
slice that was built, not the RPG slice that is now required. Update them to
match the playable result.

Do not restart the project and do not replace the deterministic graph with
scene-scripted special cases. Retain useful existing systems, but change the
primary game presentation and progression wherever the current dashboard
conflicts with the RPG experience below.

## Required player experience

Implement this complete sequence:

1. The player starts as a visible, controllable character in **Home Village**.
2. The player can walk around, see a weakening water channel or fountain, and
   talk to the minimum necessary villagers to learn that the supply is failing.
3. The player walks through a visible exit into the nearby **Maintenance Area**.
4. The player approaches the dormant water-control machine and uses an in-world
   interaction target to inspect it.
5. Inspection explains its condition, current route, and relevant dependency in
   plain language.
6. The player repairs the machine, then activates it as a distinct action.
7. Activation restores the machine's original routing and sends water away from
   Home Village toward the Waterworks.
8. The changed flow must be visible in the Maintenance Area. It must also update
   the underlying deterministic infrastructure state.
9. The player physically returns to Home Village. The channel has drained or
   visibly weakened, the fountain has stopped, and villagers have changed
   dialogue or behavior.
10. A villager blames or challenges the protagonist and gives the immediate
    objective: find where the water went and restore a reliable village supply.
11. The player leaves through the route to **Waterworks** and physically arrives
    in a small playable Waterworks scene.
12. The player follows visible water flow, inspects the receiving machinery, and
    discovers where the water is going.
13. The player repairs and separately activates one additional Waterworks
    component, such as Return Pump D.
14. That repair starts a partial return supply toward Home Village. The
    Waterworks machinery and pipes visibly change, the objective updates, and
    the slice reaches a clear completion state.

The slice must demonstrate this loop through play, not through menu narration:

**exploration → conversation → diagnosis → repair → activation → deterministic
propagation → visible world change → return and social consequence → further
exploration and repair**

## Playable spaces

Create only three compact, readable top-down spaces:

### Home Village

- A visible player start.
- A fountain, trough, channel, pipe, or similar water presentation whose state
  is obvious without opening a system screen.
- A few buildings or props to make it read as a lived-in settlement.
- Only the NPCs needed to establish the problem and react to the consequence.
- A walkable exit to the Maintenance Area and, once narratively appropriate, a
  walkable route toward Waterworks.

### Maintenance Area

- The initial water-control machine.
- Visible pipes/channels that make the before-and-after route understandable.
- Enough space for approach, inspection, repair, activation, and observation.
- A walkable return route to Home Village.

### Waterworks

- A small initial portion of the region, not the full district.
- Visible incoming water that is dry before the first machine activation and
  flowing afterward.
- One inspectable, repairable, separately activatable component that begins a
  partial return supply.
- A clear visual indication of the partial return route becoming active.

These may be fixed-screen rooms with simple collision. Do not spend the slice on
large maps, elaborate level design, or a general-purpose editor. Simple
data-driven scene definitions are preferred if they reduce bespoke Rust logic.

## RPG interaction requirements

- Render a visible player character in the world.
- Support smooth movement and basic collision with scenery or room bounds.
- Every required action must be completable in the browser with visible
  touch/click controls. Provide an on-screen movement control (for example a
  virtual stick or directional pad) and a visible contextual interaction
  button. Keyboard controls may supplement these controls.
- Interaction is proximity-based. The player must approach an NPC, machine, or
  exit; selecting remote nodes from a global circuit diagram is not gameplay.
- Provide short dialogue boxes with speaker names and a visible **CONTINUE** (or
  choice) target. Keep dialogue concise and state-reactive.
- Provide a small current-objective display.
- Provide a focused machine inspection panel only while interacting with a
  nearby machine. It may show condition, inputs, outputs, route, and available
  actions.
- Repair and activation are separate actions. Repair clears the eligible fault;
  it does not silently start the machine. For the first control machine,
  activation is the moment that changes the route.
- Story progression must be driven by in-world actions, travel, and
  conversations. Do not use a generic `ADVANCE STORY`, `ENTER AREA`, or
  `TRAVEL TO ...` dashboard button as the primary path.
- A circuit/field-log view may remain as a secondary diagnostic overlay if it
  helps the fantasy, but it must not replace exploration and must not permit
  remote repair, activation, or travel.

## Narrative and world-state requirements

Use the smallest cast that clearly communicates the story. Suggested roles are
a guardian or family member, a practical village worker or elder, and a
Waterworks resident/worker. Combining roles is acceptable.

Dialogue must react to meaningful state, including at least:

- before the first repair: concern about weakening water;
- after redirection: recognition that the player's action caused the loss;
- after the village consequence is witnessed: the instruction to investigate;
- at Waterworks: recognition of the newly restored incoming flow;
- after the second repair: acknowledgement that partial return flow has begun.

Persist the important consequences. Leaving and re-entering a scene must not
reset its water, fountain, machine, NPC, dialogue, objective, or story state.

## Infrastructure model for this slice

Adapt the existing graph so the playable opening tells the documented story:

```text
upstream water source
    -> damaged/misaligned distribution control
        -> village overflow route (initial accidental route)
        -> Waterworks intake (original route restored by player)

Waterworks pressure/input
    -> damaged return component
        -> partial village return supply
```

Exact component names may reuse existing data where that improves continuity.
The required behavior is:

- Initial state: Home Village receives weakening water through the accidental
  route; the Waterworks intake is inactive.
- After the first machine is repaired but before activation: the fault is
  cleared, but the route has not yet changed.
- After activation: Home Village loses the accidental supply and Waterworks
  visibly receives water.
- After the Waterworks repair but before activation: the component is repaired
  but produces no return flow.
- After activation: a partial village return supply becomes active.

The existing Foundry graph may remain as future-facing data if it does not
confuse the slice, but **Foundry is not a playable destination or objective in
this milestone**. Do not expand Foundry content.

The simulation remains authoritative. Rendering and dialogue observe machine
and story state; they do not independently decide whether water is flowing.

## Architecture guidance

Preserve and extend the current separation of concerns:

- `machine` owns deterministic infrastructure propagation and contains no
  Macroquad presentation types.
- `data` owns typed, validated game data and uses
  `macroquad_toolkit::data_loader` for JSON loading.
- session/state owns player location, position, objective/story flags, machine
  state, and versioned persistence.
- world/scene logic owns collision, proximity, exits, NPC interaction targets,
  and mapping simulation state into world reactions.
- UI owns HUD, dialogue, touch controls, and contextual interaction panels.
- rendering observes state and provides visible animation/feedback.

Split modules by responsibility rather than growing `ui.rs` or `game.rs` into a
monolith. Every `.rs` file, including tests, must remain at or below 800 physical
lines. Use named module files, not new `mod.rs` files. Do not introduce a new
dependency unless it removes real complexity or matches an established project
pattern.

Use simple primitives and the existing concept art as visual direction if
finished assets are unavailable. Cohesive placeholder art is acceptable; a
dashboard standing in for the world is not. The tone should be warm, curious,
lived-in, mechanical, and hopeful.

## Save and resume

Extend the versioned save shape and migration so a save restores at least:

- current scene and a safe player position;
- current objective/story step;
- repaired and activated component states;
- routing changes and derived machine state;
- witnessed world reactions and relevant NPC dialogue state.

Loading must place the player into a coherent playable state, not merely restore
the graph.

## Deterministic tests

Keep the existing useful simulation tests and add or update tests for the actual
opening contract:

1. Initial accidental routing supplies Home Village and not Waterworks.
2. Repair alone clears the first fault but does not activate or reroute.
3. Activation sends water to Waterworks and removes the accidental village
   supply.
4. The village fountain/reaction and NPC dialogue state derive from the changed
   world state.
5. Repairing the Waterworks return component alone does not produce return
   flow.
6. Activating it enables the configured partial village supply.
7. Story gates cannot be skipped by reaching an exit early or invoking actions
   out of order.
8. Save/load round-trips scene, player, story, route, component, and reaction
   state.

Keep gameplay logic deterministic where practical and isolate any animation or
cosmetic randomness from tests.

## Verification fixtures and captures

Provide explicit developer/capture fixtures for these states:

- `opening`
- `before_first_repair`
- `after_first_activation`
- `village_consequence`
- `waterworks_arrival`
- `after_waterworks_activation`

Each fixture must load directly into a coherent playable state with the player
in the relevant scene. Wire these into the existing capture workflow rather
than requiring an agent to replay the full sequence for every screenshot.

Store verification screenshots directly in `docs/verification/`, replacing
older images that represent the same state. At minimum, captures must prove:

- a controllable character in Home Village with visible touch controls;
- the village before and after losing water;
- water newly flowing at Waterworks;
- the second repair's partial return flow and completion objective.

Replace `catalog_thumbnail.png` with a representative title-screen or gameplay
capture from the RPG slice.

## Definition of done

The work is complete only when all of the following are true:

- A player can complete the entire sequence using visible touch/click targets
  without a physical keyboard.
- The player controls a character and physically traverses all three spaces.
- NPC conversations establish the problem, react to the player's mistake, and
  direct the next journey.
- Machines are approached and operated in-world through inspect, repair, and
  activation interactions.
- The first activation visibly removes village water and visibly delivers it to
  Waterworks through authoritative deterministic propagation.
- Returning to Home Village reveals persistent environmental and dialogue
  consequences.
- The Waterworks repair and activation visibly start a partial return supply.
- No dashboard button substitutes for walking, proximity, conversation, or
  observing the changed world.
- Save/load and verification fixtures restore coherent RPG states.
- `README.md`, `docs/vertical_slice.md`, `docs/story.md`, and
  `docs/world_systems.md` accurately describe the implemented RPG slice.
- `cargo fmt --all`, tests, Clippy with warnings denied, the source-size gate,
  and `./publish.ps1` all pass.
- Verification screenshots and `catalog_thumbnail.png` show the playable RPG,
  not the old circuit dashboard.

## Scope guard

Do not add combat, crafting, inventory complexity, economy, procedural
generation, settlement management, free-form construction, skill trees,
additional regions, a full Foundry, large dialogue trees, elaborate cutscenes,
or a large content/art pass.

Do not mistake more simulation breadth for progress on this goal. The task is to
make one short chain of exploration, character interaction, repair, consequence,
and return genuinely playable.

## Execution and handoff

Before editing, inspect the current code, data, tests, documentation, and current
verification capture. Make a focused implementation plan that calls out which
existing systems will be retained and which player-facing assumptions must be
replaced. Then implement the slice end to end.

After meaningful changes, run `./publish.ps1` with no parameters from the
project directory. Update the verification captures, check the working tree,
and commit the finished project according to the repository's commit-message
instructions. Report the commit hash, validation result, implemented playable
sequence, and any deliberately deferred polish.
