//! Text adventure world engine — rooms, items, verbs, parser.

extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;

/// Direction for movement.
#[derive(Clone, Copy, PartialEq)]
pub enum Dir { North, South, East, West, Up, Down }

/// An item the player can interact with.
#[derive(Clone)]
pub struct Item {
    pub name: String,
    pub description: String,
    pub portable: bool,
}

/// A room in the world.
pub struct Room {
    pub name: String,
    pub description: String,
    pub exits: [(Dir, Option<usize>); 6], // N,S,E,W,U,D -> room index
    pub items: Vec<Item>,
}

/// The game world state.
pub struct World {
    pub rooms: Vec<Room>,
    pub current_room: usize,
    pub inventory: Vec<Item>,
    pub score: u32,
    pub moves: u32,
    pub game_over: bool,
    pub output: Vec<String>,
}

impl World {
    pub fn new() -> Self {
        let mut w = Self {
            rooms: Vec::new(),
            current_room: 0,
            inventory: Vec::new(),
            score: 0,
            moves: 0,
            game_over: false,
            output: Vec::new(),
        };
        build_dungeon(&mut w);
        w.output.push(String::from("Welcome to the Precursor Dungeon!"));
        w.output.push(String::from("Type HELP for commands."));
        w.output.push(String::from(""));
        w.look();
        w
    }

    fn look(&mut self) {
        let room = &self.rooms[self.current_room];
        self.output.push(format!("== {} ==", room.name));
        self.output.push(room.description.clone());

        if !room.items.is_empty() {
            self.output.push(String::from("You see:"));
            for item in &room.items {
                self.output.push(format!("  - {}", item.name));
            }
        }

        let mut exits = String::from("Exits:");
        let dirs = [(Dir::North, "N"), (Dir::South, "S"), (Dir::East, "E"), (Dir::West, "W"), (Dir::Up, "U"), (Dir::Down, "D")];
        for (dir, label) in &dirs {
            if room.exits.iter().any(|(d, r)| *d == *dir && r.is_some()) {
                exits.push(' ');
                exits.push_str(label);
            }
        }
        self.output.push(exits);
    }

    pub fn process_command(&mut self, input: &str) {
        let lower: String = input.chars().map(|c| if c >= 'A' && c <= 'Z' { (c as u8 + 32) as char } else { c }).collect();
        let parts: Vec<&str> = lower.split_whitespace().collect();
        if parts.is_empty() { return; }
        self.output.push(format!("> {}", input));
        self.moves += 1;

        match parts[0] {
            "n" | "north" => self.go(Dir::North),
            "s" | "south" => self.go(Dir::South),
            "e" | "east" => self.go(Dir::East),
            "w" | "west" => self.go(Dir::West),
            "u" | "up" => self.go(Dir::Up),
            "d" | "down" => self.go(Dir::Down),
            "look" | "l" => self.look(),
            "take" | "get" | "grab" => {
                if parts.len() > 1 { self.take(parts[1]); } else { self.output.push(String::from("Take what?")); }
            }
            "drop" => {
                if parts.len() > 1 { self.drop_item(parts[1]); } else { self.output.push(String::from("Drop what?")); }
            }
            "inventory" | "i" => self.show_inventory(),
            "examine" | "x" => {
                if parts.len() > 1 { self.examine(parts[1]); } else { self.output.push(String::from("Examine what?")); }
            }
            "score" => self.output.push(format!("Score: {} in {} moves", self.score, self.moves)),
            "help" | "?" => self.show_help(),
            "quit" => { self.output.push(String::from("Thanks for playing!")); self.game_over = true; }
            _ => self.output.push(String::from("I don't understand that.")),
        }
    }

    fn go(&mut self, dir: Dir) {
        let room = &self.rooms[self.current_room];
        if let Some(next) = room.exits.iter().find(|(d, r)| *d == dir && r.is_some()) {
            self.current_room = next.1.unwrap();
            self.look();
        } else {
            self.output.push(String::from("You can't go that way."));
        }
    }

    fn take(&mut self, name: &str) {
        let room = &mut self.rooms[self.current_room];
        if let Some(pos) = room.items.iter().position(|i| starts_with_ci(&i.name, name)) {
            if room.items[pos].portable {
                let item = room.items.remove(pos);
                self.output.push(format!("Taken: {}", item.name));
                self.score += 5;
                self.inventory.push(item);
            } else {
                self.output.push(String::from("You can't take that."));
            }
        } else {
            self.output.push(String::from("I don't see that here."));
        }
    }

    fn drop_item(&mut self, name: &str) {
        if let Some(pos) = self.inventory.iter().position(|i| starts_with_ci(&i.name, name)) {
            let item = self.inventory.remove(pos);
            self.output.push(format!("Dropped: {}", item.name));
            self.rooms[self.current_room].items.push(item);
        } else {
            self.output.push(String::from("You don't have that."));
        }
    }

    fn show_inventory(&mut self) {
        if self.inventory.is_empty() {
            self.output.push(String::from("You are empty-handed."));
        } else {
            self.output.push(String::from("You are carrying:"));
            for item in &self.inventory {
                self.output.push(format!("  - {}", item.name));
            }
        }
    }

    fn examine(&mut self, name: &str) {
        // Check inventory first, then room
        if let Some(item) = self.inventory.iter().find(|i| starts_with_ci(&i.name, name)) {
            self.output.push(item.description.clone());
        } else if let Some(item) = self.rooms[self.current_room].items.iter().find(|i| starts_with_ci(&i.name, name)) {
            self.output.push(item.description.clone());
        } else {
            self.output.push(String::from("I don't see that."));
        }
    }

    fn show_help(&mut self) {
        self.output.push(String::from("Commands:"));
        self.output.push(String::from("  N/S/E/W/U/D - move"));
        self.output.push(String::from("  LOOK - describe room"));
        self.output.push(String::from("  TAKE item - pick up"));
        self.output.push(String::from("  DROP item - put down"));
        self.output.push(String::from("  EXAMINE item - inspect"));
        self.output.push(String::from("  INVENTORY - your items"));
        self.output.push(String::from("  SCORE - show score"));
        self.output.push(String::from("  QUIT - end game"));
    }
}

fn starts_with_ci(haystack: &str, needle: &str) -> bool {
    let h: Vec<char> = haystack.chars().map(|c| if c >= 'A' && c <= 'Z' { (c as u8 + 32) as char } else { c }).collect();
    let n: Vec<char> = needle.chars().map(|c| if c >= 'A' && c <= 'Z' { (c as u8 + 32) as char } else { c }).collect();
    if n.len() > h.len() { return false; }
    h[..n.len()] == n[..]
}

fn build_dungeon(w: &mut World) {
    // Room 0: Entrance Hall
    w.rooms.push(Room {
        name: String::from("Entrance Hall"),
        description: String::from("A grand stone hall with torches flickering on the walls. Dust motes dance in the dim light."),
        exits: [(Dir::North, Some(1)), (Dir::East, Some(2)), (Dir::South, None), (Dir::West, None), (Dir::Up, None), (Dir::Down, Some(4))],
        items: vec![Item { name: String::from("Brass Key"), description: String::from("A small brass key, slightly tarnished."), portable: true }],
    });
    // Room 1: Library
    w.rooms.push(Room {
        name: String::from("Library"),
        description: String::from("Towering bookshelves line every wall. Ancient tomes fill the air with the scent of old paper."),
        exits: [(Dir::North, None), (Dir::South, Some(0)), (Dir::East, Some(3)), (Dir::West, None), (Dir::Up, None), (Dir::Down, None)],
        items: vec![
            Item { name: String::from("Spellbook"), description: String::from("A leather-bound tome of arcane knowledge. It hums with power."), portable: true },
            Item { name: String::from("Globe"), description: String::from("A large ornate globe showing unknown continents."), portable: false },
        ],
    });
    // Room 2: Armory
    w.rooms.push(Room {
        name: String::from("Armory"),
        description: String::from("Racks of rusted weapons and dented shields. A suit of armor stands guard in the corner."),
        exits: [(Dir::North, Some(3)), (Dir::South, None), (Dir::East, None), (Dir::West, Some(0)), (Dir::Up, None), (Dir::Down, None)],
        items: vec![
            Item { name: String::from("Silver Sword"), description: String::from("A gleaming silver blade, still sharp after centuries."), portable: true },
            Item { name: String::from("Armor"), description: String::from("A full suit of plate armor. Far too heavy to carry."), portable: false },
        ],
    });
    // Room 3: Throne Room
    w.rooms.push(Room {
        name: String::from("Throne Room"),
        description: String::from("A vast chamber with a golden throne atop a marble dais. Tapestries depict ancient battles."),
        exits: [(Dir::North, None), (Dir::South, Some(2)), (Dir::East, None), (Dir::West, Some(1)), (Dir::Up, Some(5)), (Dir::Down, None)],
        items: vec![Item { name: String::from("Crown"), description: String::from("A jeweled crown resting on the throne's arm."), portable: true }],
    });
    // Room 4: Dungeon
    w.rooms.push(Room {
        name: String::from("Dungeon"),
        description: String::from("A damp, dark cell with chains on the walls. Water drips from the ceiling."),
        exits: [(Dir::North, None), (Dir::South, None), (Dir::East, None), (Dir::West, None), (Dir::Up, Some(0)), (Dir::Down, None)],
        items: vec![
            Item { name: String::from("Gold Coins"), description: String::from("A pile of 50 gold coins, glinting in the torchlight."), portable: true },
            Item { name: String::from("Skeleton"), description: String::from("The remains of a previous adventurer. Best not to linger."), portable: false },
        ],
    });
    // Room 5: Tower
    w.rooms.push(Room {
        name: String::from("Tower"),
        description: String::from("The top of a spiral staircase. Through narrow windows you see an endless forest below."),
        exits: [(Dir::North, None), (Dir::South, None), (Dir::East, None), (Dir::West, None), (Dir::Up, None), (Dir::Down, Some(3))],
        items: vec![Item { name: String::from("Crystal Orb"), description: String::from("A perfectly clear crystal sphere. Images swirl within."), portable: true }],
    });
}
