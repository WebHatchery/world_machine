# The World Machine

The World Machine is a small top-down exploration RPG about repairing an
ancient infrastructure network:

> Understand the machine. Repair it. Change the world.

This vertical slice starts in Home Village. Talk to Mira about the weakening
fountain, walk through the east gate, inspect and repair Junction C, then
activate it as a separate action. The repaired control restores its original
route toward the Waterworks, so the village goes dry. Return home, hear Toma's
challenge, follow the new flow into the Waterworks, speak with Sella, inspect
the intake, then repair and activate Return Pump D to begin a visible partial
supply home.

The deterministic graph remains authoritative. Scenes and dialogue observe
the graph; they do not invent a separate water state.

## Project layout

- `src/machine.rs` owns deterministic resource propagation and component state.
- `src/state.rs` owns player scene/position, story flags, dialogue, save data,
  migration, and story-gated actions.
- `src/world.rs` owns compact room geometry, collision, proximity targets, and
  exit definitions without Macroquad presentation types.
- `src/ui.rs` and `src/ui/world_render.rs` render the world, HUD, dialogue,
  focused machine inspection, touch movement pad, and contextual interaction.
- `assets/data/` contains the typed machine graph and data-driven reactions.
- `scripts/capture_ui.ps1` captures the seven named RPG fixtures.

## Controls

Hold the visible directional pad to move. Walk close to a person, machine, or
exit and tap the visible `INTERACT` button. Machine panels expose `INSPECT`,
`REPAIR`, and `ACTIVATE` as distinct actions. Dialogue uses the visible
`CONTINUE` button. Save/load controls are available in the field-notes panel.
Keyboard movement and shortcuts supplement touch controls but are not needed.
Saving remains available from the visible dialogue panel; loading that save
keeps the story progress and closes the transient conversation.

## Verification

From this directory:

```text
cargo fmt --all
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
./publish.ps1
```

Capture the developer fixtures with:

```powershell
./scripts/capture_ui.ps1
```

The fixture names are `opening`, `before_first_repair`, `after_first_repair`,
`after_first_activation`, `village_consequence`, `waterworks_arrival`, and
`after_waterworks_activation`. They seed coherent playable saves directly so
visual verification does not depend on replaying the full chain.

## Scope

The slice intentionally excludes combat, crafting, inventory, economy,
settlement management, procedural generation, skill trees, and the Foundry as
a playable destination. Those systems remain future-facing data only.
