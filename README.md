# cli-comment-remover

A lexer-based source code comment stripper in Rust that removes `//`, `/* ... */`, and `#` comments without corrupting string literals (such as `"https://..."` or `'#fff'`), escaped quotes, or line-number alignment.

---

## Architecture

```text
  source text --> [ Finite-State Lexer (src/lib.rs) ]
                        |
        +---------------+---------------+---------------+
        | Normal Code   | Double Quote  | Single Quote  |
        | Checks //, /* | Handles \"    | Handles \'    |
        | or # comments | emits verbatim| emits verbatim|
        +---------------+---------------+---------------+
                        |
                        v
            Cleaned source (newlines preserved) -> stdout
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Quote-aware finite-state lexer (`strip_comments`), `CommentStyle`, and extension inference. |
| `src/main.rs` | `clap` CLI (`-s c \| hash`, optional file or stdin). |
| `tests/cli.rs` | Integration test verifying stdin comment stripping. |

---

## Design Decisions & Trade-Offs

- **Finite-State Lexer Over Regex:** Regular expressions routinely break on `//` inside URLs or escaped quotes (`"\""`) inside strings. A single-pass state machine handles quotes, escapes, and block comments accurately in `O(N)`.
- **Line Number Preservation:** Multi-line `/* ... */` blocks emit their internal `\n` characters so compiler diagnostics and line numbers remain aligned with the original source.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(N)` | Single linear scan over `N` source bytes. |
| Space Complexity | `O(N)` | Pre-allocated output `String::with_capacity(len)`. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-comment-remover src/main.rs
cat script.py | ./target/release/cli-comment-remover -s hash

make test && make lint
```

---

## Key Engineering Learnings

- **Strings Must Take Priority Over Comments:** Tracking `in_double_quote` and `in_single_quote` before checking `//` or `#` is the core invariant that prevents corrupting URLs and hex color codes.
- **UTF-8 Preservation:** Advancing by `ch.len_utf8()` on non-ASCII source bytes keeps Unicode identifiers and comments intact.
