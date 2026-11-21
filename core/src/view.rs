//! Turning the transcript into display lines.

use precursor_appkit_core::text::wrap;
use std::collections::VecDeque;

/// The last `rows` display lines of `lines` wrapped at `cols`, shifted up by
/// `scroll` display lines. Returns the lines and the scroll actually applied
/// (clamped so the view never runs past the oldest line).
pub fn view(lines: &VecDeque<String>, cols: usize, rows: usize, scroll: usize) -> (Vec<String>, usize) {
    let mut all: Vec<String> = Vec::new();
    for l in lines {
        all.extend(wrap(l, cols));
    }
    let rows = rows.max(1);
    let max_scroll = all.len().saturating_sub(rows);
    let scroll = scroll.min(max_scroll);
    let end = all.len() - scroll;
    let start = end.saturating_sub(rows);
    (all[start..end].to_vec(), scroll)
}
