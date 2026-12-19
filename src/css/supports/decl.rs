//! Declarations against the measured table (`firefox153.txt`; its line format
//! is documented in `measure.py`, which writes it).
//!
//! A property is supported iff the table names it. A value that is one
//! identifier is answered from the property's measured keyword set; any other
//! value — a number, a dimension, a function, several components — is only
//! checked for well-formedness (brackets balanced, no top-level `;` or `!`).
//! That is the declared residual (js.md §21): `margin: 1px 2px 3px 4px 5px`
//! or `display: 5` answers true where Firefox answers false.

use crate::css::escape::Quoting;

const TABLE: &str = include_str!("firefox153.txt");

/// `property: value`; `important` admits a trailing `!important`, as a
/// declaration inside a condition does and the two-argument form does not.
pub(super) fn check(property: &str, value: &str, important: bool) -> bool {
    let value = if important { unimportant(value) } else { value };
    if !is_ident(property) {
        return false;
    }
    if property.starts_with("--") {
        return property.len() > 2 && balanced(value, true);
    }
    let Some(words) = line(&property.to_ascii_lowercase()) else {
        return false;
    };
    let v = value.trim();
    !v.is_empty() && balanced(v, false) && (!is_ident(v) || keyword(words, &v.to_ascii_lowercase()))
}

/// The inside of a bracket, read as `property: value`.
pub(super) fn bracketed(inner: &str) -> bool {
    inner
        .split_once(':')
        .is_some_and(|(p, v)| check(p.trim(), v, true))
}

/// Whether the `@group` line of the table lists `word` (case-insensitively,
/// surrounding whitespace ignored).
pub(super) fn listed(group: &str, word: &str) -> bool {
    let word = word.trim().to_ascii_lowercase();
    line(group).is_some_and(|words| has(words, &word))
}

/// A CSS identifier, escapes aside: `--` or a name start after an optional
/// `-`, then name characters.
pub(super) fn is_ident(s: &str) -> bool {
    let body = s.strip_prefix('-').unwrap_or(s);
    let start = |c: char| c == '-' || c == '_' || c.is_alphabetic() || !c.is_ascii();
    let name = |c: char| c.is_alphanumeric() || c == '-' || c == '_' || !c.is_ascii();
    body.starts_with(start) && body.chars().all(name)
}

/// The keyword `w` (lower-cased) against one property's `words`.
fn keyword(words: &str, w: &str) -> bool {
    if listed("@wide", w) {
        return true;
    }
    if w.starts_with("--") {
        return has(words, "--");
    }
    !has(words, &format!("!{w}"))
        && (has(words, w) || has(words, "*") || has(words, "@color") && listed("@color", w))
}

fn has(words: &str, w: &str) -> bool {
    words.split_whitespace().any(|x| x == w)
}

/// The words of the table line naming `name`.
fn line(name: &str) -> Option<&'static str> {
    TABLE.lines().find_map(|l| {
        let (names, words) = l.split_once(':')?;
        names.split(' ').any(|n| n == name).then_some(words)
    })
}

/// `v` without a trailing `!important`.
fn unimportant(v: &str) -> &str {
    let t = v.trim_end();
    t.len()
        .checked_sub(9)
        .filter(|&n| {
            t.get(n..)
                .is_some_and(|tail| tail.eq_ignore_ascii_case("important"))
        })
        .and_then(|n| t[..n].trim_end().strip_suffix('!'))
        .unwrap_or(v)
}

/// Brackets balanced, no `;` or `!` outside them, and — unless `custom` —
/// no `{}` block and none left open. A custom property takes any token
/// stream, and the end of the text closes what it left open (`--x: {` is
/// supported).
fn balanced(v: &str, custom: bool) -> bool {
    let mut quoting = Quoting::default();
    let mut open = Vec::new();
    for c in v.chars() {
        let close = match c {
            _ if quoting.feed(c) => continue,
            '(' => ')',
            '[' => ']',
            '{' if custom => '}',
            ')' | ']' | '}' if open.last() == Some(&c) => {
                open.pop();
                continue;
            }
            ';' | '!' if !open.is_empty() => continue,
            ')' | ']' | '}' | '{' | ';' | '!' => return false,
            _ => continue,
        };
        open.push(close);
    }
    custom || open.is_empty()
}
