# The World Machine

The World Machine is a single-player exploration RPG about repairing and
gradually reshaping an enormous ancient mechanical world.

The first playable slice proves the central promise:

Understand the machine. Repair it. Change the world.

The opening circuit links Home Village, the Waterworks and the Foundry. A
generator feeds a pressure pump; the pump feeds filtration and a water
junction; the junction can supply either the village or the foundry. The
simulation makes those dependencies explicit, so disabling one component
changes every downstream state predictably.

## Project layout

- src/machine.rs contains the presentation-independent deterministic graph.
- src/state.rs owns player state, save data and migration.
- src/data.rs loads all embedded JSON through macroquad-toolkit data_loader.
- src/ui.rs renders the circuit and turns visible tap targets into intents.
- assets/data/ contains machine, connection, district and reaction definitions.
- docs/ contains the game design and vertical-slice contract.

## Run and verify

From this directory:

    cargo fmt --all
    cargo test --all-features
    cargo clippy --all-targets --all-features -- -D warnings
    ./publish.ps1

The browser build uses embedded data and macroquad-toolkit persistence, so no
runtime filesystem access is required for the game to start.

## Touch-first controls

Tap a machine node to select it. The field log then exposes INSPECT, REPAIR,
DISABLE or ACTIVATE, and the Water Junction exposes the route switch. The
bottom controls create a new log, save, load or clear the current field log.
Keyboard shortcuts are optional: N starts a new log, S saves, and L loads.

## Scope

This repository intentionally stops at the first architecture slice. It does
not include crafting, combat, inventory, procedural generation, economy,
settlement management or free-form construction.
