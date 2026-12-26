#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentStyle {
    /// C, C++, Rust, Java, Go, JavaScript, TypeScript (`//` and `/* ... */`)
    CStyle,
    /// Python, Shell, Ruby, YAML, TOML (`#`)
    Hash,
}

/// Strips comments while preserving string literals, character literals, and escape sequences.
pub fn strip_comments(source: &str, style: CommentStyle) -> String {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;

    let mut in_double_quote = false;
    let mut in_single_quote = false;

    while i < len {
        let b = bytes[i];

        if in_double_quote {
            out.push(b as char);
            if b == b'\\' && i + 1 < len {
                out.push(bytes[i + 1] as char);
                i += 2;
                continue;
            }
            if b == b'"' {
                in_double_quote = false;
            }
            i += 1;
            continue;
        }

        if in_single_quote {
            out.push(b as char);
            if b == b'\\' && i + 1 < len {
                out.push(bytes[i + 1] as char);
                i += 2;
                continue;
            }
            if b == b'\'' {
                in_single_quote = false;
            }
            i += 1;
            continue;
        }

        // Entering string or char literals
        if b == b'"' {
            in_double_quote = true;
            out.push('"');
            i += 1;
            continue;
        }
        if b == b'\'' {
            in_single_quote = true;
            out.push('\'');
            i += 1;
            continue;
        }

        match style {
            CommentStyle::CStyle => {
                // Single-line comment //
                if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
                    i += 2;
                    while i < len && bytes[i] != b'\n' {
                        i += 1;
                    }
                    continue;
                }
                // Block comment /* ... */
                if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
                    i += 2;
                    while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                        if bytes[i] == b'\n' {
                            out.push('\n'); // Preserve line numbers
                        }
                        i += 1;
                    }
                    i = (i + 2).min(len);
                    continue;
                }
            }
            CommentStyle::Hash => {
                if b == b'#' {
                    i += 1;
                    while i < len && bytes[i] != b'\n' {
                        i += 1;
                    }
                    continue;
                }
            }
        }

        // Copy UTF-8 character safely
        let ch = source[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

pub fn infer_style(path: &str) -> CommentStyle {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".py")
        || lower.ends_with(".sh")
        || lower.ends_with(".rb")
        || lower.ends_with(".yml")
        || lower.ends_with(".yaml")
        || lower.ends_with(".toml")
    {
        CommentStyle::Hash
    } else {
        CommentStyle::CStyle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_urls_inside_strings_while_stripping_c_comments() {
        let code = r#"let url = "https://example.com // not a comment"; // strip me
/* block
   comment */
let x = 42;
"#;
        let cleaned = strip_comments(code, CommentStyle::CStyle);
        assert!(cleaned.contains("https://example.com // not a comment"));
        assert!(!cleaned.contains("strip me"));
        assert!(!cleaned.contains("block"));
        assert!(cleaned.contains("let x = 42;"));
    }

    #[test]
    fn strips_hash_comments_without_touching_strings() {
        let code = "msg = 'color #fff' # trailing comment\n# full line\nx = 1\n";
        let cleaned = strip_comments(code, CommentStyle::Hash);
        assert!(cleaned.contains("'color #fff'"));
        assert!(!cleaned.contains("trailing comment"));
        assert!(!cleaned.contains("full line"));
    }
}
