# Text Adventure Engine — Build Notes
## What This Is
Classic text adventure (interactive fiction) engine for Precursor.
## Key Decisions
- 6-room dungeon with directional exits (N/S/E/W/U/D)
- Items can be portable or scenery (non-portable)
- Verb parser with 9 commands and partial name matching
- Terminal-style scrollable output with command prompt
- Score: +5 per item collected
- 2 states: Playing, Help
