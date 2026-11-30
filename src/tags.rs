//! Shared tag classifications.
//!
//! Single source of truth for the set of block-level element names. Both the
//! `text` view's block-break logic (`views::text`, which reads it through
//! `css::Display::of`: the tag decides only where no cascade does) and the CSS
//! cascade's UA-implicit `display` step (`css::cascade`) read this set, so
//! the two can never drift. Do not change its membership without accounting for both
//! consumers: it drives `text` view line breaks *and* implicit `display`.
//!
//! It is not an *HTML* set: SVG and MathML elements carry a UA-implicit
//! `display` like any other, and the `text` view stopped skipping their
//! subtrees in `bl-c0a4`, so the block-level ones belong here beside the HTML
//! ones rather than in a second list that would drift from this one.

/// Block-level HTML tag names — the authoritative shared set (see module docs).
pub const BLOCK_TAGS: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "body",
    // `display: table-caption`: a block container on a line of its own.
    "caption",
    "center",
    "dd",
    // `<details>` computes `block`; its `<summary>` `list-item` inside it
    // and `block` anywhere else (Chrome 158, `bl-788d`) — block-level both.
    "details",
    "dialog",
    "dir",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hgroup",
    "hr",
    "html",
    // `<legend>` computes `block` inside a `<fieldset>` and outside one, so
    // `<legend>Off</legend><button>off</button>` is two tokens (`bl-bccf`).
    // With it came the other tags Chrome 158's UA sheet makes block-level
    // and this set had missed: `center`, `dir`, `hgroup`, `listing`, `menu`,
    // `plaintext`, `search`, `xmp`.
    "legend",
    "li",
    "listing",
    "main",
    "menu",
    "nav",
    "ol",
    "p",
    "plaintext",
    "pre",
    "search",
    "section",
    "summary",
    "table",
    "tr",
    "td",
    "th",
    "ul",
    "xmp",
    // The `<select>` subtree (`bl-66ed`). Chrome 139 computes `display: block`
    // for `<option>` and `<optgroup>` in every arrangement measured — a
    // collapsed `size=1` select, an open `size=4` listbox, a `multiple` one,
    // and an `<option>` sitting in a plain `<div>` with no select at all — so
    // this is the tag's own UA display, not a fact about its parent. It is
    // what separates adjacent options: `<option>a</option><option>b</option>`
    // is `a\nb` in `innerText`, never the invented token `ab`, while inline
    // markup *inside* one option stays on its line (`<option>a<b>B</b>c` is
    // one line `aBc`), which is why this is per-element and not per-text-node.
    // `<select>` itself is deliberately absent: it computes `inline-block`.
    "option",
    "optgroup",
    // Foreign content (`bl-c0a4`). Not an analogy from HTML: these are the
    // computed `display` values Chrome 139 reports for them, from the SVG and
    // MathML-core UA stylesheets. SVG `<text>` and `<foreignObject>` are
    // `block`; every MathML element that can carry text is `block math`. Their
    // inline counterparts are deliberately absent — `<svg>` itself, `<math>`
    // itself, SVG `<a>` and `<tspan>` all compute inline, and `<tspan>` is why
    // this is per-element rather than per-text-node: `<text>A<tspan>B</tspan>C`
    // is one line "ABC" in `innerText`, while two sibling `<text>`s are two.
    "text",
    "foreignobject",
    "mi",
    "mn",
    "mo",
    "ms",
    "mspace",
    "mtext",
    "mrow",
];

/// Whether `name` is a block-level tag per [`BLOCK_TAGS`].
pub fn is_block(name: &str) -> bool {
    BLOCK_TAGS.contains(&name)
}

/// Elements that are source or data rather than content: a browser gives them
/// no box and no accessibility node, and their text is never part of anything
/// said about the page. The one home of the set for the accessibility tree
/// and the accessible-name walk, which must agree on it (`bl-b124`: the tree
/// skipped a `<style>` in the body while the name walk read its CSS into the
/// name of the cell around it).
const SOURCE_TAGS: &[&str] = &["script", "style", "template", "noscript"];

/// Whether `name` is in [`SOURCE_TAGS`].
pub fn is_source(name: &str) -> bool {
    SOURCE_TAGS.contains(&name)
}

/// Tags whose children are **fallback content**: markup HTML defines as shown
/// only by a user agent that does not implement the element. frot implements
/// them all, so — like every browser — it renders the element's own replaced
/// box and paints none of what is inside it. Not a "no source yet" or "load
/// failed" state: a broken `<source>` yields an empty player, not the prose.
///
/// The pair's second field is the fact a single boolean could not carry
/// (`bl-e79a`): whether the **accessibility tree** still exposes that markup.
/// It does for `<canvas>` — HTML makes canvas fallback content the element's
/// accessible sub-tree, so a browser paints none of it and exposes all of it —
/// and it does not for the rest, whose subtree the UA replaces with its own
/// controls or a nested browsing context. Measured in Chrome 139 headless at
/// 1280×720 (`bl-e79a`): `<canvas>x</canvas>` yields zero client rects, no
/// `innerText`, and a live `StaticText "x"` in `Accessibility.getFullAXTree`;
/// `<video>`/`<audio>`/`<iframe>` yield zero rects, no `innerText`, and no AX
/// node at all.
///
/// This is a *content model* fact, not a CSS one, so unlike `[hidden]` it holds
/// in every recipe and needs no cascade to see. Its readers are therefore both
/// kinds: the recipe-independent subtree skip in `views::text`, and
/// [`crate::dom::Document::unpainted`] / [`crate::dom::Document::concealed`],
/// the two structural queries that route it into layout, the cascade, `bboxes`,
/// the needs walk, and — through [`crate::dom::Document::ax_children`], the one
/// accessor both AX walks descend through (`bl-0aaf`) — `--out ax`.
///
/// Not in this set, each on measured evidence rather than analogy (`bl-e79a`):
///
/// - **`<object>`** — Chrome paints its fallback exactly when the resource
///   does not become the element's box, which turns on the fetch result, the
///   sniffed MIME type, and plugin support: `data` that 404s, a `data` that
///   loads under an unsupported `type`, and a bare `<object>` with neither
///   attribute all paint the fallback and expose it; `data` that loads, and a
///   `type` with no `data`, paint and expose none of it. frot never fetches
///   `<object data>`, so it has no way to know which, and guessing an outcome
///   would be inventing state. Leaving the fallback rendered keeps the copy
///   that is actually in the document.
/// - **`<canvas>`** is here, but only for the paint half — see the field above.
/// - **`<picture>`** — not fallback at all. Its `<source>` children are void
///   configuration and its `<img>` *is* the rendered element; text sitting
///   directly inside a `<picture>` paints and is exposed exactly like text in a
///   `<span>` (measured), which is what frot already does.
///
/// `<meter>` and `<progress>` joined on measurement (Chrome 158, `bl-4991`):
/// `a<meter value=.5>half</meter>c<progress>p</progress>d` paints "acd", the
/// gauge standing where the fallback would.
const FALLBACK_TAGS: &[(&str, bool)] = &[
    ("video", false),
    ("audio", false),
    ("iframe", false),
    ("canvas", true),
    ("meter", false),
    ("progress", false),
];

/// `name`'s entry in [`FALLBACK_TAGS`] — `Some(exposed_to_ax)` for a
/// fallback-content element, `None` for every other tag.
fn fallback(name: &str) -> Option<bool> {
    FALLBACK_TAGS
        .iter()
        .find(|(tag, _)| *tag == name)
        .map(|&(_, ax)| ax)
}

/// SVG elements that are only ever referenced — a gradient, a clip path,
/// `<defs>`, `<symbol>` — and so have no box where they stand, nor does
/// anything inside them (Chrome 158, `bl-74cb`). Their text is still in
/// `innerText` and the accessibility tree, so this is layout's alone, not
/// `Document::unpainted`.
pub fn svg_referenced_only(name: &str) -> bool {
    const NAMES: &[&str] = &[
        "clippath",
        "defs",
        "filter",
        "lineargradient",
        "marker",
        "mask",
        "pattern",
        "radialgradient",
        "stop",
        "symbol",
    ];
    NAMES.contains(&name) || name.starts_with("fe")
}

/// Whether a UA paints `name`'s children at all — false for every
/// [`FALLBACK_TAGS`] element, true for any other tag (a void element simply has
/// no children to paint).
pub fn renders_children(name: &str) -> bool {
    fallback(name).is_none()
}

/// Whether the accessibility tree exposes `name`'s children — false only for a
/// fallback-content element whose subtree the UA replaces outright. `<canvas>`
/// is the one element that paints no child and exposes every one of them, so
/// this is *not* [`renders_children`] and the two must be asked separately.
pub fn exposes_children(name: &str) -> bool {
    fallback(name).unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::is_block;

    #[test]
    fn membership_covers_block_and_inline() {
        assert!(is_block("div"));
        assert!(is_block("li"));
        assert!(!is_block("span"));
    }

    /// The select subtree splits on the tag, not on the parent (`bl-66ed`):
    /// Chrome computes `block` for the two children in every select mode and
    /// in no select at all, and `inline-block` for `<select>` itself.
    #[test]
    fn the_select_subtree_is_block_below_the_select_and_not_at_it() {
        assert!(is_block("option"));
        assert!(is_block("optgroup"));
        assert!(!is_block("select"));
        assert!(!is_block("datalist"));
    }

    #[test]
    fn source_elements_are_the_four_and_no_other() {
        for name in ["script", "style", "template", "noscript"] {
            assert!(super::is_source(name), "{name}");
        }
        for name in ["div", "title", "datalist", "canvas"] {
            assert!(!super::is_source(name), "{name}");
        }
    }

    #[test]
    fn fallback_elements_paint_none_of_their_children() {
        for name in ["video", "audio", "iframe", "canvas"] {
            assert!(!super::renders_children(name), "{name}");
        }
        // `<object>` fallback turns on a load outcome frot never has, and a
        // `<picture>`'s children are not fallback at all (`bl-e79a`).
        for name in ["div", "picture", "object", "source", "img"] {
            assert!(super::renders_children(name), "{name}");
        }
    }

    #[test]
    fn only_canvas_still_exposes_its_unpainted_children() {
        assert!(super::exposes_children("canvas"));
        for name in ["video", "audio", "iframe"] {
            assert!(!super::exposes_children(name), "{name}");
        }
        for name in ["div", "picture", "object"] {
            assert!(super::exposes_children(name), "{name}");
        }
    }
}
