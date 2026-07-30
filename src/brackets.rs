//! Bracket-depth metric augmentation for `Rope`.
//!
//! Extends `Rope` with two curly-brace analysis methods:
//!
//! - `bracket_depth_at` — global unbalanced `{`-vs-`}` depth at a char index.
//! - `enclosing_open_brace` — char index of the innermost unclosed `{` that
//!   encloses the given position, or `None` if that position is at global
//!   depth 0.
//!
//! Only `{` and `}` are counted; `[]`/`()` and other bracket kinds are
//! ignored. Brackets inside strings, comments, and escape sequences ARE
//! counted — the metric is deliberately lexer-unaware, which trades editor
//! fidelity for a single-scan, cache-friendly implementation.

use crate::Rope;

/// Signed net bracket depth. `+1` per `{`, `-1` per `}`.
pub type Depth = i64;

/// Signed delta contributed by a single character.
#[inline]
pub fn bracket_delta(ch: char) -> Depth {
    match ch {
        '{' => 1,
        '}' => -1,
        _ => 0,
    }
}

impl Rope {
    /// Global unbalanced brace depth at `char_pos`.
    ///
    /// Depth 0 means every `{` before `char_pos` has a matching `}`. Positive
    /// means unclosed `{`s exist. Negative means excess `}`s.
    ///
    /// The character at `char_pos` itself is NOT counted.
    ///
    /// Runs in O(N).
    ///
    /// # Panics
    ///
    /// Panics if `char_pos > self.len_chars()`.
    pub fn bracket_depth_at(&self, char_pos: usize) -> Depth {
        assert!(
            char_pos <= self.len_chars(),
            "bracket_depth_at: char_pos {} > len_chars {}",
            char_pos,
            self.len_chars(),
        );
        let mut depth: Depth = 0;
        let mut seen = 0usize;
        for chunk in self.chunks() {
            for ch in chunk.chars() {
                if seen == char_pos {
                    return depth;
                }
                depth += bracket_delta(ch);
                seen += 1;
            }
        }
        depth
    }

    /// Char index of the innermost unclosed `{` that encloses `char_pos`.
    ///
    /// Returns `None` if no unclosed `{` precedes `char_pos`. The character
    /// at `char_pos` itself is NOT considered as an enclosing brace even if
    /// it is `{`.
    ///
    /// Ties (multiple candidates at the same running depth) return the
    /// most-recent (rightmost) `{`.
    ///
    /// Runs in O(N).
    ///
    /// # Panics
    ///
    /// Panics if `char_pos > self.len_chars()`.
    pub fn enclosing_open_brace(&self, char_pos: usize) -> Option<usize> {
        assert!(
            char_pos <= self.len_chars(),
            "enclosing_open_brace: char_pos {} > len_chars {}",
            char_pos,
            self.len_chars(),
        );
        let mut stack: Vec<usize> = Vec::new();
        let mut seen = 0usize;
        for chunk in self.chunks() {
            for ch in chunk.chars() {
                if seen == char_pos {
                    return stack.last().copied();
                }
                match ch {
                    '{' => stack.push(seen),
                    '}' => {
                        stack.pop();
                    }
                    _ => {}
                }
                seen += 1;
            }
        }
        stack.last().copied()
    }
}
