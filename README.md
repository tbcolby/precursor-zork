# precursor-zork

A small **original** text adventure for [Precursor](https://precursor.dev). Despite the repository name it is not Infocom's Zork: there is no Zork map, text or puzzles in it, only a six-room dungeon in the same genre ("Zork-like"). The menu entry is "Text Adventure".

## The game

Explore a six-room castle, find four treasures (spellbook, crown, gold coins, crystal orb) and put them in the trophy case in the Entrance Hall to win.

- Two puzzles: the trapdoor to the dungeon is locked until you carry the brass key; the stairs to the tower are choked with cobwebs you cut with the silver sword.
- Score out of 75: 5 per treasure the first time it's picked up, 10 per treasure the first time it goes in the case, 10 for the trapdoor, 5 for the cobwebs. Dropping and retaking, or taking out and re-banking, does not score again.
- Parser: lowercase, ignores articles (the, a, an), takes multi-word names and partial words (`take the brass key`, `x coins`, `put book in case`), and accepts `take all`.
- The move counter only counts actions that did something.
- After you win or `quit`, the game stays open: `restart` begins again, `restore` loads your save, F4 leaves.

## Commands

`N S E W U D` (or `go north`), `look`, `examine <thing>`, `take` / `drop <thing>`, `take all`, `put <thing> in case`, `unlock trapdoor [with key]`, `cut cobwebs [with sword]`, `inventory`, `score`, `help`, `save`, `restore`, `restart`, `quit`.

## Keys

| Key | Action |
|---|---|
| Type, Left/Right | Edit the command line (60 characters max) |
| Backspace | Delete a character |
| Enter | Run the command |
| Up/Down | Scroll the transcript |
| F1 | Help text |
| F2 / F3 | Save / restore (same as the `save` and `restore` commands) |
| F4 | Leave the app (autosaves first) |

Backspace edits the command line, so F4 is the exit on this screen. The menu key (centre of the D-pad) is consumed by Xous and never reaches the app.

## Storage

PDDB dictionary `zork`: `auto` is written when you leave, the app goes to the background, or you win, and is loaded on start; `slot1` is the `save` / `restore` slot. Both are versioned JSON, written only when the game changed. Data that can't be read or comes from a newer version is never overwritten, and a basis change doesn't replace a game that has unsaved progress.

## Limitations

- One map, six rooms, no NPCs, no light/dark, no verbs beyond those listed.
- The transcript keeps the last 300 lines.
- Input is the raw keyboard, not the IME line, so predictive input isn't used.
- Layout (wrapping width, row count) hasn't been checked on a device. Renode capture not yet run: `capture.py` is written but not executed; verification so far is the hosted build, clippy, lint and host tests.

## Building

Builds inside a [xous-core](https://github.com/betrusted-io/xous-core) tree. With [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit):

```bash
bin/integrate --xous-root ~/xous-core --grade ~/Dev/precursor/precursor-zork
```

Host tests alone: `cd core && cargo test`.

## Layout

```
core/src/world.rs    rooms, items, exits, scoring constants
core/src/game.rs     state, parser, verbs, save format
core/src/view.rs     transcript wrapping and scrolling
core/tests/play.rs   walkthrough, parser, save/restore tests
src/main.rs, app.rs  GAM registration, key mapping, drawing, saving
capture.py           Renode capture sequence (not yet run)
```

## Author

Tyler Colby, [Colby's Data Movers, LLC](https://colbysdatamovers.com). Licensed under the Apache License, Version 2.0 (see [LICENSE](LICENSE)).
