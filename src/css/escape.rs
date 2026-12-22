//! CSS escapes — the one place `\` is understood.
//!
//! Three faces of the same rule, so no scanner has to reinvent it:
//!
//! - [`Quoting`] tells a *scanner* whether a character sits inside a string
//!   literal or an escape, so neither a `\"` nor a `\,` is mistaken for
//!   structure. Every
//!   top-level splitter in the CSS engine ([`super::selparse::split_top`],
//!   [`super::parse`]'s name/value colon, [`super::content`]'s value
//!   tokenizer) rides it.
//!   [`uncomment`] rides it too, so a comment opens only where a scanner
//!   would see structure.
//! - [`unquote`] and [`string`] *decode* a string token into the text it
//!   stands for: hex escapes (`\e609`), simple escaped code points (`\"`,
//!   `\\`), escaped-newline continuations, and the replacement-character edges.
//! - [`ident`] decodes an identifier the same way — every selector name
//!   (`.md\:flex`, `#a\.b`, `\31 a`, a pseudo or attribute name): the inverse
//!   of `CSS.escape`.
//!
//! Decoding follows CSS Syntax Level 3 §4.3.7 (consume an escaped code point):
//! 1–6 hex digits optionally followed by one whitespace unit; a null, surrogate,
//! or out-of-range value becomes U+FFFD; a `\` before a newline is a line
//! continuation contributing nothing; a `\` at end of input contributes nothing
//! to a string and U+FFFD to an identifier ([`Quoting::close`]).

/// Whether a character is part of a string literal or an escape, and so not
/// structural.
///
/// Fed one character at a time in source order; [`Quoting::feed`] returns `true`
/// for every character of a string literal *including its delimiters*, and for
/// every character of an escape outside one — the `\`, the escaped character
/// or hex digits, and a hex escape's one terminating whitespace — so a scanner
/// can treat exactly the `false` characters as structural (`.a\,b` is one
/// selector, `.\31 a` one compound).
#[derive(Default)]
pub struct Quoting {
    quote: Option<char>,
    /// Inside an escape: how many hex digits it has had.
    escape: Option<u8>,
}

impl Quoting {
    /// Advance over `ch`, returning whether it is literal text.
    pub fn feed(&mut self, ch: char) -> bool {
        match self.escape.take() {
            Some(n) if n < 6 && ch.is_ascii_hexdigit() => {
                self.escape = Some(n + 1);
                return true;
            }
            Some(0) => return true,
            Some(_) if ws(ch) => return true,
            _ => {}
        }
        if ch == '\\' {
            self.escape = Some(0);
            return true;
        }
        match self.quote {
            // An unescaped newline ends a string (a bad string, CSS Syntax
            // §4.3.5) and is itself whitespace — measured, Firefox 153.0esr:
            // `a{font-family:Joe's`, a newline, then `}` closes the block.
            Some(_) if newline(ch) => {
                self.quote = None;
                false
            }
            Some(q) => {
                if ch == q {
                    self.quote = None;
                }
                true
            }
            None => {
                let opens = ch == '"' || ch == '\'';
                if opens {
                    self.quote = Some(ch);
                }
                opens
            }
        }
    }

    /// End of input (CSS Syntax §4.3.5): a string still open is closed. A `\`
    /// that ends the input contributes nothing to a string, and U+FFFD to an
    /// identifier (§4.3.7) — measured, Firefox 153.0esr: `.a\` is the class
    /// `a\u{fffd}`. Closes the one `s` was fed from.
    pub fn close(self, s: &mut String) {
        if self.escape == Some(0) {
            s.pop();
            if self.quote.is_none() {
                s.push('\u{fffd}');
            }
        }
        s.extend(self.quote);
    }
}

/// `s` with its comments removed (CSS Syntax §4.3.2): a `/*` starts one only
/// where [`Quoting`] calls it structural — never inside a string or after a
/// `\` — and it runs to the next `*/`, or to the end of `s`. Every stylesheet,
/// inline `style=` and `CSS.supports()` text is read through this one pass —
/// measured, Firefox 153.0esr: `content:"/*"` does not open a comment.
pub fn uncomment(s: &str) -> String {
    let mut quoting = Quoting::default();
    let mut out = String::new();
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        if !quoting.feed(c) && rest.starts_with("/*") {
            let end = rest[2..].find("*/").map_or(rest.len(), |k| k + 4);
            rest = &rest[end..];
            continue;
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// Decode a string token — `tok` starts with its `"`/`'` delimiter — into the
/// text it denotes. Reads to the matching unescaped delimiter, or to the end of
/// the token when the literal is unterminated.
pub fn unquote(tok: &str) -> String {
    let b: Vec<char> = tok.chars().collect();
    string(&b, 0).0
}

/// The string literal whose delimiter is at `start`, decoded, and the index
/// past its closing delimiter — `None` when it never closes.
pub fn string(b: &[char], start: usize) -> (String, Option<usize>) {
    let q = b[start];
    let mut out = String::new();
    let mut i = start + 1;
    while let Some(&c) = b.get(i) {
        i += 1;
        match c {
            _ if c == q => return (out, Some(i)),
            '\\' => escaped(b, &mut i, &mut out),
            _ => out.push(c),
        }
    }
    (out, None)
}

/// The identifier at `start`, escapes decoded, and the index past it (CSS
/// Syntax §4.3.11) — or nothing, at `start`, when no identifier starts there
/// (§4.3.9): `1a`, `-1` and `-` are not identifiers, `--`, `-a`, `_1` and
/// `\31 a` are. Name characters are ASCII letters, digits, `-`, `_` and every
/// non-ASCII character.
pub fn ident(b: &[char], start: usize) -> (String, usize) {
    let lead = usize::from(b.get(start) == Some(&'-'));
    let starts = match b.get(start + lead) {
        Some('-') => lead == 1,
        Some(&c) => name_start(c) || escape_at(b, start + lead),
        None => false,
    };
    let (mut out, mut i) = (String::new(), start);
    if !starts {
        return (out, i);
    }
    loop {
        match b.get(i) {
            Some(&c) if name_start(c) || c.is_ascii_digit() || c == '-' => out.push(c),
            Some('\\') if escape_at(b, i) => {
                i += 1;
                escaped(b, &mut i, &mut out);
                continue;
            }
            _ => break,
        }
        i += 1;
    }
    (out, i)
}

fn name_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || !c.is_ascii()
}

/// Whether a valid escape starts at `i`: a `\` not followed by a newline. A
/// `\` ending the input was made U+FFFD by [`Quoting::close`].
fn escape_at(b: &[char], i: usize) -> bool {
    b.get(i) == Some(&'\\') && b.get(i + 1).is_some_and(|&c| !newline(c))
}

/// Consume the escape sequence whose `\` was just passed (`*i` is the character
/// after it) and append what it denotes — nothing, for a line continuation or a
/// trailing `\`.
fn escaped(b: &[char], i: &mut usize, out: &mut String) {
    let Some(&c) = b.get(*i) else { return };
    if newline(c) {
        *i += ws_len(b, *i);
    } else if c.is_ascii_hexdigit() {
        let (mut v, start) = (0u32, *i);
        while *i - start < 6 {
            let Some(d) = b.get(*i).and_then(|c| c.to_digit(16)) else {
                break;
            };
            v = v * 16 + d;
            *i += 1;
        }
        *i += ws_len(b, *i);
        out.push(match char::from_u32(v) {
            Some(c) if v != 0 => c,
            _ => '\u{fffd}',
        });
    } else {
        out.push(c);
        *i += 1;
    }
}

/// Length of the one whitespace unit at `i` — `\r\n` counts as one, any other
/// whitespace character as one, a non-whitespace character as none.
fn ws_len(b: &[char], i: usize) -> usize {
    match b.get(i) {
        Some('\r') if b.get(i + 1) == Some(&'\n') => 2,
        Some(&c) if ws(c) => 1,
        _ => 0,
    }
}

/// A CSS newline (Syntax §4.2).
fn newline(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{c}')
}

/// CSS whitespace (Syntax §4.2): space, tab and the three newlines.
fn ws(c: char) -> bool {
    matches!(c, ' ' | '\t') || newline(c)
}

#[cfg(test)]
mod tests;
