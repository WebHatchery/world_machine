# The World Machine — Project Bootstrap

Create a new single-player game project called **The World Machine**.

## High Concept

The World Machine is a persistent exploration RPG about repairing and gradually reshaping an enormous ancient mechanical world.

The player is not managing a settlement, factory, colony, or workforce. They physically explore the world, investigate broken infrastructure, repair systems, reroute machinery, and see those changes propagate into settlements and other regions.

The core fantasy is:

**Understand the machine. Repair it. Change the world.**

## Opening Story

The protagonist is a curious young adult living in a small village built within ancient machinery that nobody fully understands.

The village survives using infrastructure that has been broken for generations. Residents understand practical rules such as which valves not to touch or which machinery is unsafe, but they do not understand the original systems.

The village's water supply has gradually weakened.

Against the advice of the village, the protagonist investigates an old water-control system and successfully repairs it.

The repair works correctly.

Unfortunately, the village had unknowingly survived because broken infrastructure was diverting water toward them.

Restoring the machine redirects that water elsewhere.

The village suddenly begins losing its water supply.

The protagonist is blamed and sent away with a simple immediate goal:

**Find where the water went and restore a reliable supply to the village.**

This begins the wider journey into the World Machine.

## Core Gameplay Loop

**Explore**
→ discover broken or poorly understood infrastructure

**Diagnose**
→ understand why a system is failing

**Repair / reroute**
→ interact directly with machinery

**Propagate**
→ system state affects connected infrastructure

**World changes**
→ settlements, routes, machinery, NPC activity and environments react

**New possibilities**
→ previously inaccessible or unusable systems become available

Then repeat at greater scale.

## Design Pillars

### 1. Persistent World Transformation

The player should regularly see places change because of previous actions.

Examples:

- water begins flowing through previously dry channels
- machinery starts moving
- lights return
- elevators become usable
- transport systems restart
- workshops reopen
- vegetation returns
- NPCs move into restored areas
- settlements expand naturally
- background maintenance machines resume work

The player should frequently revisit old locations and notice changes.

### 2. Interconnected Systems

Infrastructure should form explicit dependency networks.

Examples:

`Reservoir → Pump → Pressure Network → Village`

`Generator → Power Grid → Pump Station`

`Cooling → Generator → Foundry`

`Foundry → Replacement Parts → Waterworks`

Systems should cross district boundaries.

Repairing one component may affect several locations.

### 3. Gradual Restoration

Do not use simple:

`BROKEN → FIXED`

Important locations should move through multiple states.

Example:

- abandoned
- emergency power
- water restored
- primary machinery active
- transport restored
- workers return
- automated maintenance restored
- fully operational

A single region should provide substantial progression without requiring constant creation of new maps.

### 4. The Map Is Not the Puzzle

Avoid reliance on intricate handcrafted level design.

Maps should be understandable and relatively straightforward to create.

Gameplay depth comes primarily from:

- system dependencies
- machine state
- diagnosis
- resourceful repair
- rerouting
- consequences
- returning to changed areas

Do not make the project dependent on elaborate Zelda-style dungeons, platforming sequences, or bespoke environmental puzzles.

### 5. Existing Infrastructure, Not Factory Building

The World Machine already exists.

The player repairs and modifies it.

Do not turn the game into:

- Factorio
- automation strategy
- colony management
- base building
- settlement management
- free-form pipe placement
- free-form power-grid construction

The player interacts with existing infrastructure.

### 6. Visible Cause and Effect

Systems should have clear physical presentation.

Examples:

A powered pump should visibly:

- activate
- animate
- fill connected pipes
- increase gauges
- produce sound
- affect connected systems

A disabled generator should visibly appear inactive.

The game should make system state understandable from the world whenever practical.

### 7. Repair Can Have Consequences

Restoring the original machine configuration is not automatically the morally or practically correct solution.

Civilisations have adapted to broken infrastructure for generations.

Repairing something may:

- redirect water
- remove someone's power source
- reactivate hazardous infrastructure
- change transportation
- flood former settlements
- benefit one community at another's expense

Early game:

**repair what is broken**

Mid game:

**understand what systems affect**

Late game:

**redesign systems for the world that exists now**

## Character Progression

Avoid progression based mainly on percentage stat increases.

Progression should unlock new interactions.

Possible progression:

### Repair
Fix damaged machinery.

### Activate
Restart dormant systems.

### Power Bridge
Provide temporary electrical connections.

### Magnet Tether
Move heavy mechanical components.

### Reroute
Change existing infrastructure paths.

### Regulate
Control flow, pressure or output.

### Override
Bypass damaged control systems.

### Redesign
Make permanent changes beyond the machine's original configuration.

These abilities should reopen possibilities in previously visited areas.

## Tone

The world should feel:

- curious
- adventurous
- mechanical
- warm
- lived-in
- hopeful
- mysterious without becoming horror

Avoid:

- horror
- undead themes
- grimdark presentation
- constant apocalypse imagery
- abandoned-world melancholy dominating the tone

The World Machine is not dead.

It is fragmented, poorly understood and partially dormant.

People already live within it.

## AI-Agent Development Requirement

This project will be developed heavily using AI coding agents.

Architecture and content should therefore favor:

- deterministic systems
- data-driven definitions
- explicit state
- clear ownership
- modular subsystems
- automated tests
- reproducible scenarios
- simple map formats
- explicit definitions of done

Avoid systems whose quality depends primarily on subjective handcrafted level design.

Prefer:

**implement this network of machine dependencies**

over:

**make this dungeon interesting**

## Initial Region

The first major region should contain three interconnected areas.

### Home Village

The protagonist's starting location.

Initially survives using malfunctioning infrastructure.

### Waterworks

Contains:

- reservoir
- pumps
- filtration
- pressure system
- water distribution

### Foundry

Contains machinery capable of producing or repairing important mechanical components.

These three regions should depend on one another.

Example structure:

`Village generator → Waterworks`

`Waterworks → Foundry cooling`

`Foundry → replacement Waterworks parts`

The first several hours should involve gradually bootstrapping these systems.

## Initial Documentation

Before implementing major gameplay, create:

- `README.md`
- `docs/GDD.md`
- `docs/story.md`
- `docs/world_systems.md`
- `docs/progression.md`
- `docs/vertical_slice.md`

The documentation should preserve the design principles above.

Do not invent large amounts of content beyond what is necessary for the vertical slice.

Do not begin building the full game yet.