//! Name from contents — the accname §2F recursion.
//!
//! A role that names from its contents does *not* name from its raw text: the
//! algorithm walks the descendants and takes each one's **text alternative**,
//! which for a replaced element is `alt`/`<title>`/a control's value, not the
//! (empty) text it contains. That is why Chrome names the Wikipedia logo link
//! "Wikipedia The Free Encyclopedia" from two `<img alt>` children with no DOM
//! text between them, and why the W3C search button is named from its graphic.
//!
//! Per node, in tree order:
//!
//! - **Text** — its characters, in the case `text-transform` paints them
//!   (`bl-e48d`), unless CSS hid it.
//! - **An element that supplies its own alternative** — `aria-label`,
//!   `aria-labelledby`, `alt`, an SVG `<title>`, or an embedded control's value
//!   — contributes *that* and is not descended into.
//! - **Any other element** — its `::before`, its children (recursively, whatever
//!   its own role), then its `::after`. Rule 2F applies to every descendant in
//!   the recursion, not only to name-from-contents roles.
//! - **Excluded subtrees** — `aria-hidden`/`inert` ([`crate::ax::hidden`]) and
//!   anything CSS made invisible — contribute nothing, matching what a screen
//!   reader would read.
//! - **Source and data** — `<script>`, `<style>`, `<template>`, `<noscript>`
//!   ([`crate::tags::is_source`]) — contribute nothing either, and unlike a hidden
//!   node not even to a reference that names one directly: measured in Chrome
//!   158 (`bl-b124`), `<th><style>.x{}</style>Drawing</th>` is "Drawing", and
//!   `<button aria-labelledby=s>x</button><style id=s>.lab{}</style>` is "x".
//!
//! The recursion descends through [`Document::ax_children`], never through the
//! raw child list, so a node the AX *tree* does not contain cannot name it
//! either: a `<video>`'s fallback prose is not the name of the `<a>` around it,
//! in any recipe, and a closed `<details>`'s body is not the name of its
//! heading (`bl-0aaf`). That is one accessor rather than two walks each
//! remembering to ask the same question.
//!
//! Each node contributes **at most once**: the visited set is the spec's cycle
//! guard, so a reference pointing back into the subtree terminates instead of
//! looping. It is *not* the rule that stops the walk at an element with its own
//! alternative — that is rule 2F above, and conflating the two is what made an
//! `aria-labelledby` target the one node exempt from 2F (`bl-0482`).
//!
//! Four doors lead in, one recursion behind them ([`contents_name`],
//! [`descendant_name`], [`element_name`], [`referenced_name`]); which one a name source knocks on is
//! the whole of what distinguishes the sources. What each door then permits is
//! [`walk::Via`], which the recursion reads through predicates and never
//! matches on.
//!
//! Spacing follows the **box**, not the role (`bl-fb69`, measured in Chrome
//! 158). Inline content is concatenated verbatim (`<button>Hello<span>world
//! </span>` is "Helloworld" in browsers too). Two things are fenced with
//! spaces: an alternative, which is a *word* standing in for an element, and
//! the contents of any element that is not a plain inline box — a block, a
//! table cell, a list item, an inline-block, a flex container — plus the line
//! breaks `<br>`/`<wbr>` and any control ([`breaks`]): `v<button>inner
//! </button>w` is "v inner w". So `<button><div>a</div><div>b</div>`
//! is "a b" and a grid row of `<td>`s is "G1 10", while a row of
//! `<span role=gridcell>`s stays "ab". The caller collapses runs, so the
//! fences never double up.

mod native;
mod walk;

use crate::ax;
use crate::css::{Display, Styles};
use crate::dom::{Document, Element, NodeId, NodeKind};
use native::native_alternative;
pub use native::{button_default, svg_title};
use walk::Walk;

/// The name `id`'s **descendants** compute for it: rule 2F over its children,
/// for a role that names from its contents. `spent` names nodes that must not
/// contribute — the accname rule that a `<label>` does not read back the
/// control it labels, which would otherwise name the control after itself.
pub fn contents_name(
    doc: &Document,
    id: NodeId,
    styles: Option<&Styles>,
    spent: &[NodeId],
) -> String {
    let w = Walk::contents(doc, styles);
    let mut visited = vec![id];
    visited.extend_from_slice(spent);
    let mut out = String::new();
    children_text(&w, id, &mut visited, &mut out);
    out
}

/// What one descendant contributes to an ancestor's name: rule 2F applied to
/// `id` exactly as [`contents_name`] applies it to each child — the door a
/// `<table>` enters its `<caption>` by.
pub fn descendant_name(doc: &Document, id: NodeId, styles: Option<&Styles>) -> String {
    let w = Walk::contents(doc, styles);
    let mut out = String::new();
    node_text(&w, id, &mut Vec::new(), &mut out);
    out
}

/// The text alternative of the element **itself** — rule 2F applied *to* `id`,
/// so an element that supplies its own alternative contributes that and is not
/// descended into. The door a `<label>` and a `<legend>` enter by: measured,
/// Chrome 139 names a fieldset "LA" for `<legend aria-label=LA>LT</legend>`
/// and a control "LB" for `<label for aria-label=LB>LT</label>`, and names
/// neither when the label or legend is `display:none`. Being the node the
/// computation is *about*, it also reads its own `title` (`bl-d8ff`).
pub fn element_name(
    doc: &Document,
    id: NodeId,
    styles: Option<&Styles>,
    spent: &[NodeId],
) -> String {
    let w = Walk::subject(doc, styles);
    let mut out = String::new();
    node_text(&w, id, &mut spent.to_vec(), &mut out);
    out
}

/// The text alternative of an `aria-labelledby` target: [`element_name`] under
/// [`walk::Via::Target`], which is the whole difference a reference makes.
pub fn referenced_name(doc: &Document, id: NodeId, styles: Option<&Styles>) -> String {
    let w = Walk::referenced(doc, styles);
    let mut out = String::new();
    node_text(&w, id, &mut Vec::new(), &mut out);
    out
}

/// `::before` + every child's contribution + `::after`. Generated content
/// exists only under a cascade: its strings, after any quote mark it
/// inserts ([`native::quotes`]).
fn children_text(w: &Walk, id: NodeId, visited: &mut Vec<NodeId>, out: &mut String) {
    let inline = Display::Inline;
    let [mut before, mut after] = [(String::new(), inline), (String::new(), inline)];
    if let Some(s) = w.styles {
        let (open, close) = native::quotes(w.doc, id, s);
        before = (open + s.before(id).unwrap_or(""), s.before_display(id));
        after = (close + s.after(id).unwrap_or(""), s.after_display(id));
    }
    generated(out, &before.0, before.1);
    for c in w.doc.ax_children(id) {
        node_text(w, c, visited, out);
    }
    generated(out, &after.0, after.1);
}

/// Generated text, spaced off like an element's when its box is not a plain
/// inline one: `::after { content: "A"; display: block }` on "Bgen" is
/// "Bgen A" (Chrome 158).
fn generated(out: &mut String, text: &str, display: Display) {
    match display {
        Display::None => {}
        d if d.inline() => out.push_str(text),
        _ => fence(out, text),
    }
}

fn node_text(w: &Walk, id: NodeId, visited: &mut Vec<NodeId>, out: &mut String) {
    match &w.doc.node(id).kind {
        // A text node needs no check of its own: the only ways it can be
        // outside the name are its parent element being hidden (caught below,
        // before the recursion reaches here) and structural concealment
        // (caught by [`Document::ax_children`], which is the only way in).
        NodeKind::Text(t) => out.push_str(w.styles.map_or(t, |s| s.text(id, t))),
        NodeKind::Element(el) => element_text(w, id, el, visited, out),
        NodeKind::Comment(_)
        | NodeKind::Doctype(_)
        | NodeKind::Document
        | NodeKind::Fragment
        | NodeKind::Shadow(_) => {}
    }
}

fn element_text(w: &Walk, id: NodeId, el: &Element, visited: &mut Vec<NodeId>, out: &mut String) {
    let concealed = !w.reads_hidden() && hidden(w.doc, id, el, w.styles);
    let silent = native::silent(&el.name) && !Styles::source_shown(w.styles, id, &el.name);
    if concealed || silent || visited.contains(&id) {
        return;
    }
    // Not popped: once counted, a node is spent for this whole computation.
    visited.push(id);
    let inner = &w.below();
    let mut said = String::new();
    match alternative(inner, id, el, visited) {
        Some(text) => fence(&mut said, &text),
        None => {
            let mut own = String::new();
            if w.reads_itself() || !native::opaque(w.doc, id, el) {
                children_text(inner, id, visited, &mut own);
            } else if let Some(legend) = super::related::legend(w.doc, id) {
                node_text(inner, legend, visited, &mut own);
            }
            match breaks(w.doc, id, el, w.styles, own.trim_ascii().is_empty()) {
                true => fence(&mut said, &own),
                false => said.push_str(&own),
            }
        }
    }
    // §2I is last and conditional on saying nothing at all — which an
    // alternative can do: `<img alt="" title=T>` is "T" in Chrome, so the test
    // is the text, not whether a source matched.
    if said.trim_ascii().is_empty() && w.reads_title() {
        if let Some(t) = super::collapsed_attr(el, "title") {
            fence(&mut said, &t);
        }
    }
    out.push_str(&said);
}

/// Whether `el`'s box separates its contents from the text either side: every
/// box but a plain inline one ([`Display::of`]), and one that is atomic
/// whatever its `display` ([`native::atomic`]) — except an inline-level box
/// with nothing in it: `a<span style="display:inline-block"></span>c` is "ac"
/// in Chrome 158, while an empty block and an empty `<button>` give "a c"
/// (`bl-d94b`).
fn breaks(doc: &Document, id: NodeId, el: &Element, styles: Option<&Styles>, empty: bool) -> bool {
    let display = Display::of(styles, id, &el.name);
    native::atomic(doc, id, el) || (!display.inline() && (display.block_level() || !empty))
}

/// Space `text` off from the text either side of it: an alternative is a
/// *word* standing in for an element, and a non-inline box is its own run.
fn fence(out: &mut String, text: &str) {
    out.push(' ');
    out.push_str(text);
    out.push(' ');
}

/// Whether the element is outside the accessible name: semantically excluded,
/// or invisible. `visibility:hidden` counts — an invisible label is not a label
/// — even though it leaves its box in place for geometry.
pub fn hidden(doc: &Document, id: NodeId, el: &Element, styles: Option<&Styles>) -> bool {
    ax::excluded(doc, id, el)
        || styles.is_some_and(|s| {
            s.display_none(id) || s.visibility(id) == crate::css::Visibility::Hidden
        })
}

/// What an element contributes *instead of* its contents, if anything.
fn alternative(w: &Walk, id: NodeId, el: &Element, visited: &mut Vec<NodeId>) -> Option<String> {
    super::aria_label(w.doc, id, el)
        .or_else(|| labelledby(w, el, visited))
        .or_else(|| native_alternative(w.doc, id, el).map(|v| unfilled(w, id, el, v, visited)))
        .or_else(|| native::range_value(w.doc, id, el))
}

/// A text field with no value speaks its own name instead — its label, else
/// its `title`, else its placeholder ([`super::placeholder`]). Measured in
/// Chrome 158 (`bl-2d76`): `a<input placeholder=P>c` is "a P c" (with
/// `value=V`, "a V c"), and so are an input titled `P`, one whose
/// `<label for>` says `P`, and an empty `<textarea placeholder=P>`. The label
/// is read with `visited` as its spent set, so two fields labelled by each
/// other's labels end.
fn unfilled(w: &Walk, id: NodeId, el: &Element, value: String, visited: &[NodeId]) -> String {
    if !value.is_empty() || !crate::css::takes_placeholder(el) {
        return value;
    }
    super::related::label(w.doc, id, el)
        .map(|l| element_name(w.doc, l, w.styles, visited))
        .filter(|l| !l.trim_ascii().is_empty())
        .or_else(|| super::collapsed_attr(el, "title"))
        .or_else(|| super::placeholder(w.doc, id, el))
        .unwrap_or_default()
}

/// `aria-labelledby`, resolved through the same recursion so the visited set
/// guards it — but only from outside a reference: one hop is the whole of §2B,
/// so neither a target nor anything under it follows a further reference.
/// A reference that resolves to nothing is no alternative, and the element
/// falls through to its own contents.
fn labelledby(w: &Walk, el: &Element, visited: &mut Vec<NodeId>) -> Option<String> {
    if !w.follows_references() {
        return None;
    }
    let raw = el.attr("aria-labelledby")?;
    let w = &Walk::referenced(w.doc, w.styles);
    let mut out = String::new();
    for target in raw
        .split_whitespace()
        .filter_map(|t| w.doc.element_by_id(Document::ROOT, t))
    {
        node_text(w, target, visited, &mut out);
    }
    Some(out).filter(|s| !s.trim_ascii().is_empty())
}
