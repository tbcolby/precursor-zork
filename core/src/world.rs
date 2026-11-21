//! Static world data: rooms, items, exits. The mutable state is in `game.rs`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    North,
    South,
    East,
    West,
    Up,
    Down,
}

impl Dir {
    pub const ALL: [Dir; 6] = [Dir::North, Dir::South, Dir::East, Dir::West, Dir::Up, Dir::Down];

    pub fn name(self) -> &'static str {
        match self {
            Dir::North => "north",
            Dir::South => "south",
            Dir::East => "east",
            Dir::West => "west",
            Dir::Up => "up",
            Dir::Down => "down",
        }
    }

    pub fn parse(word: &str) -> Option<Dir> {
        Some(match word {
            "n" | "north" => Dir::North,
            "s" | "south" => Dir::South,
            "e" | "east" => Dir::East,
            "w" | "west" => Dir::West,
            "u" | "up" => Dir::Up,
            "d" | "down" => Dir::Down,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Can be carried; no score value.
    Tool,
    /// Can be carried; scores when first taken and again when put in the case.
    Treasure,
    /// Scenery. Can't be taken.
    Fixed,
}

pub struct ItemDef {
    pub name: &'static str,
    /// Extra words the parser accepts for this item.
    pub aliases: &'static [&'static str],
    pub desc: &'static str,
    pub kind: Kind,
    /// Starting room.
    pub start: u8,
}

pub struct RoomDef {
    pub name: &'static str,
    pub desc: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Open,
    /// Needs the trapdoor unlocked.
    Trapdoor,
    /// Needs the cobwebs cut.
    Cobwebs,
}

pub struct Exit {
    pub from: u8,
    pub dir: Dir,
    pub to: u8,
    pub gate: Gate,
}

pub const HALL: u8 = 0;
pub const LIBRARY: u8 = 1;
pub const ARMORY: u8 = 2;
pub const THRONE: u8 = 3;
pub const DUNGEON: u8 = 4;
pub const TOWER: u8 = 5;

pub const ROOMS: [RoomDef; 6] = [
    RoomDef {
        name: "Entrance Hall",
        desc: "A grand stone hall with torches flickering on the walls. Dust motes dance in the dim light. A glass trophy case stands against the far wall, empty.",
    },
    RoomDef {
        name: "Library",
        desc: "Towering bookshelves line every wall. Ancient tomes fill the air with the scent of old paper.",
    },
    RoomDef {
        name: "Armory",
        desc: "Racks of rusted weapons and dented shields. A suit of armor stands guard in the corner.",
    },
    RoomDef {
        name: "Throne Room",
        desc: "A vast chamber with a golden throne atop a marble dais. Tapestries depict ancient battles. A spiral staircase climbs into the dark.",
    },
    RoomDef {
        name: "Dungeon",
        desc: "A damp, dark cell with chains on the walls. Water drips from the ceiling. A ladder leads back up to the hall.",
    },
    RoomDef {
        name: "Tower",
        desc: "The top of a spiral staircase. Through narrow windows you see an endless forest below.",
    },
];

pub const EXITS: [Exit; 12] = [
    Exit { from: HALL, dir: Dir::North, to: LIBRARY, gate: Gate::Open },
    Exit { from: HALL, dir: Dir::East, to: ARMORY, gate: Gate::Open },
    Exit { from: HALL, dir: Dir::Down, to: DUNGEON, gate: Gate::Trapdoor },
    Exit { from: LIBRARY, dir: Dir::South, to: HALL, gate: Gate::Open },
    Exit { from: LIBRARY, dir: Dir::East, to: THRONE, gate: Gate::Open },
    Exit { from: ARMORY, dir: Dir::West, to: HALL, gate: Gate::Open },
    Exit { from: ARMORY, dir: Dir::North, to: THRONE, gate: Gate::Open },
    Exit { from: THRONE, dir: Dir::South, to: ARMORY, gate: Gate::Open },
    Exit { from: THRONE, dir: Dir::West, to: LIBRARY, gate: Gate::Open },
    Exit { from: THRONE, dir: Dir::Up, to: TOWER, gate: Gate::Cobwebs },
    Exit { from: DUNGEON, dir: Dir::Up, to: HALL, gate: Gate::Open },
    Exit { from: TOWER, dir: Dir::Down, to: THRONE, gate: Gate::Open },
];

pub const CASE: usize = 0;
pub const KEY: usize = 1;
pub const TRAPDOOR: usize = 2;
pub const SPELLBOOK: usize = 3;
pub const SWORD: usize = 5;
pub const CROWN: usize = 7;
pub const COBWEBS: usize = 8;
pub const COINS: usize = 9;
pub const ORB: usize = 11;

pub const ITEMS: [ItemDef; 12] = [
    ItemDef {
        name: "trophy case",
        aliases: &["case", "cabinet"],
        desc: "A glass-fronted case with room for a collection of treasures.",
        kind: Kind::Fixed,
        start: HALL,
    },
    ItemDef {
        name: "brass key",
        aliases: &[],
        desc: "A small brass key, slightly tarnished.",
        kind: Kind::Tool,
        start: HALL,
    },
    ItemDef {
        name: "trapdoor",
        aliases: &["door", "trap", "hatch"],
        desc: "An iron-banded trapdoor set into the floor, with a small keyhole.",
        kind: Kind::Fixed,
        start: HALL,
    },
    ItemDef {
        name: "spellbook",
        aliases: &["book", "tome"],
        desc: "A leather-bound tome of arcane knowledge. It hums with power.",
        kind: Kind::Treasure,
        start: LIBRARY,
    },
    ItemDef {
        name: "globe",
        aliases: &[],
        desc: "A large ornate globe showing unknown continents.",
        kind: Kind::Fixed,
        start: LIBRARY,
    },
    ItemDef {
        name: "silver sword",
        aliases: &["blade"],
        desc: "A gleaming silver blade, still sharp after centuries.",
        kind: Kind::Tool,
        start: ARMORY,
    },
    ItemDef {
        name: "armor",
        aliases: &["armour", "suit"],
        desc: "A full suit of plate armor. Far too heavy to carry.",
        kind: Kind::Fixed,
        start: ARMORY,
    },
    ItemDef {
        name: "crown",
        aliases: &["jewels"],
        desc: "A jeweled crown resting on the throne's arm.",
        kind: Kind::Treasure,
        start: THRONE,
    },
    ItemDef {
        name: "cobwebs",
        aliases: &["cobweb", "web", "webs"],
        desc: "Thick grey cobwebs choke the foot of the staircase.",
        kind: Kind::Fixed,
        start: THRONE,
    },
    ItemDef {
        name: "gold coins",
        aliases: &["gold", "pile"],
        desc: "A pile of 50 gold coins, glinting in the torchlight.",
        kind: Kind::Treasure,
        start: DUNGEON,
    },
    ItemDef {
        name: "skeleton",
        aliases: &["bones", "remains"],
        desc: "The remains of a previous adventurer. Best not to linger.",
        kind: Kind::Fixed,
        start: DUNGEON,
    },
    ItemDef {
        name: "crystal orb",
        aliases: &["sphere", "ball"],
        desc: "A perfectly clear crystal sphere. Images swirl within.",
        kind: Kind::Treasure,
        start: TOWER,
    },
];

pub const TAKE_POINTS: u32 = 5;
pub const CASE_POINTS: u32 = 10;
pub const TRAPDOOR_POINTS: u32 = 10;
pub const COBWEB_POINTS: u32 = 5;

pub fn treasure_count() -> u32 { ITEMS.iter().filter(|i| i.kind == Kind::Treasure).count() as u32 }

/// Score for a finished game.
pub fn max_score() -> u32 { treasure_count() * (TAKE_POINTS + CASE_POINTS) + TRAPDOOR_POINTS + COBWEB_POINTS }
