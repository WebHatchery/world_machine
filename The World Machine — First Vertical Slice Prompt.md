# Goal: Build the First Playable Vertical Slice

Implement the smallest playable version of **The World Machine** that proves the game's core loop.

Do not attempt to build the complete game.

## Definition of Success

A player must be able to:

1. Start in the Home Village.
2. Discover that the village water supply is weakening.
3. Enter a nearby maintenance area.
4. Inspect a dormant water-control machine.
5. Repair it.
6. Activate it.
7. Cause water to be redirected away from the village.
8. Return and visibly observe the consequences.
9. Be sent away to investigate what happened.
10. Reach the Waterworks.
11. Discover where the water is now flowing.
12. Make one additional repair that begins restoring water toward the village.

This should demonstrate:

**exploration → diagnosis → repair → system propagation → visible world change**

## Maps

Only create the minimum required spaces:

### Home Village

Small readable settlement.

Include:

- village water source
- several NPCs
- visible pipe/channel infrastructure
- entrance to maintenance area
- exit toward Waterworks

### Maintenance Area

Small machinery space containing the initial water-control system.

Do not make this an elaborate puzzle level.

### Waterworks

Small initial portion only.

Include enough infrastructure to demonstrate interconnected water systems.

Do not create the full Waterworks region.

## Initial Infrastructure

Implement a simple network similar to:

`Reservoir`
→ `Distribution Junction`
→ `Village`

At game start, the damaged junction incorrectly supplies the village.

Repairing it causes water to follow its original route toward the Waterworks network.

This should make the village water state visibly change.

## Player Interactions

For this slice only implement:

### Inspect

Shows useful machine information.

Example:

`Distribution Junction`

`Condition: Misaligned`

`Flow: Village Overflow Channel`

### Repair

Fixes an eligible fault.

### Activate

Starts repaired machinery where appropriate.

Avoid inventory requirements unless absolutely necessary.

## World-State Changes

When the initial repair occurs:

The player should visibly observe:

- village channel draining
- fountain stopping
- NPC reactions changing

At the Waterworks:

- water should visibly appear in a previously inactive system
- relevant machinery state should update

## NPCs

Use only the NPCs necessary to communicate consequences.

Suggested minimal roles:

- protagonist family member or guardian
- village elder
- practical village worker
- Waterworks resident or worker

Avoid large dialogue trees.

NPC dialogue should react to meaningful world state.

## Combat

Do not add combat to this vertical slice unless implementation is trivial and already supported.

The core game must first prove that repairing infrastructure is satisfying.

## UI

Keep UI minimal.

Provide:

- interaction prompt
- machine inspection panel
- current objective
- simple world/system feedback

Do not create extensive RPG menus.

## Testing

Add deterministic automated tests covering the opening infrastructure chain.

At minimum verify:

### Initial State

Village receives water.

### After Initial Repair

Village loses water.

Waterworks receives flow.

### After Waterworks Repair

The configured partial supply toward the village becomes available.

Also provide developer/debug commands or fixtures for loading directly into important world states.

## Verification States

Support loading the vertical slice at:

- Opening
- Before first repair
- After first repair
- Waterworks arrival
- After Waterworks repair

These states should make screenshot and regression verification easy for AI agents.

## Scope Guard

Do not expand the project beyond this slice.

Do not add:

- additional regions
- crafting
- economy
- settlement management
- procedural world generation
- large inventory systems
- elaborate skill trees
- multiple machine-system families beyond what the slice requires

The purpose of this implementation is to answer one question:

> Is exploring machinery, understanding it, repairing it, and watching the persistent world respond enjoyable?

Complete that loop cleanly before adding breadth.