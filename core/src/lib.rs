//! Pure logic for a small original text adventure: world data, parser, game
//! state and save format. No Xous dependencies.

pub mod game;
pub mod view;
pub mod world;

pub use game::{End, Game, LoadError, Loc, Request, Saved, MAX_INPUT_CHARS, MAX_TRANSCRIPT, SAVE_VERSION};
pub use view::view;
// appkit doesn't re-export `text`; the shell gets the text field through this crate.
pub use precursor_appkit_core::text::TextField;
