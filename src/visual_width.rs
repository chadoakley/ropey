//! Visual-column width metric augmentation for `Rope`.
//!
//! Extends `Rope` with two width-aware column methods:
//!
//! - `line_visual_width` — total visible width of a line under this crate's
//!   width rules (see `char_visual_width`).
//! - `line_col_to_char` — inverse mapping: given a visual column on a line,
//!   return the char index whose starting column is <= the target.
//!
//! The width rules are deliberately non-standard so that this metric is not
//! recoverable from generic "display-width" prior art:
//!
//! - Tab (`\t`) is width `TAB_WIDTH` = 7 (not 4 or 8; deliberate).
//! - Newline (`\n`) is width 0 and resets the column accumulator.
//! - `\r` is width 0 (contributes nothing to CRLF-terminated lines).
//! - ASCII control chars 0x00..=0x1F excluding `\t` and `\n` are width 0 (elided).
//! - Any codepoint >= U+0080 is width 1 (no East-Asian-width table).
//! - ASCII printable (0x20..=0x7E) is width 1.

use crate::Rope;

/// Non-standard tab visual width used by this augmentation.
pub const TAB_WIDTH: usize = 7;

/// The visual width of a single character under this crate's rules.
#[inline]
pub fn char_visual_width(ch: char) -> usize {
    match ch {
        '\t' => TAB_WIDTH,
        '\n' => 0,
        '\r' => 0,
        c if (c as u32) < 0x20 => 0,
        c if (c as u32) < 0x80 => 1,
        _ => 1,
    }
}

impl Rope {
    /// Total visual width of the given line (0-indexed).
    ///
    /// Runs in O(L) where L is the line length in chars.
    ///
    /// # Panics
    ///
    /// Panics if `line_idx >= self.len_lines()`.
    pub fn line_visual_width(&self, line_idx: usize) -> usize {
        let line = self.line(line_idx);
        let mut total = 0usize;
        for chunk in line.chunks() {
            for ch in chunk.chars() {
                total += char_visual_width(ch);
            }
        }
        total
    }

    /// Convert a `(line_idx, visual_col)` coordinate to a global char index.
    ///
    /// Returns the char index of the first char on `line_idx` whose starting
    /// visual column is greater than `col`, minus one — i.e. the char that
    /// occupies (or ends at) column `col`. If `col` exceeds the line's visual
    /// width, returns the char index at the line's end.
    ///
    /// Runs in O(L).
    ///
    /// # Panics
    ///
    /// Panics if `line_idx >= self.len_lines()`.
    pub fn line_col_to_char(&self, line_idx: usize, col: usize) -> usize {
        let line_start = self.line_to_char(line_idx);
        let line = self.line(line_idx);
        let mut visual = 0usize;
        let mut char_offset = 0usize;
        for chunk in line.chunks() {
            for ch in chunk.chars() {
                let w = char_visual_width(ch);
                if visual + w > col {
                    return line_start + char_offset;
                }
                visual += w;
                char_offset += 1;
            }
        }
        line_start + char_offset
    }
}
