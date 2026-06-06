//! Unicode-escape post-processor — port of upstream's `EscapeSequenceTransformer`.
//!
//! Upstream source: `node-transformers/finalizing-transformers/EscapeSequenceTransformer.ts`
//!
//! oxc's code generator picks its own string-literal escape policy at emit time and the
//! choice isn't configurable for "escape every code point". Rather than forking codegen,
//! we run a small post-process over the generated source: locate every single-quoted /
//! double-quoted / non-interpolating backtick string and rewrite each character as
//! `\xNN` (for code points < 256) or `\uNNNN` (otherwise). Interpolating template
//! literals (`...${expr}...`) are skipped — their `${}` segments aren't string content.
//!
//! Options consumed: `unicodeEscapeSequence`.

use std::fmt::Write as _;

/// Apply `\xNN` / `\uNNNN` escapes to every character inside every string literal in
/// `source`. Cheap, allocation-light, and parser-free — relies on the fact that codegen
/// output is already a well-formed minified JS program with no embedded comments and
/// well-formed string literals.
pub fn escape_strings(source: &str) -> String {
    let mut out = String::with_capacity(source.len() * 2);
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' | '"' => {
                out.push(c);
                rewrite_string_body(c, &mut chars, &mut out);
            }
            '`' => {
                // Template literal. Buffer until matching backtick; if we see `${` we
                // bail out and emit the original contents verbatim (transforming the
                // interpolations correctly would require AST-level work).
                let raw = buffer_template(&mut chars);
                if has_interpolation(&raw) {
                    out.push('`');
                    out.push_str(&raw);
                    out.push('`');
                } else {
                    // Re-emit as a single-quoted string with the chars escaped.
                    out.push('\'');
                    rewrite_string_body_owned(&raw, &mut out);
                    out.push('\'');
                }
            }
            _ => out.push(c),
        }
    }
    out
}

fn rewrite_string_body(
    quote: char,
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    out: &mut String,
) {
    while let Some(c) = chars.next() {
        if c == quote {
            out.push(c);
            return;
        }
        if c == '\\' {
            // Preserve existing escape sequence verbatim.
            out.push(c);
            if let Some(esc) = chars.next() {
                out.push(esc);
            }
            continue;
        }
        write_escaped_char(c, out);
    }
}

fn buffer_template(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut buf = String::new();
    while let Some(c) = chars.next() {
        if c == '`' {
            return buf;
        }
        if c == '\\' {
            buf.push(c);
            if let Some(esc) = chars.next() {
                buf.push(esc);
            }
            continue;
        }
        buf.push(c);
    }
    buf
}

fn has_interpolation(raw: &str) -> bool {
    let mut prev = '\0';
    for c in raw.chars() {
        if prev != '\\' && c == '$' {
            // peek next — but we have raw, not chars. Search for "${" raw substring instead.
            return raw.contains("${");
        }
        prev = c;
    }
    false
}

fn rewrite_string_body_owned(raw: &str, out: &mut String) {
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            out.push(c);
            if let Some(esc) = chars.next() {
                out.push(esc);
            }
            continue;
        }
        // Escape single quote since we're emitting in single-quote form.
        if c == '\'' {
            out.push('\\');
            out.push('\'');
            continue;
        }
        write_escaped_char(c, out);
    }
}

fn write_escaped_char(c: char, out: &mut String) {
    let cp = c as u32;
    if cp < 0x100 {
        let _ = write!(out, "\\x{cp:02x}");
    } else if cp < 0x10000 {
        let _ = write!(out, "\\u{cp:04x}");
    } else {
        let mut buf = [0u16; 2];
        for u in c.encode_utf16(&mut buf) {
            let _ = write!(out, "\\u{u:04x}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_double_quoted_escaped() {
        assert_eq!(escape_strings("\"hi\""), "\"\\x68\\x69\"");
    }

    #[test]
    fn ascii_single_quoted_escaped() {
        assert_eq!(escape_strings("'a'"), "'\\x61'");
    }

    #[test]
    fn backtick_non_interpolating_converted_to_single_quote() {
        assert_eq!(escape_strings("`ab`"), "'\\x61\\x62'");
    }

    #[test]
    fn backtick_interpolating_left_alone() {
        let src = "`hello ${name}`";
        // Should NOT be transformed (would need AST-level care for ${expr}).
        assert_eq!(escape_strings(src), src);
    }

    #[test]
    fn unicode_higher_code_points() {
        assert_eq!(escape_strings("'你'"), "'\\u4f60'");
    }

    #[test]
    fn surrounding_code_untouched() {
        assert_eq!(escape_strings("const x='a'+1;"), "const x='\\x61'+1;");
    }
}
