//! UI rendering for Text Adventure Engine.

extern crate alloc;
use alloc::format;
use alloc::string::String;

use gam::{Gam, Point, Line, TextView, TextBounds, GlyphStyle};
use crate::app::{ZorkApp, AppState};

const SCREEN_W: i16 = 336;
const HEADER_H: i16 = 30;
const FOOTER_Y: i16 = 490;
const LINE_H: i16 = 17;

fn draw_header(gam: &Gam, title: &str) {
    gam.draw_rectangle(Point::new(0, 0), Point::new(SCREEN_W, HEADER_H)).ok();
    let mut tv = TextView::new(TextBounds::BoundingBox(Point::new(8, 2), Point::new(SCREEN_W - 8, HEADER_H)));
    tv.style = GlyphStyle::Bold; tv.invert = true;
    tv.text = String::from(title);
    gam.post_textview(&mut tv).ok();
}

fn draw_footer(gam: &Gam, text: &str) {
    gam.draw_line(Line::new(Point::new(0, FOOTER_Y), Point::new(SCREEN_W, FOOTER_Y))).ok();
    let mut tv = TextView::new(TextBounds::BoundingBox(Point::new(8, FOOTER_Y + 4), Point::new(SCREEN_W - 8, FOOTER_Y + 40)));
    tv.style = GlyphStyle::Small;
    tv.text = String::from(text);
    gam.post_textview(&mut tv).ok();
}

pub fn draw(gam: &Gam, app: &ZorkApp) {
    gam.clear().ok();
    match app.state {
        AppState::Playing => draw_playing(gam, app),
        AppState::Help => draw_playing(gam, app), // Same view, just show help in output
    }
    gam.redraw().ok();
}

fn draw_playing(gam: &Gam, app: &ZorkApp) {
    let room_name = &app.world.rooms[app.world.current_room].name;
    let header = format!("{} | Score:{} Moves:{}", room_name, app.world.score, app.world.moves);
    draw_header(gam, &header);

    // Output area: from HEADER_H to input area
    let input_y: i16 = FOOTER_Y - 30;
    let output_top: i16 = HEADER_H + 4;
    let max_lines = ((input_y - output_top) / LINE_H) as usize;

    let lines = app.visible_output(max_lines);
    for (i, line) in lines.iter().enumerate() {
        let y = output_top + (i as i16) * LINE_H;
        let mut tv = TextView::new(TextBounds::BoundingBox(Point::new(8, y), Point::new(SCREEN_W - 8, y + LINE_H)));
        tv.style = GlyphStyle::Small;
        tv.text = line.clone();
        gam.post_textview(&mut tv).ok();
    }

    // Input separator
    gam.draw_line(Line::new(Point::new(4, input_y), Point::new(SCREEN_W - 4, input_y))).ok();

    // Input field
    let prompt = if app.input.is_empty() {
        String::from("> _")
    } else {
        format!("> {}|", app.input)
    };
    let mut tv = TextView::new(TextBounds::BoundingBox(Point::new(8, input_y + 4), Point::new(SCREEN_W - 8, input_y + 26)));
    tv.style = GlyphStyle::Regular;
    tv.text = prompt;
    gam.post_textview(&mut tv).ok();

    draw_footer(gam, "Type command + Enter  Up/Down: scroll  Menu: quit");
}
