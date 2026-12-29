//! Small lexical highlighter. The language services handle semantics.
//! Every token is a slice of the original UTF-8 source, including whitespace.
use crate::editor::theme::{BLUE, GREEN, TEXT, WARM};
use egui::{Color32 as Color, FontId, TextFormat, text::LayoutJob};

const KEY: Color = Color::from_rgb(200, 161, 255);
const COMMENT: Color = Color::from_rgb(132, 155, 149);
const NUMBER: Color = Color::from_rgb(248, 158, 132);
const PUNCT: Color = Color::from_rgb(156, 175, 195);
const TYPE: Color = Color::from_rgb(107, 212, 210);

fn length(s: &str, cond: impl Fn(char) -> bool) -> usize {
    s.find(|c| !cond(c)).unwrap_or(s.len())
}
fn token(s: &str, rust: bool) -> (usize, Color) {
    let c = s.chars().next().unwrap();
    if s.starts_with("//") {
        return (s.find('\n').unwrap_or(s.len()), COMMENT);
    }
    if let Some(tail) = s.strip_prefix("/*") {
        return (tail.find("*/").map_or(s.len(), |i| i + 4), COMMENT);
    }
    if c == '\''
        && rust
        && s.chars()
            .nth(1)
            .is_some_and(|c| c.is_alphabetic() || c == '_')
        && s.chars().nth(2) != Some('\'')
    {
        return (
            1 + length(&s[1..], |c| c.is_alphanumeric() || c == '_'),
            WARM,
        );
    }
    if matches!(c, '"' | '\'' | '\x60') {
        let mut escape = false;
        for (i, next) in s.char_indices().skip(1) {
            if !escape && next == c {
                return (i + 1, GREEN);
            }
            if next == '\n' && c != '\x60' {
                return (i, GREEN);
            }
            escape = !escape && next == '\\';
        }
        return (s.len(), GREEN);
    }
    if c.is_ascii_digit() {
        let mut n = length(s, |c| c.is_ascii_alphanumeric() || c == '_');
        if s[n..].starts_with('.') && s[n + 1..].starts_with(|c: char| c.is_ascii_digit()) {
            n += 1 + length(&s[n + 1..], |c| c.is_ascii_digit() || c == '_');
        }
        return (n, NUMBER);
    }
    if c.is_alphabetic() || c == '_' || c == '$' {
        let n = length(s, |c| c.is_alphanumeric() || matches!(c, '_' | '$'));
        return (
            n,
            match &s[..n] {
                "fn" | "pub" | "impl" | "use" | "mod" | "struct" | "enum" | "trait" | "match"
                | "const" | "let" | "mut" | "import" | "export" | "default" | "interface"
                | "type" | "as" | "from" | "function" | "var" | "async" | "await" | "return"
                | "if" | "else" | "for" | "in" | "of" | "while" | "continue" | "break" | "loop"
                | "class" | "new" | "switch" | "case" | "throw" | "try" | "catch" | "readonly"
                | "ref" | "move" | "where" => KEY,
                "false" | "true" | "this" | "self" | "null" | "undefined" | "super" | "crate" => {
                    BLUE
                }
                "string" | "boolean" | "number" | "bool" | "u32" | "u64" | "f32" | "f64"
                | "str" | "void" | "usize" => TYPE,
                _ if c.is_uppercase() => TYPE,
                _ if s[n..].starts_with(['(', '!']) => WARM,
                _ => TEXT,
            },
        );
    }
    if c.is_whitespace() {
        return (length(s, char::is_whitespace), TEXT);
    }
    (c.len_utf8(), PUNCT)
}

pub(super) fn highlight(mut text: &str, size: f32, rust: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    while !text.is_empty() {
        let (n, color) = token(text, rust);
        job.append(
            &text[..n],
            0.,
            TextFormat::simple(FontId::monospace(size), color),
        );
        text = &text[n..];
    }
    job
}

#[test]
fn preserves_unicode_comments_and_incomplete_strings() {
    for s in [
        "fn a<'s>(ç: &'s str) { /* */ let x = '🔥';",
        "const ğ = 'd\\'ün' // 🚙\n/*",
        "5.5..2\n/*x*/\n\0",
    ] {
        assert_eq!(highlight(s, 14., true).text, s);
    }
}
