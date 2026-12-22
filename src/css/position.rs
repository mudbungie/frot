//! Computed `position`, and which absolutely positioned descendants a box is
//! the containing block of (`layout.md` §6.1, `bl-a111`). Layout places
//! nothing by either — every box stays in flow (`layout.md` §6); they answer
//! `offsetParent` and whether a box is out of flow.
//!
//! Every row is Firefox 153.0esr's, read through `offsetParent`
//! (`src/js/tests/offsetparent/`): a value Firefox drops as invalid is not a
//! declaration at all, so the valid one it would have beaten wins.

use super::computed::Applied;
use super::selector::Pseudo;
use super::Display;

/// Computed `position`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Position {
    #[default]
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

impl Position {
    /// The winning valid `position` of the box `pseudo` names; `inherited`
    /// is what `inherit` computes to.
    pub(super) fn of(applied: &[Applied], pseudo: Option<Pseudo>, inherited: Position) -> Self {
        let valid = |a: &Applied| Some((a.key(), Self::parse(&a.value, inherited)?));
        let named = applied
            .iter()
            .filter(|a| a.pseudo == pseudo && a.name == "position");
        let winner = named.filter_map(valid).max_by_key(|(key, _)| *key);
        winner.map(|(_, position)| position).unwrap_or_default()
    }

    fn parse(value: &str, inherited: Position) -> Option<Self> {
        Some(match value.trim().to_ascii_lowercase().as_str() {
            "static" | "initial" | "unset" | "revert" | "revert-layer" => Position::Static,
            "relative" => Position::Relative,
            "absolute" => Position::Absolute,
            "fixed" => Position::Fixed,
            "sticky" => Position::Sticky,
            "inherit" => inherited,
            _ => return None,
        })
    }

    /// Absolutely positioned (`absolute` or `fixed`): out of flow.
    pub fn absolute(self) -> bool {
        matches!(self, Position::Absolute | Position::Fixed)
    }

    /// The keyword `getComputedStyle` answers.
    pub fn keyword(self) -> &'static str {
        match self {
            Position::Static => "static",
            Position::Relative => "relative",
            Position::Absolute => "absolute",
            Position::Fixed => "fixed",
            Position::Sticky => "sticky",
        }
    }
}

/// The absolutely positioned descendants a box is the containing block of,
/// least first: none, `position: absolute` ones, or `position: fixed` ones
/// too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Containing {
    #[default]
    None,
    Absolute,
    Fixed,
}

/// Properties that make any box contain fixed descendants unless `none`,
/// each with its aliases — one property under several names, so one cascade.
const FILTERS: &[&[&str]] = &[&["filter", "-webkit-filter"], &["backdrop-filter"]];
/// `will-change` hints that do the same.
const FILTER_HINTS: &[&str] = &["filter", "backdrop-filter"];
/// Properties that make a box other than an inline one contain fixed
/// descendants unless `none` — a transform does not apply to an inline box.
const TRANSFORMS: &[&[&str]] = &[
    &["transform", "-webkit-transform", "-moz-transform"],
    &["translate"],
    &["rotate"],
    &["scale"],
    &["perspective", "-webkit-perspective"],
    &["offset-path"],
];
const TRANSFORM_STYLE: &[&str] = &["transform-style", "-webkit-transform-style"];
/// `will-change` hints that do the same.
const TRANSFORM_HINTS: &[&str] = &[
    "transform",
    "-webkit-transform",
    "-moz-transform",
    "translate",
    "rotate",
    "scale",
    "perspective",
    "offset-path",
    "transform-style",
    "contain",
];
/// A value that sets nothing. `inherit` is here as a declared residual: the
/// parent's value of each property is not kept.
const OFF: &[&str] = &[
    "none",
    "initial",
    "unset",
    "revert",
    "revert-layer",
    "inherit",
];

impl Containing {
    /// What the properties other than `position` make of a box whose
    /// computed display is `display` ([`super::Styles::containing`] adds
    /// `position`).
    pub(super) fn of(applied: &[Applied], display: Display) -> Self {
        let value = |names: &[&str]| {
            let named = applied
                .iter()
                .filter(|a| a.pseudo.is_none() && names.contains(&&*a.name));
            let winner = named.max_by_key(|a| a.key())?;
            Some(winner.value.trim().to_ascii_lowercase())
        };
        let set = |names: &&[&str]| value(names).is_some_and(|v| !OFF.contains(&&*v));
        let has = |names: &[&str], tokens: &[&str]| {
            let listed = |v: String| v.split([' ', ',']).any(|t| tokens.contains(&t));
            value(names).is_some_and(listed)
        };
        let will = |hints: &[&str]| has(&["will-change"], hints);
        let transformed = || {
            TRANSFORMS.iter().any(set)
                || will(TRANSFORM_HINTS)
                || has(TRANSFORM_STYLE, &["preserve-3d"])
                || has(&["contain"], &["layout", "paint", "strict", "content"])
                || has(&["content-visibility"], &["auto", "hidden"])
        };
        if FILTERS.iter().any(set)
            || will(FILTER_HINTS)
            || (display != Display::Inline && transformed())
        {
            Containing::Fixed
        } else if will(&["position"]) {
            Containing::Absolute
        } else {
            Containing::None
        }
    }
}
