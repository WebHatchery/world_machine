# The World Machine: Game Design Document

## High concept

The World Machine is a persistent exploration RPG about repairing an enormous
ancient mechanism that people already live inside. The player investigates
broken infrastructure, repairs existing machines, changes routes, and watches
those choices propagate into villages, workshops, transport and the wider
world.

The core fantasy is: understand the machine, repair it, change the world.

## Design pillars

1. Persistent transformation. Returning to an old place should reveal changed
   water, lights, machinery, routes, vegetation or NPC activity.
2. Interconnected systems. Power, water, pressure, cooling and parts cross
   district boundaries through explicit dependencies.
3. Gradual restoration. Locations move through meaningful conditions instead
   of a single broken/fixed flag.
4. Understandable maps. The world is a connected cutaway; dependency diagnosis
   is the primary puzzle and every graph edge has a visible physical route.
5. Existing infrastructure. The player repairs and modifies the world that
   exists. They do not build a factory, colony or settlement from scratch.
6. Visible cause and effect. Active systems are shown with color, movement,
   flow and world reactions.
7. Consequences. Restoring the original route may not be best for the people
   who adapted to the broken one.

## Player loop

Explore a district, inspect a component, trace its requirements, repair or
activate it, observe deterministic propagation, and return to places that have
changed. Early play asks the player to restore what is broken. Later play asks
which connected communities should receive scarce output.

## First region

Home Village, route control, and the Waterworks share one continuous hydraulic
district. The Upper Reservoir, Pressure Pump B, Filtration Tower, Water
Junction C, intake cistern, Return Pump D, village overflow, and village return
are simultaneously visible. The Foundry's cooling loop and workshop remain
future-facing data in this milestone.

The opening circuit is deliberately small but crosses all three districts:

    Village Generator A -> Pressure Pump B -> Filtration Tower
    Upper Reservoir -----> Pressure Pump B -> Water Junction C
    Water Junction C -----> Home Village overflow or Waterworks intake
    Waterworks intake + Village Generator A -> Return Pump D -> Home Village
    Village Generator A -> Foundry Cooling Loop -> Foundry Workshop

## Out of scope for this slice

Crafting, combat, inventory complexity, procedural generation, economy,
settlement management, skill trees and free-form construction are deferred.
The Foundry's parts output is represented as a future-facing system signal, not
as a crafting interface.
