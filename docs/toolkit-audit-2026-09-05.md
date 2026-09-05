# Toolkit audit — 5 September 2026

The original review had no named migration finding. This audit moved embedded
water-loop decoding, storage, playback and stopping to SoundManager. Existing
flow conditions, one-loop guard, volume 0.16 and silent decode failure remain
unchanged. The remaining texture-manifest load now uses labeled toolkit parsing.

The game already uses shared content loading, AssetManager, EventBus,
notifications, versioned save slots and schema migration callbacks. Save schema
repair remains in `src/state.rs`. UI uses VirtualUi and shared text blocks,
surfaces and controls. Main uses the toolkit capture lifecycle.

No additional local generic content loader, storage backend, word-wrap loop,
RNG primitive or particle engine was found. Machine/world simulation and
scene drawing remain game-owned.

Final validation: 29 checks, formatting, strict all-target/all-feature Clippy
and Rust source-size limits. Default `publish.ps1` passed Windows/WebGL release
builds, Preview deployment and Project Roost tracking. The water audio and
content remain embedded, with no external runtime assets to package.
