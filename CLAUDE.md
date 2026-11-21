# Text adventure (precursor-zork) build notes

- This is a small original adventure, not Infocom's Zork. The repo and Cargo package keep the name `zork` (the GAM app name is generated from the manifest key); the menu entry says "Text Adventure".
- World data (`core/src/world.rs`), parser, verbs and the save format (`core/src/game.rs`) are in `core/` (host-tested: `cd core && cargo test`; `core/tests/play.rs` holds a full walkthrough). Score is derived from state (masks), never stored, so it can't be farmed or desynchronised.
- Shell: `src/main.rs` routes GAM messages; `src/app.rs` maps `Key` to a `TextField`, saves and draws the wrapped transcript. Nothing ticks, so there is no pump.
- Storage (dict `zork`): `auto` (written when the app leaves/backgrounds or the game is won, loaded at start) and `slot1` (SAVE/RESTORE commands). Both are versioned JSON; unreadable or newer data is never overwritten.
- Backspace edits the command line, so the exit key is F4 only. `∴` is never delivered. Leave with `kit::leave`, never `terminate_process`.
