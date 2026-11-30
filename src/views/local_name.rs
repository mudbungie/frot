//! An element's DOM `localName` as the views print it (`bl-74cb`). The arena
//! keeps every tag lowercased; the HTML parser's SVG tag-name adjustment keeps
//! SVG's camelCase names (`foreignObject`, `linearGradient`, `clipPath`), which
//! is what Chrome reports (bboxes, Chrome 158 `localName`). Only inside SVG
//! content: an HTML `<foreignobject>` stays lowercase.

use crate::css::foreign;
use crate::dom::{Document, Element, NodeId};

/// HTML's "adjust SVG tag name" table: lowercased name, then the name kept.
const ADJUSTED: &[&str] = &[
    "altGlyph",
    "altGlyphDef",
    "altGlyphItem",
    "animateColor",
    "animateMotion",
    "animateTransform",
    "clipPath",
    "feBlend",
    "feColorMatrix",
    "feComponentTransfer",
    "feComposite",
    "feConvolveMatrix",
    "feDiffuseLighting",
    "feDisplacementMap",
    "feDistantLight",
    "feDropShadow",
    "feFlood",
    "feFuncA",
    "feFuncB",
    "feFuncG",
    "feFuncR",
    "feGaussianBlur",
    "feImage",
    "feMerge",
    "feMergeNode",
    "feMorphology",
    "feOffset",
    "fePointLight",
    "feSpecularLighting",
    "feSpotLight",
    "feTile",
    "feTurbulence",
    "foreignObject",
    "glyphRef",
    "linearGradient",
    "radialGradient",
    "textPath",
];

/// `el`'s (at `id`) name as the DOM spells it.
pub fn local_name<'a>(doc: &Document, id: NodeId, el: &'a Element) -> &'a str {
    ADJUSTED
        .iter()
        .find(|n| n.eq_ignore_ascii_case(&el.name))
        .filter(|_| foreign(doc, id))
        .copied()
        .unwrap_or(el.name.as_str())
}
