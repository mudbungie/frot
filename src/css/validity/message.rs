//! `validationMessage`: Firefox 153.0esr's en-US text for the first flag that
//! is set, in the order valueMissing, typeMismatch, patternMismatch,
//! rangeOverflow, rangeUnderflow, stepMismatch (measured,
//! `src/js/tests/validity/message153.json`). Numbers are written as decimals
//! (`1000000000000000000000`, not `1e21`), dates as `MM/DD/YYYY` with the
//! year unpadded, times as `hh:mm AM` with the seconds, and then the
//! milliseconds, only when they are not zero.

use super::value::{bounds, nearest};
use super::{MISSING, OVER, PATTERN, TYPE, UNDER};
use crate::dom::Element;

/// The message for `flags` on `el`, an `<input>` of `kind` or another
/// control: flags a control raises of itself, so one of these is set and
/// the last is the step.
pub(super) fn text(el: &Element, kind: &str, flags: u16) -> String {
    let (lo, hi) = bounds(el, kind);
    let shown = |v: Option<f64>| show(kind, v.unwrap_or_default());
    let (less, more) = match kind {
        "number" | "range" => ("less", "more"),
        _ => ("earlier", "later"),
    };
    if flags & MISSING != 0 {
        missing(el, kind).to_owned()
    } else if flags & TYPE != 0 {
        let what = if kind == "email" {
            "an email address"
        } else {
            "a URL"
        };
        format!("Please enter {what}.")
    } else if flags & PATTERN != 0 {
        match el.attr("title").filter(|t| !t.is_empty()) {
            Some(title) => format!("Please match the requested format: {title}."),
            None => "Please match the requested format.".to_owned(),
        }
    } else if kind == "time" && flags & (UNDER | OVER) == UNDER | OVER {
        format!(
            "Please select a value between {} and {}.",
            shown(lo),
            shown(hi)
        )
    } else if flags & OVER != 0 {
        format!(
            "Please select a value that is no {more} than {}.",
            shown(hi)
        )
    } else if flags & UNDER != 0 {
        format!(
            "Please select a value that is no {less} than {}.",
            shown(lo)
        )
    } else {
        let near: Vec<String> = nearest(el, kind).iter().map(|&v| show(kind, v)).collect();
        match near.as_slice() {
            [one] => format!("Please select a valid value. The nearest valid value is {one}."),
            _ => format!(
                "Please select a valid value. The two nearest valid values are {}.",
                near.join(" and ")
            ),
        }
    }
}

fn missing(el: &Element, kind: &str) -> &'static str {
    match (el.name.as_str(), kind) {
        ("select", _) => "Please select an item in the list.",
        ("input", "checkbox") => "Please check this box if you want to proceed.",
        ("input", "radio") => "Please select one of these options.",
        ("input", "file") => "Please select a file.",
        ("input", "number") => "Please enter a number.",
        _ => "Please fill out this field.",
    }
}

/// A key of `kind` as Firefox writes it in a message.
fn show(kind: &str, v: f64) -> String {
    match kind {
        "date" => date(v),
        "time" => time(v),
        "datetime-local" => {
            let day = (v / 86_400.0).floor();
            format!("{}, {}", date(day), time(v - day * 86_400.0))
        }
        _ => decimal(v),
    }
}

/// A number to twelve places, its trailing zeros dropped.
fn decimal(v: f64) -> String {
    let s = format!("{v:.12}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn date(days: f64) -> String {
    let (y, m, d) = super::parse::civil(days);
    format!("{m:02}/{d:02}/{y}")
}

fn time(secs: f64) -> String {
    let ms = (secs * 1000.0).round() as i64;
    let (h, m, s, frac) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000);
    let half = if h < 12 { "AM" } else { "PM" };
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let tail = match (s, frac) {
        (0, 0) => String::new(),
        (s, 0) => format!(":{s:02}"),
        (s, f) => format!(":{s:02}.{f:03}"),
    };
    format!("{h12:02}:{m:02}{tail} {half}")
}
