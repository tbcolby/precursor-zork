//! Game state, parser and verbs.

use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const SAVE_VERSION: u32 = 1;
/// Transcript lines kept (oldest dropped).
pub const MAX_TRANSCRIPT: usize = 300;
/// Longest command accepted.
pub const MAX_INPUT_CHARS: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Loc {
    Room(u8),
    Inventory,
    /// In the trophy case (which stands in the Entrance Hall).
    Case,
    /// Destroyed (cobwebs, once cut).
    Gone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum End {
    Playing,
    Won,
    Quit,
}

/// What the shell must do after a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    None,
    Save,
    Restore,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    pub version: u32,
    pub room: u8,
    pub locs: Vec<Loc>,
    pub trapdoor_open: bool,
    /// Bit per item: its take-points were awarded.
    pub took_mask: u32,
    /// Bit per item: its case-points were awarded.
    pub banked_mask: u32,
    pub moves: u32,
    pub end: End,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    NewerVersion(u32),
    Corrupt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    room: u8,
    locs: [Loc; ITEMS.len()],
    trapdoor_open: bool,
    took_mask: u32,
    banked_mask: u32,
    moves: u32,
    end: End,
    out: VecDeque<String>,
}

fn initial_locs() -> [Loc; ITEMS.len()] {
    let mut l = [Loc::Gone; ITEMS.len()];
    for (i, it) in ITEMS.iter().enumerate() {
        l[i] = Loc::Room(it.start);
    }
    l
}

const ARTICLES: [&str; 6] = ["the", "a", "an", "my", "some", "please"];

impl Default for Game {
    fn default() -> Self { Self::new() }
}

impl Game {
    pub fn new() -> Self {
        let mut g = Game {
            room: HALL,
            locs: initial_locs(),
            trapdoor_open: false,
            took_mask: 0,
            banked_mask: 0,
            moves: 0,
            end: End::Playing,
            out: VecDeque::new(),
        };
        g.say("A SMALL TEXT ADVENTURE");
        g.say("Collect the four treasures and put them in the trophy case. Type HELP for commands.");
        g.say("");
        g.look();
        g
    }

    // ---- accessors ----

    pub fn room(&self) -> u8 { self.room }

    pub fn room_name(&self) -> &'static str { ROOMS[self.room as usize].name }

    pub fn moves(&self) -> u32 { self.moves }

    pub fn end(&self) -> End { self.end }

    pub fn loc(&self, item: usize) -> Loc { self.locs[item] }

    pub fn transcript(&self) -> &VecDeque<String> { &self.out }

    pub fn score(&self) -> u32 {
        let mut s = (self.took_mask.count_ones()) * TAKE_POINTS + self.banked_mask.count_ones() * CASE_POINTS;
        if self.trapdoor_open {
            s += TRAPDOOR_POINTS;
        }
        if self.locs[COBWEBS] == Loc::Gone {
            s += COBWEB_POINTS;
        }
        s
    }

    // ---- output ----

    /// Append a line to the transcript (the shell uses this for save/restore notes).
    pub fn say(&mut self, line: &str) {
        self.out.push_back(line.to_string());
        while self.out.len() > MAX_TRANSCRIPT {
            self.out.pop_front();
        }
    }

    // ---- save / restore ----

    pub fn to_saved(&self) -> Saved {
        Saved {
            version: SAVE_VERSION,
            room: self.room,
            locs: self.locs.to_vec(),
            trapdoor_open: self.trapdoor_open,
            took_mask: self.took_mask,
            banked_mask: self.banked_mask,
            moves: self.moves,
            end: self.end,
        }
    }

    /// Replace the game with saved state, validating every field. On error the
    /// current game is unchanged.
    pub fn restore(&mut self, s: &Saved) -> Result<(), LoadError> {
        if s.version > SAVE_VERSION {
            return Err(LoadError::NewerVersion(s.version));
        }
        if s.room as usize >= ROOMS.len() || s.locs.len() != ITEMS.len() {
            return Err(LoadError::Corrupt);
        }
        let item_bits = (1u32 << ITEMS.len()) - 1;
        if s.took_mask & !item_bits != 0 || s.banked_mask & !item_bits != 0 {
            return Err(LoadError::Corrupt);
        }
        let mut locs = [Loc::Gone; ITEMS.len()];
        for (i, l) in s.locs.iter().enumerate() {
            match l {
                Loc::Room(r) if *r as usize >= ROOMS.len() => return Err(LoadError::Corrupt),
                Loc::Case if ITEMS[i].kind != Kind::Treasure => return Err(LoadError::Corrupt),
                Loc::Gone if i != COBWEBS => return Err(LoadError::Corrupt),
                Loc::Inventory if ITEMS[i].kind == Kind::Fixed => return Err(LoadError::Corrupt),
                _ => {}
            }
            locs[i] = *l;
        }
        self.room = s.room;
        self.locs = locs;
        self.trapdoor_open = s.trapdoor_open;
        self.took_mask = s.took_mask;
        self.banked_mask = s.banked_mask;
        self.moves = s.moves;
        self.end = s.end;
        self.say("");
        self.say("-- game restored --");
        self.look();
        Ok(())
    }

    fn restart(&mut self) {
        let keep = std::mem::take(&mut self.out);
        *self = Game::new();
        let mut merged = keep;
        merged.push_back(String::new());
        merged.append(&mut self.out);
        while merged.len() > MAX_TRANSCRIPT {
            merged.pop_front();
        }
        self.out = merged;
    }

    // ---- parser ----

    /// Run one typed command. Returns what the shell must do next.
    pub fn step(&mut self, input: &str) -> Request {
        let input: String = input.chars().take(MAX_INPUT_CHARS).collect();
        let lower = input.to_lowercase();
        let all: Vec<&str> = lower.split_whitespace().collect();
        if all.is_empty() {
            return Request::None;
        }
        self.say(&format!("> {}", input.trim()));
        let words: Vec<&str> = all.iter().copied().filter(|w| !ARTICLES.contains(w)).collect();
        let Some((&verb, rest)) = words.split_first() else {
            self.say("I don't understand that.");
            return Request::None;
        };

        // Commands that work in every state.
        match verb {
            "restart" | "new" | "newgame" => {
                self.restart();
                return Request::None;
            }
            "save" => return Request::Save,
            "restore" | "load" => return Request::Restore,
            "score" => {
                self.say(&format!("Score: {} of {} in {} moves.", self.score(), max_score(), self.moves));
                return Request::None;
            }
            "help" | "?" => {
                self.help();
                return Request::None;
            }
            "quit" | "q" => {
                if self.end == End::Playing {
                    self.end = End::Quit;
                    self.say(&format!("Thanks for playing! Final score {} of {}.", self.score(), max_score()));
                }
                self.say("Type RESTART to play again, or leave with F4.");
                return Request::None;
            }
            _ => {}
        }
        if self.end != End::Playing {
            self.say("The game is over. Type RESTART, RESTORE or SCORE (F4 leaves).");
            return Request::None;
        }

        let turn = match verb {
            "look" | "l" if rest.is_empty() => {
                self.look();
                false
            }
            "look" | "l" => {
                let r = rest.strip_prefix(&["at"]).unwrap_or(rest);
                self.examine(r)
            }
            "examine" | "x" | "inspect" | "read" => self.examine(rest),
            "inventory" | "i" | "inv" => {
                self.inventory();
                false
            }
            "go" | "walk" | "move" | "run" => match rest.first().and_then(|w| Dir::parse(w)) {
                Some(d) => self.go(d),
                None => {
                    self.say("Go where?");
                    false
                }
            },
            "take" | "get" | "grab" => self.take(rest),
            "pick" => self.take(rest.strip_prefix(&["up"]).unwrap_or(rest)),
            "drop" | "leave" => self.drop_item(rest),
            "put" | "place" | "insert" | "store" => self.put(rest),
            "unlock" | "open" => self.unlock(rest),
            "cut" | "slash" | "attack" | "hack" | "chop" => self.cut(rest),
            v => match Dir::parse(v) {
                Some(d) => self.go(d),
                None => {
                    self.say("I don't understand that.");
                    false
                }
            },
        };
        if turn {
            self.moves = self.moves.saturating_add(1);
        }
        Request::None
    }

    /// Items whose name or alias words match every word in `noun`.
    fn matches(noun: &[&str], item: usize) -> bool {
        if noun.is_empty() {
            return false;
        }
        let def = &ITEMS[item];
        noun.iter().all(|w| def.name.split(' ').chain(def.aliases.iter().copied()).any(|n| n.starts_with(w)))
    }

    fn here(&self, item: usize) -> bool {
        match self.locs[item] {
            Loc::Room(r) => r == self.room,
            Loc::Case => self.room == HALL,
            _ => false,
        }
    }

    fn find_here(&self, noun: &[&str]) -> Option<usize> { (0..ITEMS.len()).find(|&i| self.here(i) && Self::matches(noun, i)) }

    fn find_held(&self, noun: &[&str]) -> Option<usize> {
        (0..ITEMS.len()).find(|&i| self.locs[i] == Loc::Inventory && Self::matches(noun, i))
    }

    fn the(item: usize) -> String { format!("the {}", ITEMS[item].name) }

    // ---- verbs (each returns whether a turn was used) ----

    fn look(&mut self) {
        let r = &ROOMS[self.room as usize];
        self.say(&format!("== {} ==", r.name));
        self.say(r.desc);
        let seen: Vec<String> = (0..ITEMS.len())
            .filter(|&i| matches!(self.locs[i], Loc::Room(x) if x == self.room))
            .map(|i| self.describe_item(i))
            .collect();
        if !seen.is_empty() {
            self.say(&format!("You see: {}.", seen.join(", ")));
        }
        if self.room == HALL {
            let held: Vec<&str> = (0..ITEMS.len()).filter(|&i| self.locs[i] == Loc::Case).map(|i| ITEMS[i].name).collect();
            if held.is_empty() {
                self.say("The trophy case is empty.");
            } else {
                self.say(&format!("The trophy case holds: {}.", held.join(", ")));
            }
        }
        let exits: Vec<&str> = Dir::ALL.into_iter().filter(|d| self.exit(*d).is_some()).map(|d| d.name()).collect();
        self.say(&format!("Exits: {}.", if exits.is_empty() { "none".to_string() } else { exits.join(", ") }));
    }

    fn describe_item(&self, i: usize) -> String {
        match i {
            TRAPDOOR => format!("a trapdoor ({})", if self.trapdoor_open { "open" } else { "locked" }),
            _ => ITEMS[i].name.to_string(),
        }
    }

    /// The room beyond `dir`, if the way is open.
    fn exit(&self, dir: Dir) -> Option<u8> {
        EXITS.iter().find(|e| e.from == self.room && e.dir == dir).and_then(|e| match e.gate {
            Gate::Open => Some(e.to),
            Gate::Trapdoor if self.trapdoor_open => Some(e.to),
            Gate::Cobwebs if self.locs[COBWEBS] == Loc::Gone => Some(e.to),
            _ => None,
        })
    }

    fn go(&mut self, dir: Dir) -> bool {
        if let Some(to) = self.exit(dir) {
            self.room = to;
            self.look();
            return true;
        }
        let gated = EXITS.iter().find(|e| e.from == self.room && e.dir == dir);
        match gated.map(|e| e.gate) {
            Some(Gate::Trapdoor) => self.say("The trapdoor is locked."),
            Some(Gate::Cobwebs) => self.say("Thick cobwebs block the stairs."),
            _ => self.say("You can't go that way."),
        }
        false
    }

    fn take(&mut self, noun: &[&str]) -> bool {
        if noun.is_empty() {
            self.say("Take what?");
            return false;
        }
        if matches!(noun, ["all"] | ["everything"]) {
            let list: Vec<usize> = (0..ITEMS.len()).filter(|&i| self.here(i) && ITEMS[i].kind != Kind::Fixed).collect();
            if list.is_empty() {
                self.say("There is nothing here to take.");
                return false;
            }
            for i in list {
                self.take_item(i);
            }
            return true;
        }
        match self.find_here(noun) {
            Some(i) => self.take_item(i),
            None if self.find_held(noun).is_some() => {
                self.say("You already have that.");
                false
            }
            None => {
                self.say("I don't see that here.");
                false
            }
        }
    }

    fn take_item(&mut self, i: usize) -> bool {
        if ITEMS[i].kind == Kind::Fixed {
            self.say(&format!("You can't take {}.", Self::the(i)));
            return false;
        }
        self.locs[i] = Loc::Inventory;
        self.say(&format!("Taken: {}.", ITEMS[i].name));
        // Points are awarded once per item, so drop-and-retake can't farm score.
        if ITEMS[i].kind == Kind::Treasure && self.took_mask & (1 << i) == 0 {
            self.took_mask |= 1 << i;
        }
        true
    }

    fn drop_item(&mut self, noun: &[&str]) -> bool {
        if noun.is_empty() {
            self.say("Drop what?");
            return false;
        }
        match self.find_held(noun) {
            Some(i) => {
                self.locs[i] = Loc::Room(self.room);
                self.say(&format!("Dropped: {}.", ITEMS[i].name));
                true
            }
            None => {
                self.say("You don't have that.");
                false
            }
        }
    }

    fn put(&mut self, words: &[&str]) -> bool {
        let split = words.iter().position(|w| matches!(*w, "in" | "into" | "inside" | "on"));
        let (what, target) = match split {
            Some(p) => (&words[..p], &words[p + 1..]),
            None => (words, &words[words.len()..]),
        };
        if what.is_empty() {
            self.say("Put what?");
            return false;
        }
        let Some(i) = self.find_held(what) else {
            self.say("You don't have that.");
            return false;
        };
        if target.is_empty() {
            self.say("Put it where?");
            return false;
        }
        if !(self.room == HALL && Self::matches(target, CASE)) {
            self.say("You can't put that there.");
            return false;
        }
        if ITEMS[i].kind != Kind::Treasure {
            self.say("That doesn't belong in the trophy case.");
            return false;
        }
        self.locs[i] = Loc::Case;
        self.say(&format!("The {} gleams in the trophy case.", ITEMS[i].name));
        self.banked_mask |= 1 << i;
        let all_in = (0..ITEMS.len()).filter(|&j| ITEMS[j].kind == Kind::Treasure).all(|j| self.locs[j] == Loc::Case);
        if all_in {
            self.end = End::Won;
            self.say("*** You have won! ***");
            self.say(&format!("Final score {} of {} in {} moves.", self.score() , max_score(), self.moves.saturating_add(1)));
            self.say("Type RESTART to play again, or leave with F4.");
        }
        true
    }

    fn unlock(&mut self, words: &[&str]) -> bool {
        let target = words.split(|w| *w == "with").next().unwrap_or(&[]);
        if target.is_empty() {
            self.say("Unlock what?");
            return false;
        }
        if self.here(TRAPDOOR) && Self::matches(target, TRAPDOOR) {
            if self.trapdoor_open {
                self.say("The trapdoor is already unlocked.");
                return false;
            }
            if self.locs[KEY] != Loc::Inventory {
                self.say("The trapdoor is locked. You need a key.");
                return false;
            }
            self.trapdoor_open = true;
            self.say("The brass key turns. The trapdoor swings open on a ladder leading down.");
            return true;
        }
        match self.find_here(target) {
            Some(_) => self.say("You can't open that."),
            None => self.say("I don't see that here."),
        }
        false
    }

    fn cut(&mut self, words: &[&str]) -> bool {
        let target = words.split(|w| *w == "with").next().unwrap_or(&[]);
        if target.is_empty() {
            self.say("Cut what?");
            return false;
        }
        if self.here(COBWEBS) && Self::matches(target, COBWEBS) {
            if self.locs[SWORD] != Loc::Inventory {
                self.say("You have nothing to cut them with.");
                return false;
            }
            self.locs[COBWEBS] = Loc::Gone;
            self.say("The silver blade slices through the cobwebs. The staircase is clear.");
            return true;
        }
        match self.find_here(target) {
            Some(_) => self.say("Violence isn't the answer to that."),
            None => self.say("I don't see that here."),
        }
        false
    }

    fn examine(&mut self, noun: &[&str]) -> bool {
        if noun.is_empty() {
            self.say("Examine what?");
            return false;
        }
        let found = self.find_held(noun).or_else(|| self.find_here(noun));
        match found {
            Some(CASE) => {
                self.say(ITEMS[CASE].desc);
                self.look_case();
            }
            Some(TRAPDOOR) => {
                let s = format!("{} It is {}.", ITEMS[TRAPDOOR].desc, if self.trapdoor_open { "open" } else { "locked" });
                self.say(&s);
            }
            Some(i) => self.say(ITEMS[i].desc),
            None => self.say("I don't see that."),
        }
        false
    }

    fn look_case(&mut self) {
        let held: Vec<&str> = (0..ITEMS.len()).filter(|&i| self.locs[i] == Loc::Case).map(|i| ITEMS[i].name).collect();
        if held.is_empty() {
            self.say("It is empty.");
        } else {
            self.say(&format!("It holds: {}.", held.join(", ")));
        }
    }

    fn inventory(&mut self) {
        let held: Vec<&str> = (0..ITEMS.len()).filter(|&i| self.locs[i] == Loc::Inventory).map(|i| ITEMS[i].name).collect();
        if held.is_empty() {
            self.say("You are empty-handed.");
        } else {
            self.say("You are carrying:");
            for h in held {
                self.say(&format!("  - {h}"));
            }
        }
    }

    fn help(&mut self) {
        for l in [
            "Commands:",
            "  N S E W U D, GO <dir>",
            "  LOOK, EXAMINE <thing>",
            "  TAKE / DROP <thing>, TAKE ALL",
            "  PUT <thing> IN CASE",
            "  UNLOCK <thing>, CUT <thing>",
            "  INVENTORY, SCORE",
            "  SAVE, RESTORE, RESTART, QUIT",
        ] {
            self.say(l);
        }
    }
}
