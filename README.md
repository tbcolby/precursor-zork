# Text Adventure Engine

A classic text adventure (interactive fiction) engine for the [Precursor](https://precursor.dev) handheld, with a 6-room dungeon, items, verbs, and score tracking on the 336x536 monochrome 1-bit display.

## Features

- **6-room dungeon** — Entrance Hall, Library, Armory, Throne Room, Dungeon, Tower
- **7 collectible items** — Brass Key, Spellbook, Silver Sword, Crown, Gold Coins, Crystal Orb
- **9 verbs** — LOOK, TAKE, DROP, EXAMINE, INVENTORY, SCORE, N/S/E/W/U/D, HELP, QUIT
- **Score tracking** — +5 points per item collected
- **Scrollable output** — Full command history with scroll-back
- **Case-insensitive parser** — Partial name matching for items

## Architecture

- `world.rs` — Room/Item structs, 6-room dungeon builder, verb parser, game logic
- `app.rs` — 2-state machine (Playing, Help), output scroll
- `ui.rs` — Terminal-style output with command prompt
- `main.rs` — Standard Xous event loop

## Controls

| Key | Action |
|-----|--------|
| Type | Enter command |
| Enter | Execute command |
| Up/Down | Scroll output |
| Backspace | Delete character |
| Menu (∴) | Quit |

## Commands

| Command | Action |
|---------|--------|
| N/S/E/W/U/D | Move in direction |
| LOOK | Describe current room |
| TAKE item | Pick up an item |
| DROP item | Put down an item |
| EXAMINE item | Inspect an item |
| INVENTORY | Show carried items |
| SCORE | Show score and moves |
| HELP | Show command list |
| QUIT | End game |

---

## Development

This app was developed using the methodology described in [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit) — an LLM-assisted approach to Precursor app development on macOS ARM64.

---

## Author

Made by Tyler Colby — [Colby's Data Movers, LLC](https://colbysdatamovers.com)

Contact: [tyler@colbysdatamovers.com](mailto:tyler@colbysdatamovers.com) | [GitHub Issues](https://github.com/tbcolby/precursor-zork/issues)

---

## License

Licensed under the Apache License, Version 2.0.

See [LICENSE](LICENSE) for the full text.
