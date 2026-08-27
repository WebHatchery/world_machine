# RPG Vertical Slice Contract

## Slice objective

Prove the complete World Machine loop through play: exploration, conversation,
diagnosis, repair, activation, deterministic propagation, visible consequence,
social reaction, and a second repair that begins recovery.

## Playable rooms

### Home Village

The player starts here as a visible character. Mira explains the weakening
fountain and points toward the east-gate Maintenance Area. Toma reacts after
the first activation, challenges the protagonist, and unlocks the lower route
toward Waterworks. Buildings, a channel, fountain, two villagers, and two
marked exits make the water state readable without a system screen.

### Maintenance Area

The player walks to Junction C. Its inspection panel explains the misaligned
condition, current Home Village overflow route, and filtration dependency.
Repair clears the fault but leaves the accidental route unchanged. A separate
activation restores the original Waterworks route. The branching pipes and
animated flow make that propagation visible.

### Waterworks

The player follows the new incoming flow and speaks with Sella before the
Intake Cistern can be inspected. Sella points to Return Pump D. Repairing the
pump alone leaves it disabled and dry. Activating it sends a deterministic
partial flow through the return line toward Home Village and completes the
slice objective. The Waterworks exit stays locked until that activation.

## Touch-first interaction

Movement uses a visible four-way pad. The contextual `INTERACT` target only
appears when the player is close to an NPC, machine, or exit. Dialogue has
visible `CONTINUE` and `SAVE` targets; saving during dialogue preserves
story/world state and reloads with the transient panel closed. A machine can
only be inspected in its room, and
its focused panel exposes separate `REPAIR` and `ACTIVATE` buttons. No global
travel, story advance, remote repair, or circuit-dashboard button substitutes
for physical traversal.

## Authoritative state

`MachineWorld` owns the graph, component faults, enabled state, routing change,
resource inputs/outputs, derived statuses, reactions, and restoration. The
session owns scene, safe player position, current objective, story flags,
dialogue, and the selected inspection. Rendering reads those values.

The opening graph is:

```text
Upper Reservoir + Village Generator
        -> Pressure Pump B -> Filtration Tower -> Junction C
                                                    -> Home Village overflow (initial)
                                                    -> Waterworks intake (after activation)
Filtration pressure -> Return Pump D (after repair + activation)
        -> partial Home Village return supply
```

Initial village water is intentionally weak but present. Junction repair does
not reroute. Junction activation changes `water_supply` to `waterworks`,
removing village input and activating the Waterworks intake. Return Pump D is
initially damaged and disabled; only its activation produces the partial
return flow.

## Persistence and fixtures

The versioned save stores scene, player position, objective/story flags,
component runtime state, enabled route connections, routing changes, and
derived reactions. Loading clamps a saved player position to a safe room,
refreshes the graph, and intentionally does not restore transient dialogue.
Older field-log shapes migrate to a coherent Home Village session.

Capture fixtures are named `opening`, `before_first_repair`, `after_first_repair`,
`after_first_activation`, `village_consequence`, `waterworks_arrival`, and
`after_waterworks_activation`.

## Definition of done

- The sequence is completable with visible touch/click targets alone.
- The player physically traverses Home Village, Maintenance Area, and
  Waterworks.
- NPC dialogue establishes the problem, reacts to the loss, and directs the
  Waterworks investigation.
- Sella is a required, state-reactive Waterworks guide before the intake can
  be inspected and acknowledges the partial return after activation.
- Machines require proximity and expose inspect, repair, and activation.
- First activation visibly removes village water and supplies Waterworks via
  the deterministic graph.
- Returning home shows a dry persistent fountain/channel and changed dialogue.
- Return Pump D visibly begins partial supply after separate repair and
  activation.
- Save/load, migration, and capture fixtures restore coherent RPG states.
- `cargo fmt --all`, tests, Clippy with warnings denied, the source-size gate,
  and `publish.ps1` pass.
- Verification captures and `catalog_thumbnail.png` show the playable world,
  not the former circuit dashboard.
