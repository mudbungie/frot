//! Constraint validation: an element's validity flags, whether it is a
//! candidate (`willValidate`), its validation message, and the selectors that
//! read them — `:valid`, `:invalid`, `:in-range`, `:out-of-range`
//! (`bl-51e9`, `bl-27b2`). The one answer the script surface
//! (`validity`, `checkValidity`, js.md §29) and the cascade both read,
//! measured on Firefox 153.0esr (`src/js/tests/validity/`).
//!
//! A value is what the arena holds: frot keeps no dirty value (a script's
//! `value` writes the attribute, a textarea's its text) and no user edits
//! one, so `maxlength`/`minlength` never fail and no input is bad. A
//! checkbox's or radio's checkedness is the live one ([`super::checked`]).
//!
//! - **Candidates** — an `<input>` that is not `hidden`, `reset` or
//!   `button`, a `<select>`, a `<textarea>`, a submit `<button>`; barred when
//!   disabled, inside a `<datalist>`, or an input or textarea with `readonly`
//!   (a checkbox too, though `readonly` does not apply to it). A
//!   form-associated custom element is one too, barred by `readonly` as a
//!   textarea is. A barred element keeps its flags; only its message,
//!   `checkValidity` and the selectors ignore them.
//! - **`<form>` and `<fieldset>`** — `:invalid` when a candidate they hold (a
//!   form: one it owns; a fieldset: one inside it) is invalid, else `:valid`.
//! - **Missing** — `required` with an empty value (as the type sanitizes it)
//!   on a text-like input or a textarea that is mutable (not disabled, not
//!   `readonly`); an unchecked checkbox, a named radio group none of whose
//!   radios is checked while one is `required` (every radio of it is
//!   missing), a file input, a select whose pick is its placeholder option
//!   or nothing — these four whether mutable or not.
//! - **The value's own constraints** ([`value`]): type, `pattern`, range and
//!   step mismatches, all skipped for an empty value.
//! - **A script's** — `setCustomValidity` (the custom error), or a
//!   form-associated element's `setValidity` (its flags), kept in the arena
//!   ([`crate::dom::live::internals`]).

use super::checked::{group, picked};
use super::control::elements;
use super::state::{disabled, has, input_type, required};
use crate::dom::{Document, Element, NodeId, NodeKind, WalkEvent};

mod message;
mod parse;
mod value;

/// The flags, as bits in `ValidityState`'s order: `valueMissing`,
/// `typeMismatch`, `patternMismatch`, `tooLong`, `tooShort`,
/// `rangeUnderflow`, `rangeOverflow`, `stepMismatch`, `badInput`,
/// `customError`.
pub const MISSING: u16 = 1;
pub const TYPE: u16 = 1 << 1;
pub const PATTERN: u16 = 1 << 2;
pub const UNDER: u16 = 1 << 5;
pub const OVER: u16 = 1 << 6;
pub const STEP: u16 = 1 << 7;
pub const CUSTOM: u16 = 1 << 9;

/// The validity flags of `id`; none for anything that is not an element.
pub fn flags(doc: &Document, id: NodeId) -> u16 {
    let set = doc.internals(id).map_or(0, |i| i.flags);
    match doc.element(id) {
        Some(_) if doc.face(id) => set,
        Some(el) => set | own(doc, id, el),
        None => 0,
    }
}

/// `willValidate`: whether `id` is a candidate for constraint validation.
pub fn will_validate(doc: &Document, id: NodeId) -> bool {
    doc.element(id).is_some_and(|el| candidate(doc, id, el))
}

/// `validationMessage`: a form-associated element's is the message its
/// internals set; a native control's is empty unless it is a candidate whose
/// flags say invalid — its custom error's message first, else Firefox's for
/// the first flag.
pub fn validation_message(doc: &Document, id: NodeId) -> String {
    let set = doc
        .internals(id)
        .map(|i| i.message.clone())
        .unwrap_or_default();
    let flags = flags(doc, id);
    let el = doc
        .element(id)
        .filter(|el| flags != 0 && candidate(doc, id, el));
    match el {
        _ if doc.face(id) => set,
        Some(_) if !set.is_empty() => set,
        Some(el) => message::text(el, &value::kind(el), flags),
        None => String::new(),
    }
}

/// `Some(true)` for `:valid`, `Some(false)` for `:invalid`, `None` for neither.
pub(super) fn valid(doc: &Document, id: NodeId, el: &Element) -> Option<bool> {
    let mut clean = true;
    match el.name.as_str() {
        "form" => elements(doc, &mut |n, e| {
            clean &= doc.form_owner(n) != Some(id) || !invalid(doc, n, e);
        }),
        "fieldset" => doc.walk(Some(id), &mut |ev, entry| {
            if let (WalkEvent::Enter(n), NodeKind::Element(e)) = (ev, &entry.kind) {
                clean &= !invalid(doc, n, e);
            }
        }),
        _ => return candidate(doc, id, el).then(|| flags(doc, id) == 0),
    }
    Some(clean)
}

/// `Some(true)` for `:in-range`, `Some(false)` for `:out-of-range`: a
/// candidate whose type has range limitations ([`value::range`]).
pub(super) fn in_range(doc: &Document, id: NodeId, el: &Element) -> Option<bool> {
    let kind = value::kind(el);
    let input = el.name == "input";
    value::range(el, &kind).filter(|_| input && candidate(doc, id, el))
}

fn invalid(doc: &Document, id: NodeId, el: &Element) -> bool {
    candidate(doc, id, el) && flags(doc, id) != 0
}

fn candidate(doc: &Document, id: NodeId, el: &Element) -> bool {
    let kind = input_type(el);
    let (can, readonly) = match el.name.as_str() {
        "input" => (
            !matches!(kind.as_str(), "hidden" | "reset" | "button"),
            true,
        ),
        "button" => (!matches!(kind.as_str(), "button" | "reset"), false),
        "textarea" => (true, true),
        name => (name == "select" || doc.face(id), doc.face(id)),
    };
    let in_datalist = super::selector::ancestors(doc, id).any(|(_, e)| e.name == "datalist");
    let barred = readonly && has(el, "readonly") || disabled(doc, id, el) || in_datalist;
    can && !barred
}

/// The flags a native control raises of itself.
fn own(doc: &Document, id: NodeId, el: &Element) -> u16 {
    let kind = value::kind(el);
    let constraints = match el.name.as_str() {
        "input" => value::flags(el, &kind),
        _ => 0,
    };
    constraints | if missing(doc, id, el) { MISSING } else { 0 }
}

fn missing(doc: &Document, id: NodeId, el: &Element) -> bool {
    let mutable = || !has(el, "readonly") && !disabled(doc, id, el);
    match (el.name.as_str(), input_type(el).as_str()) {
        ("input", "radio") => {
            let mine = group(doc, id, el);
            let (mut on, mut asked) = (false, false);
            elements(doc, &mut |n, e| {
                let radio = e.name == "input" && input_type(e) == "radio";
                let same = radio && group(doc, n, e) == mine;
                on |= same && picked(doc, n, e);
                asked |= same && has(e, "required");
            });
            mine.is_some() && asked && !on
        }
        _ if !required(el) => false,
        ("input", "checkbox") => !picked(doc, id, el),
        ("input", "file") => true,
        ("input", _) => mutable() && value::sanitized(el, &value::kind(el)).is_empty(),
        ("select", _) => select_missing(doc, id, el),
        _ => mutable() && doc.text_content(id).is_empty(),
    }
}

/// A required select's pick is nothing, or — for a drop-down (no `multiple`,
/// `size` at most 1) — its placeholder: a first option that is the select's
/// own child and whose value is empty.
fn select_missing(doc: &Document, id: NodeId, el: &Element) -> bool {
    let options = doc.options(id);
    let picked = options.iter().find(|&&o| doc.selectedness(o));
    let drop_down = !has(el, "multiple") && !el.list_box();
    let placeholder = options.first().filter(|&&n| {
        drop_down && doc.node(n).parent == Some(id) && doc.option_value(n).is_empty()
    });
    picked.is_none() || picked == placeholder
}

#[cfg(test)]
mod tests;
