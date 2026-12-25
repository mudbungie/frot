//! An `<input>`'s value against its own constraints (`bl-51e9`, `bl-27b2`),
//! all skipped for an empty value: the type (`email`, `url`), `pattern` (the
//! engine's own `RegExp`, [`crate::js::engine::pattern_matches`]; one that
//! does not compile is ignored), the range (`min`/`max` on `number`, `range`,
//! `date`, `time` and `datetime-local`; a `time` range whose `max` is before
//! its `min` wraps round midnight, and a value outside it under- and
//! overflows both) and the step (`step`, else 1 for `number` and `date`, 60
//! seconds for `time` and `datetime-local`; the base is `min`, else the
//! `value` attribute, else 0 — 1970-01-01 for the dates; `step=any` has
//! none). A `range` input's value is sanitized into its bounds (0 and 100
//! unless set) and onto its step, so only a `max` below its `min` puts it
//! out of range. Firefox 153 has no `month` or `week` input: both are text.

use super::super::control::sanitized as text;
use super::parse::{email, key};
use super::{OVER, PATTERN, STEP, TYPE, UNDER};
use crate::dom::Element;

/// The types an `<input>` may be; any other spelling is `text`.
const KINDS: [&str; 20] = [
    "text",
    "search",
    "tel",
    "url",
    "email",
    "password",
    "date",
    "time",
    "datetime-local",
    "number",
    "range",
    "color",
    "checkbox",
    "radio",
    "file",
    "submit",
    "image",
    "reset",
    "button",
    "hidden",
];
/// The types `pattern` applies to.
const PATTERNED: [&str; 6] = ["text", "search", "tel", "url", "email", "password"];
/// The types with range limitations.
const RANGED: [&str; 5] = ["number", "range", "date", "time", "datetime-local"];

/// The input's type, `text` when it names none.
pub(super) fn kind(el: &Element) -> String {
    let raw = super::input_type(el);
    let known = KINDS.contains(&raw.as_str());
    if known {
        raw
    } else {
        "text".to_owned()
    }
}

/// The value as the type sanitizes it: a date or time that does not parse is
/// empty, like a number that does not.
pub(super) fn sanitized(el: &Element, kind: &str) -> String {
    let value = text(kind, el.attr("value").unwrap_or_default());
    let dated = !matches!(kind, "number" | "range") && key(kind, &value).is_none();
    if dated && RANGED.contains(&kind) {
        String::new()
    } else {
        value
    }
}

/// The flags the value raises: [`TYPE`], [`PATTERN`], [`UNDER`], [`OVER`],
/// [`STEP`].
pub(super) fn flags(el: &Element, kind: &str) -> u16 {
    let value = sanitized(el, kind);
    let parts: Vec<&str> = match kind == "email" && el.attr("multiple").is_some() {
        true => value
            .split(',')
            .map(|p| p.trim_matches(|c: char| c.is_ascii_whitespace()))
            .collect(),
        false => vec![&value],
    };
    let mismatch = |p: &str| match kind {
        "email" => !email(p),
        "url" => url::Url::parse(p).is_err(),
        _ => false,
    };
    let pattern = el.attr("pattern").filter(|_| PATTERNED.contains(&kind));
    let unmatched = |p: &str| {
        pattern.is_some_and(|re| crate::js::engine::pattern_matches(re, p) == Some(false))
    };
    let bit = |on: bool, bit: u16| if on { bit } else { 0 };
    let typed = bit(parts.iter().any(|p| mismatch(p)), TYPE);
    let patterned = bit(parts.iter().any(|p| unmatched(p)), PATTERN);
    let stepped = bit(grid(el, kind).is_some_and(|(q, _, _)| off(q)), STEP);
    let all = typed | patterned | bounded(el, kind) | stepped;
    bit(!value.is_empty() || kind == "range", all)
}

/// `Some(in range)` when the type has range limitations and `min` or `max`
/// sets one (a `range` input always has them); an empty value is in range.
pub(super) fn range(el: &Element, kind: &str) -> Option<bool> {
    let (lo, hi) = bounds(el, kind);
    let limited = lo.is_some() || hi.is_some() || current(el, kind).is_none();
    (RANGED.contains(&kind) && limited).then_some(bounded(el, kind) == 0)
}

/// `min` and `max` as keys: a `range` input's are 0 and 100 by default.
pub(super) fn bounds(el: &Element, kind: &str) -> (Option<f64>, Option<f64>) {
    let bound = |name: &str, dflt: f64| {
        let set = el.attr(name).and_then(|s| key(kind, s));
        set.or((kind == "range").then_some(dflt))
    };
    (bound("min", 0.0), bound("max", 100.0))
}

/// The value as a key: a `range` input's sanitized into its bounds (its
/// default the midpoint, or `min` when `max` is below it) and onto its step.
pub(super) fn current(el: &Element, kind: &str) -> Option<f64> {
    let value = key(kind, &sanitized(el, kind));
    if kind != "range" {
        return value;
    }
    let (lo, hi) = (
        bounds(el, kind).0.unwrap_or(0.0),
        bounds(el, kind).1.unwrap_or(100.0),
    );
    let ordered = hi >= lo;
    let mid = if ordered { lo + (hi - lo) / 2.0 } else { lo };
    let mut v = value.unwrap_or(mid).max(lo);
    if ordered {
        v = v.min(hi);
    }
    let (step, base) = step(el, kind).unwrap_or((1.0, lo));
    let mut v = base + ((v - base) / step).round() * step;
    if ordered && v > hi {
        v -= step;
    }
    Some(v)
}

/// [`UNDER`] and [`OVER`] as the value sets them. Only `time` wraps: a
/// value outside a reversed range sets both.
fn bounded(el: &Element, kind: &str) -> u16 {
    let (lo, hi) = bounds(el, kind);
    let Some(v) = current(el, kind).filter(|_| RANGED.contains(&kind)) else {
        return 0;
    };
    let under = lo.is_some_and(|l| v < l);
    let over = hi.is_some_and(|h| v > h);
    let reversed = kind == "time" && lo > hi && hi.is_some();
    match reversed {
        true if under && over => UNDER | OVER,
        true => 0,
        false => (u16::from(under) * UNDER) | (u16::from(over) * OVER),
    }
}

/// The step and its base, in the type's keys; `None` for `step=any` or a
/// type with no step.
fn step(el: &Element, kind: &str) -> Option<(f64, f64)> {
    let dflt = match kind {
        "number" | "range" | "date" => 1.0,
        "time" | "datetime-local" => 60.0,
        _ => return None,
    };
    let raw = el.attr("step");
    let any = raw.is_some_and(|s| s.trim().eq_ignore_ascii_case("any"));
    let step = raw.and_then(|s| key("number", s)).filter(|&s| s > 0.0);
    let base = ["min", "value"]
        .iter()
        .find_map(|a| el.attr(a).and_then(|s| key(kind, s)));
    (!any).then(|| (step.unwrap_or(dflt), base.unwrap_or(0.0)))
}

/// Where the value sits on its step's grid — (steps from the base, the
/// step, the base) — or `None` when there is no step or no value.
fn grid(el: &Element, kind: &str) -> Option<(f64, f64, f64)> {
    let (step, base) = step(el, kind)?;
    Some(((current(el, kind)? - base) / step, step, base))
}

fn off(q: f64) -> bool {
    (q - q.round()).abs() > 1e-9
}

/// The valid values either side of a value off its step that are within
/// `min` and `max`, low first.
pub(super) fn nearest(el: &Element, kind: &str) -> Vec<f64> {
    let (lo, hi) = bounds(el, kind);
    let fits = |v: &f64| lo.is_none_or(|l| *v >= l) && hi.is_none_or(|h| *v <= h);
    let pair = grid(el, kind).map(|(q, step, base)| {
        let low = base + q.floor() * step;
        [low, low + step]
    });
    pair.unwrap_or_default().into_iter().filter(fits).collect()
}
