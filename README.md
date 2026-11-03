# The World Machine

The World Machine is a small systemic exploration RPG about repairing an
ancient infrastructure network:

> Understand the machine. Repair it. Change the world.

The playable slice is one continuous hydraulic cutaway. The Upper Reservoir,
Pressure Pump B, Filtration Tower, Junction C, Home Village, Waterworks intake,
Return Pump D, and both village routes remain visible on the same map. Animated
flow shows where water is moving before and after every action.

Talk to Mira, follow the source pipe to Junction C, repair it, and activate the
original Waterworks route. The village overflow visibly drains. Walk back to
the fountain, hear Toma's challenge, then follow the now-bright branch to Sella
and the intake. The intake physically supplies Return Pump D; repairing and
activating that pump sends a partial return along the lower pipe to the same
village fountain.

The deterministic graph is authoritative. The cutaway, dialogue, objectives,
and reactions all observe the same resource state.

## Project layout

- `src/machine.rs` owns deterministic resource propagation and component state.
- `src/state.rs` owns movement, story flags, dialogue, saves, migration, and actions.
- `src/world.rs` owns the single district's geometry, collision, and proximity targets.
- `src/ui.rs`, `src/ui/world_render.rs`, and `src/ui/world_objects.rs` render the
  cutaway, HUD, controls, people, machines, and animated routes.
- `assets/data/` contains the typed machine graph and data-driven reactions.
- `scripts/capture_ui.ps1` captures the Settings panel and seven named story fixtures.

## Controls

Hold the visible directional pad to walk anywhere in the connected district.
Approach a person or machine and tap the visible `INTERACT` button. Machine
panels expose `INSPECT`, `REPAIR`, and `ACTIVATE` as distinct actions.
Dialogue uses `CONTINUE`. Save/load controls remain in the field-notes panel.
Open `SETTINGS` in the top bar to change the display; fullscreen changes have a
15-second Keep/Revert preview. In browsers, tap `ENTER FULLSCREEN` to apply a
saved fullscreen preference after launch. Keyboard shortcuts supplement the
visible touch controls but are not required.

## Verification

From this directory:

```text
cargo fmt --all
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
./publish.ps1
```

Capture the Settings panel and seven deterministic story states with:

```powershell
./scripts/capture_ui.ps1
```

## Scope

This experiment tests whether a connected, readable world-machine cutaway is a
stronger foundation than isolated RPG rooms. Combat, crafting, inventory,
economy, procedural generation, skill trees, the Foundry, and additional
regions remain out of scope until this route is playtested.
