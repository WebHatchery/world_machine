# World Systems Architecture

## Responsibilities

The simulation is owned by src/machine.rs and has no Macroquad types. The UI
observes its public state and emits interaction intents; it never decides
whether a pump is powered or a village has water.

src/data.rs owns typed schemas and routes all JSON parsing through
macroquad-toolkit data_loader. The JSON files define machine identities,
locations, requirements, outputs, dependencies, initial faults, connections,
district milestones and world reactions.

src/state.rs owns the player projection and versioned persistence. It creates a
MachineWorld from data, applies player interactions, refreshes the simulation,
and migrates old save payloads.

src/ui.rs owns the presentation. Machine nodes, colored links, status labels,
milestone rows and visible touch buttons are derived from the session state.

## Component model

Each MachineComponent has:

- identity: id, name, kind, district and map location;
- machine state: enabled, repair_state and derived ComponentStatus;
- requirements: minimum resource inputs;
- inputs and outputs: deterministic resource levels;
- dependencies: component IDs used for diagnosis;
- faults: explicit seized, damaged, disconnected, leaking, blocked,
  misconfigured or overloaded values, with unpowered and blocked input hints
  derived from the current network state.

Repair clears repairable explicit faults and marks the component as repaired.
Activation is separate: a repaired component can still be disabled. This
keeps different player interactions meaningful.

## Propagation

Connections are directed and carry one ResourceKind with a capacity. Each
simulation pass copies source output into target input, evaluates requirements,
and derives status and output. The world repeats deterministic passes until
the graph settles. The initial data is acyclic, but the repeated pass shape
leaves room for later networks without bespoke component logic.

The graph currently carries power, water, pressure, cooling and parts. The
generator has enough bounded power for the pump and future foundry systems;
the water route is represented by two existing junction links, only one of
which is enabled at a time.

## Restoration and reactions

District milestone definitions list the components that must be active.
MachineWorld derives the highest satisfied milestone rather than incrementing
an arbitrary progress percentage.

Reaction definitions are data-driven. A reaction may observe one active
component or a district milestone. The vertical slice includes the village
fountain, foundry lamps and a returning maintenance crew. These are persistent
world-reaction records in the save shape and can later drive actors, audio,
animation or map presentation.

## Persistence

SaveData contains a version, player day/selection/journal, all component
runtime state, explicit faults, enabled connections, restoration milestones,
reaction records and routing_changes. Loading always refreshes derived network
values against the current definitions. This keeps save data versioned without
coupling simulation logic to rendering or storage.

## Extension rule

To add a machine, prefer one new data definition and its connections. Only add
Rust behavior when the machine introduces a reusable simulation rule rather
than a one-off story exception. New presentation belongs in UI helpers, and
new world consequences belong in reaction data.
