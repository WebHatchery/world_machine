# World Systems Architecture

## Responsibilities

- `src/machine.rs` owns deterministic, presentation-independent propagation.
- `src/data.rs` owns typed schemas and toolkit-backed JSON loading.
- `src/state.rs` owns movement, story projection, actions, persistence, and migration.
- `src/world.rs` owns the connected district geometry and proximity lookup.
- `src/ui.rs` owns HUD and controls.
- `src/ui/world_render.rs` composes the complete cutaway and route states.
- `src/ui/world_objects.rs` owns reusable people, machine, pipe, and building drawing.

## Deterministic water model

```text
upper_reservoir + village_generator
    → water_pump → filtration_tower → water_junction
                                      ├→ village_water (initial overflow)
                                      └→ waterworks_intake (restored route)

waterworks_intake + village_generator
    → waterworks_return_pump
        → village_water (partial return)
```

Junction C initially enables `junction_to_village`. Repair clears its
misconfiguration but preserves that route. Activation disables the overflow
and enables `junction_to_waterworks_intake`.

The intake consumes filtered water and emits water into
`intake_to_return_pump`. Return Pump D also receives power through
`generator_to_return_pump`. Only after repair and activation can its output
travel through `return_pump_to_village`.

The simulation repeats propagation passes until resource state settles.
Rendering checks component inputs and statuses to decide which exact pipe
segments animate.

## Story projection

```text
concern heard → junction inspected → repaired → activated
    → dry fountain witnessed → Toma challenged
    → Sella consulted → intake inspected
    → return pump repaired → activated
```

All targets share one coordinate system. Walking into the village deck after
the reroute records the visible consequence. Talking to Sella records arrival
at the Waterworks without a scene transition.

## Persistence

`SaveData` stores the player, story, position, and complete machine world.
Version 0.2 normalizes the former three-room scene identifiers into the
connected district. A save containing the former `foundry_cistern` graph is
rebuilt from current definitions and its completed repair/activation flags are
replayed deterministically.

## Extension rule

Do not add another region until the connected first-water route passes player
testing. Future routes should be visible physical chains first and data graph
chains second; the two representations must use the same component endpoints.
