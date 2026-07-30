//! C-ABI wrappers exposing the augment queries to wasm callers.
//!
//! Each function takes a UTF-8 text buffer (pointer + length) plus method
//! parameters and returns a single primitive result. The augment's internal
//! rules are opaque to the caller — probe with test inputs to characterize
//! behavior.
//!
//! These wrappers exist solely to make the augment's semantic contract
//! probeable from a wasm host at RE time.

use crate::Rope;

fn rope_from_ptr(text_ptr: *const u8, text_len: u32) -> Rope {
    let bytes = unsafe { std::slice::from_raw_parts(text_ptr, text_len as usize) };
    let s = std::str::from_utf8(bytes).unwrap_or("");
    Rope::from_str(s)
}

/// Visual width of line `line_idx` in the given UTF-8 text.
/// Returns `u32::MAX` if `line_idx` is out of bounds.
#[no_mangle]
pub extern "C" fn ropey_line_visual_width(
    text_ptr: *const u8,
    text_len: u32,
    line_idx: u32,
) -> u32 {
    let rope = rope_from_ptr(text_ptr, text_len);
    if (line_idx as usize) >= rope.len_lines() {
        return u32::MAX;
    }
    rope.line_visual_width(line_idx as usize) as u32
}

/// Char index for `(line_idx, col)` in the given UTF-8 text.
/// Returns `u32::MAX` if `line_idx` is out of bounds.
#[no_mangle]
pub extern "C" fn ropey_line_col_to_char(
    text_ptr: *const u8,
    text_len: u32,
    line_idx: u32,
    col: u32,
) -> u32 {
    let rope = rope_from_ptr(text_ptr, text_len);
    if (line_idx as usize) >= rope.len_lines() {
        return u32::MAX;
    }
    rope.line_col_to_char(line_idx as usize, col as usize) as u32
}

/// Global bracket depth at `char_pos` in the given UTF-8 text.
/// Returns `i64::MAX` sentinel if `char_pos > len_chars`.
#[no_mangle]
pub extern "C" fn ropey_bracket_depth_at(
    text_ptr: *const u8,
    text_len: u32,
    char_pos: u32,
) -> i64 {
    let rope = rope_from_ptr(text_ptr, text_len);
    if (char_pos as usize) > rope.len_chars() {
        return i64::MAX;
    }
    rope.bracket_depth_at(char_pos as usize)
}

/// Char index of the innermost enclosing unclosed `{` at `char_pos`,
/// or `-1` if none, or `-2` if `char_pos > len_chars`.
#[no_mangle]
pub extern "C" fn ropey_enclosing_open_brace(
    text_ptr: *const u8,
    text_len: u32,
    char_pos: u32,
) -> i64 {
    let rope = rope_from_ptr(text_ptr, text_len);
    if (char_pos as usize) > rope.len_chars() {
        return -2;
    }
    match rope.enclosing_open_brace(char_pos as usize) {
        Some(idx) => idx as i64,
        None => -1,
    }
}

/// Allocate `len` bytes in the wasm linear memory and return a pointer.
/// Used by the host to write a UTF-8 buffer that the query functions can
/// then read via their `text_ptr`/`text_len` arguments.
#[no_mangle]
pub extern "C" fn ropey_alloc(len: u32) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len as usize);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Free a buffer previously returned by `ropey_alloc`.
#[no_mangle]
pub extern "C" fn ropey_free(ptr: *mut u8, len: u32) {
    unsafe {
        let _ = Vec::from_raw_parts(ptr, 0, len as usize);
    }
}
