//! State machine for Text Adventure Engine.
//! States: Playing, Help

extern crate alloc;
use alloc::string::String;
use crate::world::World;

const KEY_ENTER: char = '\u{000D}';
const KEY_BACKSPACE: char = '\u{0008}';
const KEY_MENU: char = '\u{2234}';
const KEY_UP: char = '\u{F700}';
const KEY_DOWN: char = '\u{F701}';

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState { Playing, Help }

pub struct ZorkApp {
    pub state: AppState,
    pub needs_redraw: bool,
    pub world: World,
    pub input: String,
    pub output_scroll: usize,
}

impl ZorkApp {
    pub fn new() -> Self {
        Self {
            state: AppState::Playing,
            needs_redraw: true,
            world: World::new(),
            input: String::new(),
            output_scroll: 0,
        }
    }

    /// Get the last N output lines for display.
    pub fn visible_output(&self, max_lines: usize) -> &[String] {
        let total = self.world.output.len();
        if total <= max_lines {
            &self.world.output
        } else {
            let start = if self.output_scroll > 0 {
                total.saturating_sub(max_lines + self.output_scroll)
            } else {
                total - max_lines
            };
            let end = (start + max_lines).min(total);
            &self.world.output[start..end]
        }
    }

    pub fn handle_key(&mut self, key: char) -> bool {
        self.needs_redraw = true;
        match self.state {
            AppState::Playing => self.key_playing(key),
            AppState::Help => self.key_help(key),
        }
    }

    fn key_playing(&mut self, key: char) -> bool {
        match key {
            KEY_MENU => {
                if self.world.game_over { return false; }
                return false;
            }
            KEY_ENTER => {
                if !self.input.is_empty() {
                    let cmd = self.input.clone();
                    self.input = String::new();
                    self.output_scroll = 0;
                    self.world.process_command(&cmd);
                    if self.world.game_over { return false; }
                }
            }
            KEY_BACKSPACE => { self.input.pop(); }
            KEY_UP => { self.output_scroll += 1; }
            KEY_DOWN => { if self.output_scroll > 0 { self.output_scroll -= 1; } }
            c if c >= ' ' && c <= '~' => {
                if self.input.len() < 40 { self.input.push(c); }
            }
            _ => {}
        }
        true
    }

    fn key_help(&mut self, key: char) -> bool {
        match key {
            KEY_MENU | KEY_ENTER => { self.state = AppState::Playing; }
            _ => {}
        }
        true
    }
}
