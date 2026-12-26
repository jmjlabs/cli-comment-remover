use wasm_bindgen::prelude::*;

use crate::{CommentStyle, strip_comments};

/// Strips C-style or hash-style comments while preserving string literals.
#[wasm_bindgen]
pub fn remove_comments(source: &str, style: &str) -> String {
    let comment_style = match style {
        "hash" => CommentStyle::Hash,
        _ => CommentStyle::CStyle,
    };
    strip_comments(source, comment_style)
}
