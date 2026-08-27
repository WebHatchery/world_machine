# Vertical Slice Contract

## Slice objective

Prove that one repairable infrastructure graph can create a readable,
persistent world consequence across three connected districts.

## Included systems

- Nine typed machine components in Home Village, Waterworks and Foundry.
- Directed power, water, pressure, cooling and parts connections.
- Explicit component faults and repair state.
- Deterministic propagation with headless unit tests.
- Inspect, repair, activate/disable and reroute interactions.
- Derived district restoration milestones.
- Data-driven world reactions.
- Versioned save/load with migration.
- Visible touch/click targets for every required interaction.

## Opening playable sequence

1. Start in the field log with Home Village water flowing through the first
   route and the Foundry cooling loop visibly damaged.
2. Tap machine nodes to inspect their status and dependencies.
3. Repair Foundry Cooling Loop and Foundry Workshop separately, then activate
   them to wake the foundry systems.
4. Select Water Junction C and switch the water route to the Foundry Cistern.
   Home Village loses water while the foundry cistern becomes active.
5. Switch the route back to Home Village and save the field log.
6. Disable Village Generator A to observe the full failure chain, then
   activate it and confirm that pump pressure and village water return.

## Definition of done

The slice is complete when:

- disabling Village Generator A makes Pressure Pump B wait for power, removes
  pressure output and makes Home Village water unavailable;
- reactivating the generator restores the pump, pressure and village water;
- repairing does not automatically activate a component;
- rerouting persists as a connection change and updates both destinations;
- milestones and reactions derive from machine state;
- a saved route and component state reload correctly;
- cargo test, clippy, the source-size gate and publish.ps1 pass;
- a verification capture shows the circuit, statuses and touch controls.

## Deferred

No combat, inventory, crafting UI, procedural maps, economy, skill tree,
settlement construction or large content pass belongs in this milestone.
