//! Pseudo-class and pseudo-element parsing: what follows a `:` in a compound.
//!
//! Supported: the `::before` / `::after` pseudo-elements (legacy single-colon
//! spelling too), the child-indexed pseudo-classes (`:nth-child()` and its
//! family, [`super::nth`]), the state pseudo-classes ([`super::state`], and `NEVER`
//! for those known to be false), and the logical pseudo-classes `:is(…)`,
//! `:where(…)` and `:not(…)`, each over a comma-separated list of complex
//! selectors. Every other pseudo parses into [`Simple::Unsupported`], which
//! never matches — a pseudo-class written with two colons (`::first-child`)
//! among them.
//!
//! `:is()` and `:where()` take a forgiving list (Selectors 4
//! `<forgiving-selector-list>`): an argument that does not parse, or that
//! carries a pseudo-element, is dropped and the rest still match — `:is()`
//! with none left matches nothing (measured, Firefox 153.0esr, probe
//! `js/tests/isforgive/`). `:not()` takes an unforgiving list.
//!
//! A logical pseudo-class is itself [`Simple::Unsupported`] when the engine
//! could not answer it truthfully:
//!
//! - for `:not()`, an argument that does not parse or carries a
//!   pseudo-element;
//! - an unterminated argument list;
//! - for `:not()` only, an argument holding an unsupported simple at any
//!   depth. "Never matches" is a safe reading of `:nth-col()`, whose answer
//!   the engine does not know, but its negation would be "always matches" —
//!   `:not(:nth-col(1))` must fail closed, not open. (`:not(:hover)` is another
//!   matter: `:hover` is known to be false, so its negation matches.)
//!   Inside `:is()` / `:where()` an unsupported argument simply never matches
//!   and the other arguments still can.

use super::escape::{ident, Quoting};
use super::has;
use super::nth::Nth;
use super::selector::{Pseudo, Selector, Simple};
use super::selparse::{parse_selector, split_top};
use super::state::State;

pub(super) enum PseudoTok {
    Element(Pseudo),
    Class(Simple),
}

/// Parse the pseudo whose first `:` is at `start`; returns it and the index
/// just past it.
pub(super) fn parse_pseudo(b: &[char], start: usize) -> (PseudoTok, usize) {
    let mut i = start + 1;
    let double = i < b.len() && b[i] == ':';
    if double {
        i += 1;
    }
    let (name, n) = ident(b, i);
    let name = name.to_ascii_lowercase();
    if n < b.len() && b[n] == '(' {
        return match closing(b, n) {
            Some(close) => {
                let args: String = b[n + 1..close].iter().collect();
                (PseudoTok::Class(logical(&name, &args, double)), close + 1)
            }
            None => (PseudoTok::Class(Simple::Unsupported), b.len()),
        };
    }
    let tok = match (name.as_str(), double) {
        ("before", _) => PseudoTok::Element(Pseudo::Before),
        ("after", _) => PseudoTok::Element(Pseudo::After),
        ("scope", false) => PseudoTok::Class(Simple::Scope),
        ("host", false) => PseudoTok::Class(Simple::Host(Vec::new())),
        (name, false) if NEVER.contains(&name) => PseudoTok::Class(Simple::Never),
        (name, false) => {
            let state = || State::named(name).map_or(Simple::Unsupported, Simple::State);
            PseudoTok::Class(Nth::named(name).map_or_else(state, Simple::Nth))
        }
        _ => PseudoTok::Class(Simple::Unsupported),
    };
    (tok, n)
}

/// The index of the `)` that closes the `(` at `open` — `None` when none
/// does. A bracket in a string or an escape (`:not(.a\\))`) is text.
pub(super) fn closing(b: &[char], open: usize) -> Option<usize> {
    let mut depth = 0u32;
    let mut quoting = Quoting::default();
    for (n, &c) in b.iter().enumerate().skip(open) {
        match c {
            c if quoting.feed(c) => {}
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(n);
        }
    }
    None
}

/// Pseudo-classes that are false for every element of a page nobody is
/// using: no pointer, no history, no full-screen request,
/// no autofill, no user edit, no media playing. Measured in headless Chrome
/// 158 (`tests/fixtures/fidelity/state.html`, `pseudo.html`).
const NEVER: [&str; 14] = [
    "hover",
    "active",
    "visited",
    "fullscreen",
    "picture-in-picture",
    "autofill",
    "-webkit-autofill",
    "user-valid",
    "user-invalid",
    "playing",
    "seeking",
    "buffering",
    "stalled",
    "volume-locked",
];

/// The functional pseudo-class `:name(args)`, or [`Simple::Unsupported`]
/// (module doc).
fn logical(name: &str, args: &str, double: bool) -> Simple {
    match (name, double) {
        ("is", false) => Simple::Is(forgiving(args)),
        ("where", false) => Simple::Where(forgiving(args)),
        ("not", false) => list(args)
            .filter(|list| list.iter().all(Selector::evaluable))
            .map_or(Simple::Unsupported, Simple::Not),
        ("has", false) => has::parse(args).map_or(Simple::Unsupported, Simple::Has),
        // The argument of each is one compound selector (CSS Scoping §3).
        ("host", false) => compounds(args).map_or(Simple::Unsupported, Simple::Host),
        ("slotted", true) => compounds(args).map_or(Simple::Unsupported, Simple::Slotted),
        ("lang", false) => word(args).map_or(Simple::Unsupported, Simple::Lang),
        // One identifier, kept as written (Firefox 153: `:state(UP)` is not
        // `:state(up)`; js.md §15.6).
        ("state", false) => name_arg(args).map_or(Simple::Unsupported, Simple::CustomState),
        // Any other identifier is valid and names no direction (Chrome 158).
        ("dir", false) => match word(args).as_deref() {
            Some("rtl") => Simple::Dir(true),
            Some("ltr") => Simple::Dir(false),
            Some(_) => Simple::Never,
            None => Simple::Unsupported,
        },
        (name, false) => Nth::function(name, args).map_or(Simple::Unsupported, Simple::Nth),
        _ => Simple::Unsupported,
    }
}

/// A list of compound selectors: [`list`], with no combinator in any.
fn compounds(args: &str) -> Option<Vec<Selector>> {
    list(args).filter(|l| l.iter().all(|s| s.parts.len() == 1))
}

/// The one identifier `args` holds, lower-cased.
fn word(args: &str) -> Option<String> {
    name_arg(args).map(|w| w.to_ascii_lowercase())
}

/// The one identifier `args` holds.
fn name_arg(args: &str) -> Option<String> {
    let b: Vec<char> = args.trim().chars().collect();
    let (word, end) = ident(&b, 0);
    (!word.is_empty() && end == b.len()).then_some(word)
}

/// A comma-separated list of complex selectors, parsed unforgivingly: `None`
/// if any one does not parse or carries a pseudo-element.
pub(super) fn list(args: &str) -> Option<Vec<Selector>> {
    split_top(args, ',').iter().map(|a| argument(a)).collect()
}

/// The same list parsed forgivingly: an argument Firefox would refuse is
/// dropped — one [`list`] would refuse, or one naming a pseudo Firefox does
/// not know ([`super::supports::valid_names`]): `:is(:bogus, i)` is `:is(i)`.
fn forgiving(args: &str) -> Vec<Selector> {
    let valid = |a: &&String| super::supports::valid_names(a);
    split_top(args, ',')
        .iter()
        .filter(valid)
        .filter_map(|a| argument(a))
        .collect()
}

/// One argument of a logical pseudo-class: a complex selector with no
/// pseudo-element.
pub(super) fn argument(a: &str) -> Option<Selector> {
    parse_selector(a).filter(|s| !s.pseudo_element())
}

#[cfg(test)]
mod tests;
