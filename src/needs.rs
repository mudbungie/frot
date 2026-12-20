//! Capability gap detection.
//!
//! When the current recipe is insufficient to faithfully produce a
//! content-dependent view, this module reports which capabilities the page
//! wants. The envelope's `status` flips to `needs` and the listed
//! capabilities are surfaced to the caller. Two detectors feed one taxonomy
//! (`docs/design/needs.md`):
//!
//! - [`challenge`] and [`stood_for`] — a **transport** fact: the server
//!   declared the response a stand-in for the page, in a header of that
//!   response or by the redirect that led to it (§3; `needs: ["js"]` without `--js`,
//!   `needs: ["human"]` once the page's own script has run and not passed it —
//!   `docs/design/challenge.md`).
//! - [`detect`] — a **document** fact: the DOM under the recipe carries no
//!   renderable content (`needs: ["js"]`, the SPA-shell heuristic below).
//!
//! ## The signal: no rendered content behind static chrome
//!
//! A client-side-rendered app ships a scaffold — React's `<div id=root>`,
//! TodoMVC's empty `section.todoapp`, telegram's 49-empty-element sidebar
//! shell — that JavaScript later fills. Before that script runs (or if it
//! runs and renders nothing) the page's *content* is absent even though the
//! shell is dressed with static `<header>`/`<footer>`/`<nav>` boilerplate.
//! Those framing elements are **chrome**, not content, and how much empty
//! furniture the scaffold ships is noise: a lone mount `<div>` and a large
//! tree of empty boxes are the same fact — nothing renderable. (An earlier
//! guard also required "at most three elements", a proxy for "a mount
//! region" that read telegram's big-but-empty scaffold as a rendered page.)
//!
//! [`content_signals`] therefore walks the body with chrome ([`is_chrome`])
//! and never-rendered nodes
//! (`script`/`style`/`noscript`/`template`, and any subtree this recipe does
//! not render — [`not_rendered`]) set aside, collecting the two
//! ways a document can carry rendered content: **text** (a non-whitespace
//! text node) and **label** (an element with a non-empty `alt` or
//! `aria-label` — content a non-text view can express without text).
//! Starvation is view-sensitive (`docs/design/needs.md` §4): the `text` view
//! is starved without text; `ax`/`links`/`forms` are starved without text or
//! label. If scripts are present and the view is starved, the page
//! `needs: ["js"]`. The check re-runs on the post-settle DOM, so a `--js`
//! pass that leaves the app dead still trips it: the boundary moves, it
//! doesn't disappear. False `needs-js` is cheaper than false `ok`, so the
//! test errs toward flagging — the documented residual is a zero-text page
//! of labeled images, which keeps flagging the `text` view while `ax` reads
//! it honestly via labels.
//!
//! ## Non-rendered is not content (`bl-eeb4`)
//!
//! Shells ship fallback copy the user never sees — a `<div hidden>` holding
//! "Opens in a new tab", a CSS-hidden "could not load the required files"
//! panel. Counting that text as body content is the false-`ok` direction this
//! design rejects, so [`not_rendered`] drops those subtrees: with author CSS
//! in the recipe the cascade is the visibility oracle (it carries the UA
//! `[hidden] { display: none }` rule and the structural concealment below);
//! without it the document's own `hidden` attribute is the only visibility
//! fact there is.
//!
//! Concealment by a *parent* is the same class of fact and rides the same
//! oracle ([`crate::dom::Document::concealed`], `bl-74a6`): a closed
//! `<details>`'s disclosure body is copy no browser paints until someone
//! clicks, and frot never clicks.

use crate::css::Styles;
use crate::dom::{Document, NodeId, NodeKind};
use crate::envelope::{NeedsKind, View};
use crate::fetch::header_value;

/// Transport-declared deferral: the server itself marked the response as a
/// stand-in for the page (`docs/design/needs.md` §3). Three declarations are
/// recognized, none a body string-match:
///
/// - `Retry-After` on a **success** response (`status` below 400). RFC 9110
///   defines it for 503 and 3xx; on a success response it says "this body is
///   a placeholder, come back" — the shape of a bot-challenge interstitial
///   served at 200. From 400 up it is the header's ordinary meaning (a rate
///   limit, an outage) and declares nothing.
/// - `cf-mitigated: challenge`, Cloudflare's documented challenge marker —
///   **at any status**: Cloudflare serves its managed challenge at 403
///   (`bl-a7c5`), and a browser runs it whatever the code.
/// - `x-amzn-waf-action: challenge`, AWS WAF's documented marker — the same
///   declaration in a different vendor's spelling, measured on Amazon's 202
///   (`bl-7e34`); any status likewise.
///
/// Returns the **name of the declaring header** (lower-case, one of
/// `envelope::http::SURFACED`), which the envelope's `challenge.declared`
/// reports. The fourth declaration is not on the response at all — the
/// redirect that led to it ([`stood_for`], reported as [`LOCATION`]). What the caller (`run.rs`) does next is
/// `docs/design/challenge.md`: without `--js` the verdict is `needs:["js"]`;
/// with it the page's own script runs, and frot re-issues the navigation once
/// if that script changed the request.
pub fn challenge(status: Option<u16>, headers: &[(String, String)]) -> Option<&'static str> {
    let success = status.is_none_or(|code| code < 400);
    DECLARING
        .iter()
        .copied()
        .find(|name| declares_challenge(headers, name, success))
}

/// The declaring headers, in the order they are consulted.
const DECLARING: [&str; 3] = ["retry-after", "cf-mitigated", "x-amzn-waf-action"];

/// Whether `name` declares a challenge on this response: `retry-after` by its
/// presence on a `success` response, a vendor mitigation header by the literal
/// value `challenge` — both vendors reuse the header for other actions
/// (`block`, `count`), so only the challenge value declares a deferral.
fn declares_challenge(headers: &[(String, String)], name: &str, success: bool) -> bool {
    header_value(headers, name).is_some_and(|v| match name {
        "retry-after" => success,
        _ => v.trim().eq_ignore_ascii_case("challenge"),
    })
}

/// Views whose output materially depends on rendered body content.
fn view_depends_on_content(view: View) -> bool {
    matches!(view, View::Text | View::Ax | View::Links | View::Forms)
}

/// `styles` is the recipe's cascade when it has one (`--css`), else `None`;
/// it decides which subtrees render (see [`not_rendered`]).
pub fn detect(view: View, doc: &Document, styles: Option<&Styles>) -> Vec<NeedsKind> {
    if !view_depends_on_content(view) {
        return Vec::new();
    }
    let mut out = Vec::new();
    if needs_js(view, doc, styles) {
        out.push(NeedsKind::Js);
    }
    out
}

fn needs_js(view: View, doc: &Document, styles: Option<&Styles>) -> bool {
    let Some(body) = find_body(doc) else {
        return false;
    };
    has_scripts(doc) && starved(view, content_signals(doc, body, styles))
}

/// The two ways a body can carry rendered content (module docs).
struct Content {
    text: bool,
    label: bool,
}

/// Whether `view` finds nothing to render in the body's content signals:
/// `text` can only express text; the other content views can also express an
/// `alt`/`aria-label`. There is no element count — an empty scaffold is
/// starved no matter how large (`docs/design/needs.md` §4).
fn starved(view: View, c: Content) -> bool {
    match view {
        View::Text => !c.text,
        _ => !c.text && !c.label,
    }
}

/// Collect [`Content`] over the body with chrome and never-rendered subtrees
/// set aside. An empty `alt`/`aria-label` (the decorative-image marker) is no
/// label.
fn content_signals(doc: &Document, body: NodeId, styles: Option<&Styles>) -> Content {
    let mut c = Content {
        text: false,
        label: false,
    };
    collect(doc, body, styles, false, &mut c);
    c
}

/// Descend `id`, skipping non-content subtrees entirely. `sectioned` is the
/// only context the walk carries: whether an HTML sectioning ancestor
/// (`article`/`aside`/`main`/`nav`/`section`) scopes this node, which is what
/// decides a `<header>`/`<footer>` (see [`is_chrome`]).
fn collect(doc: &Document, id: NodeId, styles: Option<&Styles>, sectioned: bool, c: &mut Content) {
    if not_rendered(doc, id, styles) {
        return;
    }
    let entry = doc.node(id);
    match &entry.kind {
        NodeKind::Element(el) => {
            if is_non_content(&el.name, sectioned) {
                return;
            }
            c.label |= has_label(el);
            let sectioned = sectioned || is_sectioning(&el.name);
            for &kid in doc.flat_children(id).iter() {
                collect(doc, kid, styles, sectioned, c);
            }
        }
        NodeKind::Text(t) => c.text |= !t.trim().is_empty(),
        NodeKind::Comment(_)
        | NodeKind::Doctype(_)
        | NodeKind::Document
        | NodeKind::Fragment
        | NodeKind::Shadow(_) => {}
    }
}

/// A non-empty `alt` or `aria-label`: content a non-text view can express.
fn has_label(el: &crate::dom::Element) -> bool {
    ["alt", "aria-label"]
        .iter()
        .any(|a| el.attr(a).is_some_and(|v| !v.trim().is_empty()))
}

/// Chrome frames content without being content ([`is_chrome`]), and
/// `script`/`style` and friends never render. Neither their elements nor their
/// text count toward the body's rendered substance, so their whole subtree is
/// skipped. (The third skip — a node this recipe does not render at all — is
/// [`not_rendered`], hoisted above the element/text split because it answers
/// for both.)
fn is_non_content(name: &str, sectioned: bool) -> bool {
    matches!(name, "script" | "style" | "noscript" | "template") || is_chrome(name, sectioned)
}

/// Whether this element frames the page rather than carrying its content.
/// `nav`/`aside` always do. `header`/`footer` do only at page scope: HTML-AAM
/// maps them to the `banner`/`contentinfo` landmarks *unless* a sectioning
/// element scopes them, and a scoped one is that section's own heading or
/// byline — content. Without this the rule swallows a rendered app: TodoMVC's
/// live `<section id=root><header><h1>todos</h1>…` is an app that rendered,
/// not a masthead over a dead mount (`bl-eeb4`).
fn is_chrome(name: &str, sectioned: bool) -> bool {
    match name {
        "nav" | "aside" => true,
        "header" | "footer" => !sectioned,
        _ => false,
    }
}

/// HTML sectioning content — the ancestors that scope a `<header>`/`<footer>`
/// (see [`is_chrome`]).
fn is_sectioning(name: &str) -> bool {
    matches!(name, "article" | "aside" | "main" | "nav" | "section")
}

/// Whether the recipe renders this node at all — asked of text nodes as much
/// as elements, since a concealed box takes its raw text with it. Under `--css`
/// the cascade answers: it already folds the UA `[hidden] { display: none }`
/// rule ([`crate::dom::Element::hidden`]), the UA's structural concealment
/// ([`Document::concealed`]), author rules and inline `style=` into one
/// `display`. Without it there is no cascade, and the document's own two
/// visibility facts — the `hidden` attribute and a closed `<details>` —
/// are all there is.
///
/// The structural half asked here is the *paint* one
/// ([`Document::unpainted`], `bl-e79a`), which is wider than what the cascade
/// folds in: a `<canvas>`'s fallback content stays in the accessibility tree
/// but is painted nowhere, so counting it as body content would report a page
/// as fed when the `text` view emits nothing. Flagging it is also literally
/// right — a canvas has no content until a script draws one.
fn not_rendered(doc: &Document, id: NodeId, styles: Option<&Styles>) -> bool {
    doc.unpainted(id)
        || match styles {
            Some(s) => s.display_none(id),
            None => matches!(&doc.node(id).kind, NodeKind::Element(el) if el.hidden()),
        }
}

fn find_body(doc: &Document) -> Option<NodeId> {
    doc.find_by_tag("body").first().copied()
}

fn has_scripts(doc: &Document) -> bool {
    !doc.find_by_tag("script").is_empty()
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod hidden_tests;

#[cfg(test)]
mod challenge_tests;

mod standin;
pub use standin::{stood_for, LOCATION};
