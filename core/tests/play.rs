use zork_core::world::*;
use zork_core::*;

fn run(g: &mut Game, cmds: &[&str]) {
    for c in cmds {
        g.step(c);
    }
}

fn last(g: &Game, n: usize) -> Vec<String> {
    let t = g.transcript();
    t.iter().skip(t.len().saturating_sub(n)).cloned().collect()
}

fn said(g: &Game, needle: &str) -> bool { g.transcript().iter().any(|l| l.contains(needle)) }

const WALKTHROUGH: &[&str] = &[
    "take key",
    "e",
    "take sword",
    "n",
    "cut cobwebs with sword",
    "take crown",
    "u",
    "take orb",
    "d",
    "w",
    "take book",
    "s",
    "put crown in case",
    "put orb in trophy case",
    "put the spellbook into the case",
    "unlock trapdoor with key",
    "d",
    "take coins",
    "u",
    "put coins in case",
];

#[test]
fn walkthrough_wins_with_full_score() {
    let mut g = Game::new();
    run(&mut g, WALKTHROUGH);
    assert_eq!(g.end(), End::Won);
    assert_eq!(g.score(), max_score());
    assert!(said(&g, "You have won"));
    assert_eq!(g.moves(), WALKTHROUGH.len() as u32);
}

#[test]
fn not_won_until_all_four_are_in_the_case() {
    let mut g = Game::new();
    run(&mut g, &WALKTHROUGH[..WALKTHROUGH.len() - 1]);
    assert_eq!(g.end(), End::Playing);
}

#[test]
fn item_names_parse_regression() {
    // Audit: "take key", "take sword", "take coins", "take orb", "take the crown", "x coins"
    // all answered "I don't see that here" because only the first noun word was prefix-matched.
    let mut g = Game::new();
    run(&mut g, &["take key", "i"]);
    assert_eq!(g.loc(KEY), Loc::Inventory);
    run(&mut g, &["e", "get the sword", "n", "take the crown"]);
    assert_eq!(g.loc(SWORD), Loc::Inventory);
    assert_eq!(g.loc(CROWN), Loc::Inventory);
    run(&mut g, &["w", "x book"]);
    assert!(said(&g, "leather-bound"));
    run(&mut g, &["take tome"]);
    assert_eq!(g.loc(SPELLBOOK), Loc::Inventory);
    run(&mut g, &["TAKE   BRASS   KEY"]);
    assert!(said(&g, "You already have that."));
}

#[test]
fn full_and_partial_names_match() {
    let mut g = Game::new();
    run(&mut g, &["take brass key", "drop key", "take br ke"]);
    assert_eq!(g.loc(KEY), Loc::Inventory);
    run(&mut g, &["examine silver"]);
    assert!(said(&g, "I don't see that."));
}

#[test]
fn score_cannot_be_farmed() {
    let mut g = Game::new();
    run(&mut g, &["n", "take book"]);
    let once = g.score();
    assert_eq!(once, TAKE_POINTS);
    for _ in 0..5 {
        run(&mut g, &["drop book", "take book"]);
    }
    assert_eq!(g.score(), once);
    // Banking in the case twice doesn't pay twice either.
    run(&mut g, &["s", "put book in case", "take book", "put book in case"]);
    assert_eq!(g.score(), TAKE_POINTS + CASE_POINTS);
}

#[test]
fn moves_count_only_actions() {
    let mut g = Game::new();
    run(&mut g, &["look", "help", "score", "i", "xyzzy", "take nothing", "x key", "u"]);
    assert_eq!(g.moves(), 0);
    run(&mut g, &["n", "s"]);
    assert_eq!(g.moves(), 2);
}

#[test]
fn locked_things_stay_locked() {
    let mut g = Game::new();
    run(&mut g, &["d"]);
    assert_eq!(g.room(), HALL);
    assert!(said(&g, "trapdoor is locked"));
    run(&mut g, &["unlock trapdoor"]);
    assert!(said(&g, "need a key"));
    run(&mut g, &["take key", "unlock trapdoor", "d"]);
    assert_eq!(g.room(), DUNGEON);
    assert_eq!(g.score(), TRAPDOOR_POINTS);
    run(&mut g, &["u", "unlock door"]);
    assert!(said(&g, "already unlocked"));

    let mut g = Game::new();
    run(&mut g, &["e", "n", "u"]);
    assert_eq!(g.room(), THRONE);
    assert!(said(&g, "cobwebs block"));
    run(&mut g, &["cut webs"]);
    assert!(said(&g, "nothing to cut"));
    assert_eq!(g.loc(COBWEBS), Loc::Room(THRONE));
}

#[test]
fn fixed_items_cannot_be_taken_and_take_all_skips_them() {
    let mut g = Game::new();
    run(&mut g, &["take case", "take trapdoor"]);
    assert!(said(&g, "You can't take the trophy case."));
    assert_eq!(g.loc(CASE), Loc::Room(HALL));
    run(&mut g, &["take all"]);
    assert_eq!(g.loc(KEY), Loc::Inventory);
    assert_eq!(g.loc(TRAPDOOR), Loc::Room(HALL));
}

#[test]
fn put_rules() {
    let mut g = Game::new();
    run(&mut g, &["take key", "put key in case"]);
    assert!(said(&g, "doesn't belong"));
    run(&mut g, &["put key", "put sword in case", "put in case"]);
    assert!(said(&g, "Put it where?"));
    assert!(said(&g, "You don't have that."));
    assert!(said(&g, "Put what?"));
    // can't bank away from the hall
    run(&mut g, &["n", "take book", "put book in case"]);
    assert!(said(&g, "can't put that there"));
    assert_eq!(g.loc(SPELLBOOK), Loc::Inventory);
}

#[test]
fn quit_ends_but_does_not_kill_the_game() {
    let mut g = Game::new();
    run(&mut g, &["n", "quit"]);
    assert_eq!(g.end(), End::Quit);
    assert!(said(&g, "Thanks for playing"));
    run(&mut g, &["take book"]);
    assert!(said(&g, "game is over"));
    assert_eq!(g.loc(SPELLBOOK), Loc::Room(LIBRARY));
    run(&mut g, &["score"]);
    run(&mut g, &["restart"]);
    assert_eq!(g.end(), End::Playing);
    assert_eq!(g.room(), HALL);
    assert_eq!(g.moves(), 0);
    run(&mut g, &["n"]);
    assert_eq!(g.room(), LIBRARY);
}

#[test]
fn save_and_restore_round_trip() {
    let mut g = Game::new();
    run(&mut g, &WALKTHROUGH[..12]);
    let saved = g.to_saved();
    let saved_score = g.score();
    let json = serde_json::to_string(&saved).unwrap();
    run(&mut g, &["drop book", "n", "n"]);
    let mut h = Game::new();
    let loaded: Saved = serde_json::from_str(&json).unwrap();
    h.restore(&loaded).unwrap();
    assert_eq!(h.to_saved(), saved);
    assert_eq!(h.score(), saved_score);
    assert_eq!(h.room(), HALL);
    assert_eq!(h.loc(SPELLBOOK), Loc::Inventory);
    // continue the walkthrough on the restored game
    run(&mut h, &WALKTHROUGH[12..]);
    assert_eq!(h.end(), End::Won);
    assert_eq!(h.score(), max_score());
}

#[test]
fn save_and_restore_requests() {
    let mut g = Game::new();
    assert_eq!(g.step("save"), Request::Save);
    assert_eq!(g.step("restore"), Request::Restore);
    assert_eq!(g.step("look"), Request::None);
    assert_eq!(g.step(""), Request::None);
}

#[test]
fn restore_rejects_bad_data_and_leaves_game_alone() {
    let base = Game::new().to_saved();
    let mut g = Game::new();
    run(&mut g, &["take key"]);
    let before = g.to_saved();

    let mut bad = base.clone();
    bad.version = 99;
    assert_eq!(g.restore(&bad), Err(LoadError::NewerVersion(99)));
    let mut bad = base.clone();
    bad.room = 77;
    assert_eq!(g.restore(&bad), Err(LoadError::Corrupt));
    let mut bad = base.clone();
    bad.locs.pop();
    assert_eq!(g.restore(&bad), Err(LoadError::Corrupt));
    let mut bad = base.clone();
    bad.locs[KEY] = Loc::Room(40);
    assert_eq!(g.restore(&bad), Err(LoadError::Corrupt));
    let mut bad = base.clone();
    bad.locs[KEY] = Loc::Case;
    assert_eq!(g.restore(&bad), Err(LoadError::Corrupt));
    let mut bad = base.clone();
    bad.locs[CASE] = Loc::Inventory;
    assert_eq!(g.restore(&bad), Err(LoadError::Corrupt));
    let mut bad = base.clone();
    bad.locs[KEY] = Loc::Gone;
    assert_eq!(g.restore(&bad), Err(LoadError::Corrupt));
    let mut bad = base;
    bad.took_mask = u32::MAX;
    assert_eq!(g.restore(&bad), Err(LoadError::Corrupt));
    assert_eq!(g.to_saved(), before);
}

#[test]
fn transcript_is_capped() {
    let mut g = Game::new();
    for _ in 0..(MAX_TRANSCRIPT * 2) {
        g.step("look");
    }
    assert_eq!(g.transcript().len(), MAX_TRANSCRIPT);
    assert!(last(&g, 1)[0].starts_with("Exits"));
}

#[test]
fn long_and_odd_input_is_safe() {
    let mut g = Game::new();
    let long = "take ".to_string() + &"é".repeat(500);
    g.step(&long);
    g.step("   ");
    g.step("the");
    g.step("go");
    g.step("take");
    g.step("😊 😊");
    assert_eq!(g.moves(), 0);
    assert!(g.transcript().iter().all(|l| l.chars().count() < MAX_INPUT_CHARS + 10 || !l.starts_with('>')));
}

#[test]
fn directions_and_go() {
    let mut g = Game::new();
    run(&mut g, &["walk east", "west", "n", "south"]);
    assert_eq!(g.room(), HALL);
    let mut g = Game::new();
    run(&mut g, &["go north"]);
    assert_eq!(g.room(), LIBRARY);
    run(&mut g, &["east"]);
    assert_eq!(g.room(), THRONE);
    run(&mut g, &["go"]);
    assert!(said(&g, "Go where?"));
    run(&mut g, &["go sideways"]);
    assert!(said(&g, "Go where?"));
    run(&mut g, &["up"]);
    assert!(said(&g, "cobwebs block"));
}

#[test]
fn max_score_matches_the_world() {
    assert_eq!(treasure_count(), 4);
    assert_eq!(max_score(), 4 * 15 + 10 + 5);
}

#[test]
fn every_exit_has_a_matching_way_back() {
    for e in EXITS.iter() {
        assert!(EXITS.iter().any(|b| b.from == e.to && b.to == e.from), "{} -> {}", e.from, e.to);
    }
}

#[test]
fn view_wraps_and_scrolls() {
    let mut g = Game::new();
    run(&mut g, &["look", "look"]);
    let (lines, s) = view(g.transcript(), 20, 5, 0);
    assert_eq!(lines.len(), 5);
    assert_eq!(s, 0);
    assert!(lines.iter().all(|l| l.chars().count() <= 20));
    // Long descriptions are not clipped: every word of the hall description appears.
    let (all, _) = view(g.transcript(), 20, 10_000, 0);
    let joined = all.join(" ");
    assert!(joined.contains("trophy case stands against the far wall"));
    // scroll clamps at the top
    let (top, applied) = view(g.transcript(), 20, 5, 10_000);
    assert!(applied > 0 && applied < 10_000);
    assert_eq!(top[0], all[0]);
    let (zero, s0) = view(&std::collections::VecDeque::new(), 20, 5, 3);
    assert!(zero.is_empty() && s0 == 0);
}
