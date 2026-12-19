//! An element's DOM `localName` in foreign content (`bl-74cb`, `bl-84d5`). The
//! arena keeps every tag lowercased; the HTML parser's SVG tag-name adjustment
//! keeps SVG's camelCase names (`foreignObject`, `linearGradient`, `clipPath`),
//! which is what Chrome and Firefox report (bboxes, `localName`, `tagName`).
//! Only inside SVG/MathML content: an HTML `<foreignobject>` stays lowercase.
//! The views print it, and the JS `localName`/`tagName`/`nodeName` read it.

use super::foreign;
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

/// `el`'s (at `id`) name as the DOM spells it when it is in foreign (SVG or
/// MathML) content; `None` for an HTML element, whose name is the arena's.
pub fn foreign_name<'a>(doc: &Document, id: NodeId, el: &'a Element) -> Option<&'a str> {
    foreign(doc, id).then(|| {
        ADJUSTED
            .iter()
            .find(|n| n.eq_ignore_ascii_case(&el.name))
            .copied()
            .unwrap_or(el.name.as_str())
    })
}
