//! Input, saving and drawing for the text adventure. Rules live in `zork-core`.

use gam::GlyphStyle;
use precursor_appkit::keys::Key;
use precursor_appkit::screen::{Screen, MARGIN};
use precursor_appkit::store::Store;
use zork_core::world::max_score;
use zork_core::{view, Game, Request, Saved, TextField, MAX_INPUT_CHARS, SAVE_VERSION};

/// Autosave: loaded at start, written when the app leaves or goes to the background.
const AUTO_KEY: &str = "auto";
/// Written only by the SAVE command, read only by RESTORE.
const SLOT_KEY: &str = "slot1";

#[derive(PartialEq, Eq)]
pub enum Action {
    Stay,
    Leave,
}

pub struct App {
    screen: Screen,
    store: Store,
    game: Game,
    input: TextField,
    scroll: usize,
    /// Game changed since the last autosave.
    dirty: bool,
    /// The stored autosave couldn't be used; don't overwrite it.
    auto_locked: bool,
}

fn usable(s: &Saved) -> bool { s.version <= SAVE_VERSION }

impl App {
    pub fn new(screen: Screen, store: Store) -> Self {
        let mut app = Self {
            screen,
            store,
            game: Game::new(),
            input: TextField::with_max(MAX_INPUT_CHARS),
            scroll: 0,
            dirty: false,
            auto_locked: false,
        };
        app.reload();
        app
    }

    pub fn screen(&self) -> &Screen { &self.screen }

    /// Load the autosave at start-up. On a basis change, a game with unsaved
    /// progress is kept; only an untouched game is replaced.
    pub fn reload(&mut self) {
        if self.dirty {
            return;
        }
        self.auto_locked = false;
        match self.store.load::<Saved>(AUTO_KEY) {
            Ok(Some(s)) => match self.game.restore(&s) {
                Ok(()) => self.scroll = 0,
                Err(e) => {
                    log::warn!("zork: autosave unusable: {:?}", e);
                    self.auto_locked = true;
                    self.game.say("Your autosave can't be read; it will not be overwritten.");
                }
            },
            Ok(None) => {}
            Err(e) => {
                log::error!("zork: couldn't load autosave: {:?}", e.kind());
                self.auto_locked = true;
                self.game.say("Your autosave can't be read; it will not be overwritten.");
            }
        }
        self.draw();
    }

    fn autosave(&mut self) {
        if !self.dirty || self.auto_locked {
            return;
        }
        match self.store.save(AUTO_KEY, &self.game.to_saved()) {
            Ok(()) => self.dirty = false,
            Err(e) => log::error!("zork: autosave failed: {:?}", e.kind()),
        }
    }

    fn manual_save(&mut self) {
        // Never replace a save we can't read (corrupt, or from a newer version).
        match self.store.load::<Saved>(SLOT_KEY) {
            Err(_) => return self.game.say("The existing save can't be read; not overwriting it."),
            Ok(Some(s)) if !usable(&s) => return self.game.say("The existing save is from a newer version; not overwriting it."),
            _ => {}
        }
        match self.store.save(SLOT_KEY, &self.game.to_saved()) {
            Ok(()) => self.game.say("Game saved."),
            Err(e) => {
                log::error!("zork: save failed: {:?}", e.kind());
                self.game.say("Save failed.");
            }
        }
    }

    fn manual_restore(&mut self) {
        match self.store.load::<Saved>(SLOT_KEY) {
            Ok(Some(s)) => match self.game.restore(&s) {
                Ok(()) => self.dirty = true,
                Err(_) => self.game.say("That save can't be used."),
            },
            Ok(None) => self.game.say("No saved game."),
            Err(e) => {
                log::error!("zork: restore failed: {:?}", e.kind());
                self.game.say("That save can't be read.");
            }
        }
    }

    fn run(&mut self, cmd: &str) {
        let before = self.game.to_saved();
        match self.game.step(cmd) {
            Request::None => {}
            Request::Save => self.manual_save(),
            Request::Restore => self.manual_restore(),
        }
        if self.game.to_saved() != before {
            self.dirty = true;
        }
        self.scroll = 0;
        if self.game.end() == zork_core::End::Won {
            self.autosave();
        }
    }

    pub fn on_key(&mut self, key: Key) -> Action {
        match key {
            Key::F(4) => {
                self.autosave();
                return Action::Leave;
            }
            Key::F(1) => self.run("help"),
            Key::F(2) => self.run("save"),
            Key::F(3) => self.run("restore"),
            Key::Enter => {
                let cmd = self.input.take();
                self.run(&cmd);
            }
            Key::Backspace => {
                self.input.backspace();
            }
            Key::Left => self.input.left(),
            Key::Right => self.input.right(),
            Key::Up => self.scroll = self.scroll.saturating_add(1),
            Key::Down => self.scroll = self.scroll.saturating_sub(1),
            Key::Char(c) => {
                self.input.insert(c);
            }
            Key::F(_) => {}
        }
        Action::Stay
    }

    pub fn on_foreground(&mut self) {
        self.screen.refresh_size();
        self.draw();
    }

    pub fn on_background(&mut self) { self.autosave(); }

    pub fn draw(&mut self) {
        let s = &self.screen;
        s.clear();
        let title = format!("{}  {}/{}", self.game.room_name(), self.game.score(), max_score());
        let top = s.header(&title);
        let bottom = s.footer("⏎ do  ↑↓ scroll  F1 help  F2 save  F3 load  F4 leave");
        let lh = s.line_height(GlyphStyle::Small);
        let input_y = bottom - lh;
        let rows = ((input_y - top) / lh).max(1) as usize;
        // Conservative width in characters for the Small font so GAM never re-wraps a line.
        let cols = (((s.size().x - 2 * MARGIN) / 8).max(10)) as usize;
        let (lines, applied) = view(self.game.transcript(), cols, rows, self.scroll);
        self.scroll = applied;
        let mut y = top;
        for l in &lines {
            s.text(y, GlyphStyle::Small, l);
            y += lh;
        }
        let prompt = format!("> {}", self.input.display_with_cursor('_'));
        s.text(input_y, GlyphStyle::Small, &prompt);
        s.flush();
    }
}
