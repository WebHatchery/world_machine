# Connected Hydraulic Slice Contract

## Objective

Prove the World Machine loop through one visible circuit: exploration,
conversation, diagnosis, repair, activation, deterministic propagation,
consequence, and partial recovery.

## Playable space

The entire first-water circuit occupies one continuous cutaway:

```text
Upper Reservoir → Pressure Pump B → Filtration Tower → Junction C
                                                       ├→ village overflow
                                                       └→ Waterworks intake
                                                           ↓
                                                     Return Pump D
                                                           ↓
                                                     village return
```

Home Village occupies the lower-left deck, Junction C sits at the center, and
the Waterworks source and return machinery occupy the upper and right decks.
Pipes are never replaced by teleporting scene transitions. Active routes use
moving flow markers; inactive routes remain visible as dark infrastructure.

## Play sequence

1. Talk to Mira beside the weak fountain.
2. Follow the source pipe to Junction C.
3. Inspect and repair the misconfigured junction. Repair alone does not reroute.
4. Activate the junction. Water visibly leaves the overflow and reaches the intake.
5. Walk back to the now-dry fountain and talk to Toma.
6. Follow the bright intake branch to Sella.
7. Inspect the intake, then follow its pipe directly to Return Pump D.
8. Repair and activate the pump. The lower return line visibly supplies the fountain.

## Interaction

Movement uses a visible four-way pad. The contextual `INTERACT` target appears
only near a person or machine. Dialogue has visible `CONTINUE` and `SAVE`
targets. Focused machines expose separate `REPAIR` and `ACTIVATE` controls.
No physical keyboard is required.

## Authoritative state

`MachineWorld` owns component state, explicit inputs and outputs, routes,
derived statuses, reactions, and restoration. The return pump requires both
water from the Waterworks intake and power from Village Generator A. It cannot
create water from an unrelated pressure signal.

The session owns the player's safe position, objective, story flags, dialogue,
and selected inspection. Rendering reads those values without maintaining a
second water state.

## Definition of done

- The complete sequence is playable with visible tap/click targets.
- The source, junction, two destinations, intake feed, and return route are
  simultaneously traceable without consulting the sidebar.
- Repair and activation remain distinct actions.
- Junction activation visibly drains the village branch and fills the intake branch.
- Return Pump D visibly consumes intake water and sends a partial supply home.
- Dialogue reacts to the same graph state shown by the pipes and fountain.
- Current and prior-room saves load into a coherent connected district.
- Tests, Clippy, the source-size gate, captures, and `publish.ps1` pass.
