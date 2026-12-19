//! Media-query evaluation against the fixed viewport (`layout.rs`
//! `VIEWPORT_WIDTH`/`VIEWPORT_HEIGHT`).
//!
//! The single authority for media-query semantics: `@media` preludes in the
//! cascade ([`super::parse`]), a `<link rel=stylesheet media=…>`'s
//! applicability in the gather phase (`run::gather`), and JS `matchMedia` (via
//! the `__frot_media_matches` syscall) all evaluate here, so no two of them can
//! disagree. The `media` attribute is the same media-query-list grammar as an
//! `@media` prelude, so it is the same call.
//!
//! Supported: media types `all`/`screen` (match) and `print` (does not);
//! `min-`/`max-`/bare `width` and `height` features with `px`/`em`/`rem`
//! values (`em`/`rem` at a 16px root font-size, so `80em == 1280px`), and the
//! same two features in Media Queries 4 range syntax (`width >= 1000px`,
//! `400px < width <= 1280px`); `orientation` (`landscape` at 1280x720); the
//! `and` combinator, comma (OR over the query list), `not` (whole-query
//! negation), and the no-op `only`. Anything unknown — feature, media type,
//! unit, or grammar (`or`, boolean features) — makes its query not match, even
//! under `not`: the spec's "malformed is `not all`", conservative.

use super::selparse::split_top;
use crate::layout::{VIEWPORT_HEIGHT, VIEWPORT_WIDTH};

/// Whether a media-query list matches the fixed viewport. Comma is OR; an
/// empty list means `all` (matches).
pub fn matches(list: &str) -> bool {
    if list.trim().is_empty() {
        return true;
    }
    split_top(list, ',')
        .iter()
        .any(|q| eval_query(q) == Some(true))
}

enum Tok {
    Ident(String),
    Cond(String),
}

/// One media query: `[only|not]? <type-or-cond> [and <cond>]*`. `None` is
/// malformed/unknown — it never matches, even under `not`.
fn eval_query(q: &str) -> Option<bool> {
    let toks = tokenize(q)?;
    let mut i = 0;
    let mut negate = false;
    match toks.first() {
        Some(Tok::Ident(w)) if w == "only" => i = 1,
        Some(Tok::Ident(w)) if w == "not" => {
            negate = true;
            i = 1;
        }
        _ => {}
    }
    let mut pass = match toks.get(i)? {
        Tok::Ident(t) => match t.as_str() {
            "all" | "screen" => true,
            "print" => false,
            _ => return None,
        },
        Tok::Cond(c) => eval_cond(c)?,
    };
    while i + 1 < toks.len() {
        match &toks[i + 1] {
            Tok::Ident(w) if w == "and" => {}
            _ => return None,
        }
        // Evaluate before AND-folding so an unknown condition poisons the
        // whole query (spec: `not all`) even when `pass` is already false.
        match toks.get(i + 2)? {
            Tok::Cond(c) => pass = eval_cond(c)? && pass,
            Tok::Ident(_) => return None,
        }
        i += 2;
    }
    Some(pass != negate)
}

/// Lex a query into lowercased idents and parenthesized conditions (the text
/// inside the parens). `None` on an unbalanced `(` or a stray `)`.
fn tokenize(q: &str) -> Option<Vec<Tok>> {
    let b: Vec<char> = q.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_whitespace() {
            i += 1;
        } else if b[i] == ')' {
            return None;
        } else if b[i] == '(' {
            let start = i + 1;
            let mut depth = 1u32;
            i += 1;
            while i < b.len() && depth > 0 {
                match b[i] {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                i += 1;
            }
            if depth > 0 {
                return None;
            }
            toks.push(Tok::Cond(b[start..i - 1].iter().collect()));
        } else {
            let start = i;
            while i < b.len() && !b[i].is_whitespace() && b[i] != '(' && b[i] != ')' {
                i += 1;
            }
            let w: String = b[start..i].iter().collect();
            toks.push(Tok::Ident(w.to_ascii_lowercase()));
        }
    }
    Some(toks)
}

/// One condition: `(feature: value)` or range syntax. Unknown features (and
/// valueless boolean forms) are `None`.
fn eval_cond(c: &str) -> Option<bool> {
    let Some((name, value)) = c.split_once(':') else {
        return eval_range(c);
    };
    let (name, value) = (name.trim().to_ascii_lowercase(), value.trim());
    if name == "orientation" {
        let landscape = VIEWPORT_WIDTH > VIEWPORT_HEIGHT;
        return match value.to_ascii_lowercase().as_str() {
            "landscape" => Some(landscape),
            "portrait" => Some(!landscape),
            _ => None,
        };
    }
    let px = to_px(value)?;
    if let Some(f) = name.strip_prefix("min-") {
        Some(dim(f)? >= px)
    } else if let Some(f) = name.strip_prefix("max-") {
        Some(dim(f)? <= px)
    } else {
        Some(dim(&name)? == px)
    }
}

/// A range condition: `feature op value`, `value op feature`, or
/// `value op feature op value` with both ops pointing the same way.
fn eval_range(c: &str) -> Option<bool> {
    let (mut terms, mut ops, mut cur) = (Vec::new(), Vec::new(), String::new());
    let mut chars = c.chars().peekable();
    while let Some(ch) = chars.next() {
        if matches!(ch, '<' | '>' | '=') {
            ops.push((ch, ch != '=' && chars.next_if_eq(&'=').is_some()));
            terms.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    terms.push(cur);
    let t: Vec<&str> = terms.iter().map(|s| s.trim()).collect();
    match ops[..] {
        [op] => match dim(t[0]) {
            Some(v) => Some(cmp(v, op, to_px(t[1])?)),
            None => Some(cmp(to_px(t[0])?, op, dim(t[1])?)),
        },
        [a, b] if a.0 != '=' && a.0 == b.0 => {
            let v = dim(t[1])?;
            Some(cmp(to_px(t[0])?, a, v) && cmp(v, b, to_px(t[2])?))
        }
        _ => None,
    }
}

/// The viewport's size along a range feature, `width` or `height`.
fn dim(name: &str) -> Option<f64> {
    match name.to_ascii_lowercase().as_str() {
        "width" => Some(f64::from(VIEWPORT_WIDTH)),
        "height" => Some(f64::from(VIEWPORT_HEIGHT)),
        _ => None,
    }
}

/// `a op b`, where op is `<`, `>` or `=` and the flag adds `=` to the first two.
fn cmp(a: f64, (op, eq): (char, bool), b: f64) -> bool {
    match op {
        '<' => a < b || (eq && a == b),
        '>' => a > b || (eq && a == b),
        _ => a == b,
    }
}

/// A `<number><unit>` length in px; `em`/`rem` at the 16px root font-size
/// (js.md §7 — the same conversion `matchMedia` always used). Unknown or
/// missing units are `None`.
fn to_px(v: &str) -> Option<f64> {
    let v = v.to_ascii_lowercase();
    let (num, scale) = if let Some(n) = v.strip_suffix("rem") {
        (n, 16.0)
    } else if let Some(n) = v.strip_suffix("em") {
        (n, 16.0)
    } else if let Some(n) = v.strip_suffix("px") {
        (n, 1.0)
    } else {
        return None;
    };
    num.trim().parse::<f64>().ok().map(|n| n * scale)
}

#[cfg(test)]
mod tests;
