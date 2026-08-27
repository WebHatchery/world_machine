# Goal: Define the Core Architecture

Review the current **The World Machine** project documents.

Design the minimum architecture required for a vertical slice.

Do not implement large amounts of content yet.

## Architecture Priorities

The game must support a persistent interconnected world where machinery has explicit state and systems affect one another.

The architecture should make it easy for AI agents to add new machine components and districts without introducing bespoke logic throughout the codebase.

## Core System Model

Design a reusable system for infrastructure components such as:

- generators
- pumps
- reservoirs
- valves
- pressure networks
- power networks
- mechanical drives
- lifts
- doors
- transport
- workshops
- maintenance machines

Each component should have explicit:

- identity
- location
- state
- requirements
- inputs
- outputs
- dependencies
- faults
- repair state

Systems should support deterministic propagation.

Example:

`Generator A`
provides power to:

`Pump B`

Pump B provides pressure to:

`Water Junction C`

Water Junction C supplies:

`Home Village`

Changing Generator A should therefore propagate through the network predictably.

## Separate Simulation From Presentation

Simulation state must not depend directly on rendering.

Example:

The simulation decides:

`Pump A = Active`

Presentation observes that state and may:

- animate the pump
- enable sound
- show flowing water
- illuminate indicators

This allows systems to be tested without loading the full game.

## Machine Faults

Support explicit fault types such as:

- seized
- damaged
- disconnected
- unpowered
- blocked
- leaking
- misconfigured
- overloaded

Avoid a generic `broken = true` model when practical.

Different faults should support different player interactions.

## World Reactions

Define a clean way for world elements to react to system state.

Examples:

When village water exceeds a threshold:

- fountain activates
- crops change state
- NPC schedules update

When rail power is restored:

- station opens
- train begins operating
- NPC traffic increases

These reactions should be data-driven where practical.

## Restoration Milestones

Locations should support restoration milestones.

For example:

`0: Abandoned`

`1: Emergency Power`

`2: Water Restored`

`3: Workshops Active`

`4: Transport Restored`

`5: Fully Operational`

Milestones should derive from meaningful system conditions rather than arbitrary progress percentages wherever possible.

## Player Interaction

Design a small interaction framework supporting actions such as:

- inspect
- repair
- activate
- manually operate
- reroute
- override

The system should be extensible for later abilities.

## Save System

Persistent state must include:

- component state
- faults
- repaired systems
- routing changes
- restoration milestones
- important NPC/world reactions

Version save data from the beginning.

## Verification

Create architecture that allows tests such as:

> Disable Generator A.

Verify:

- Pump B loses power.
- Pressure falls.
- Village water becomes unavailable.

Then:

> Repair and activate Generator A.

Verify:

- Pump B can operate.
- Pressure returns.
- Village water becomes available.

The simulation should support headless deterministic tests.

## Scope Guard

Do not add:

- crafting systems
- procedural generation
- complex combat
- skill trees
- inventory complexity
- economy simulation
- free-form building
- settlement management

unless they are essential for the vertical slice.

Prefer the smallest architecture that proves the core idea.

Finish by updating `docs/world_systems.md` and `docs/vertical_slice.md` with the resulting architecture and responsibilities.