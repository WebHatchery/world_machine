# World Systems Architecture

## Responsibilities

- `src/machine.rs` owns presentation-independent deterministic propagation.
  It evaluates requirements, outputs, faults, enabled components, route
  connections, district progress, and data-driven reactions.
- `src/data.rs` owns typed, validated definitions and loads JSON through
  `macroquad_toolkit::data_loader`.
- `src/state.rs` owns the session projection: scene, safe player position,
  objective, story flags, dialogue, inspection focus, persistence, migration,
  and story-gated actions.
- `src/world.rs` owns compact room geometry, walkable bounds, scenery collision,
  NPC/machine/exit positions, and proximity target lookup without Macroquad
  types.
- `src/ui.rs` owns the HUD, dialogue, machine inspection, save controls, and
  touch movement pad. `src/ui/world_render.rs` draws the three rooms.
- `src/game.rs` wires input, state actions, persistence, notifications, and
  capture fixtures.

## Deterministic water model

The graph remains the source of truth for every visible water reaction:

```text
upper_reservoir + village_generator
    -> water_pump -> filtration_tower -> water_junction
                                      -> village overflow (initial)
                                      -> foundry cistern / Waterworks (activated route)
filtration pressure -> waterworks_return_pump
    -> partial village return supply (after activation)
```

The initial route is represented by the enabled `junction_to_village`
connection. Junction C carries a repairable `misconfigured` fault while the
village is still receiving its weak accidental supply. Repair clears that
fault and marks the component repaired without changing the route. The
explicit activation action calls `set_water_route("waterworks")`, which
disables the village route, enables the Waterworks route, and refreshes the
graph. `foundry_cistern` then receives water.

Return Pump D begins `needs_repair` and disabled. Repair clears its explicit
fault but leaves its output at zero. Activation enables it; its two-unit water
output travels through `return_pump_to_village`, which is enough to bring the
village component back to life as a partial supply.

The graph repeats deterministic propagation passes until the resource state
settles. Rendering only checks derived component inputs/statuses. The same
state therefore drives the village fountain, maintenance pipes, Waterworks
intake, return line, objectives, and reactions.

## Story and proximity rules

The session flags are the small narrative state machine:

```text
concern heard -> junction inspected -> junction repaired -> junction activated
    -> consequence witnessed -> village challenge heard -> Waterworks arrived
    -> Sella spoken to -> intake inspected -> Return Pump D repaired
    -> Return Pump D activated
```

Each room has a safe spawn, fixed collision rectangles, and deterministic
arrival points for each paired exit. A target is returned only within the
proximity radius. The visible contextual button then maps to one state action.
Exits reject early story steps; repair and activation reject uninspected or
wrong-room components. An open dialogue disables exploration interaction until
the player taps its visible `CONTINUE` or `CLOSE` target. This keeps the
player-facing path in the world rather than in a remote system diagram.

## Persistence

`SaveData` contains a version, `PlayerState`, and the full serializable
`MachineWorld`. `PlayerState` stores day, current scene, position, current
objective, story flags, selected component, and journal. `MachineWorld` stores
component runtime state, enabled connections, `routing_changes`, restoration,
and reaction records. Dialogue is intentionally transient: saving during a
conversation preserves the already-earned story flags, while loading resumes
with the dialogue panel closed. On load, derived inputs/statuses/reactions are
refreshed and the position is clamped to the current room bounds.

The migration callback accepts the prior small field-log shape and builds a new
coherent Home Village session. Capture fixtures use the same session shape and
seed `opening`, `before_first_repair`, `after_first_repair`, `after_first_activation`,
`village_consequence`, `waterworks_arrival`, and
`after_waterworks_activation` directly.

## Extension rule

Add future machines as validated data and connections whenever possible. Add
Rust simulation behavior only for reusable network rules. Keep new gameplay
reactions in state/world data and keep rendering as an observer of the
authoritative machine state. The Foundry remains future-facing data and is not
a playable destination in this milestone.
