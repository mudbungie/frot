//! DOMParser's XML error document (`bl-6103`): `xmlerr/probe.js` run over
//! `xmlerr/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`xmlerr/firefox153.json`, the identity.md §3.19 rig, 2026-12-19).
//! The structure is Firefox's: `parsererror dir=ltr` in its namespace, a text,
//! then a `sourcetext` element, for every XML type and every error.

use super::firefox_misses;

/// Keys frot answers differently, declared (js.md §22.3, Mark's ruling of
/// 2026-12-19): frot's XML parser gives neither expat's message nor a
/// position, so the text names no cause, line or column, and `sourcetext`
/// holds no source line and caret.
const DECLARED: [(&str, &str); 4] = [
    ("text", "XML Parsing Error: not well-formed\nLocation: U"),
    ("source", ""),
    ("sourceKids", "0 0"),
    // frot's XML parser takes `b=c/` as a value: not an error (bl-69c6,
    // left as is by Mark's ruling of 2026-12-21; js.md §22.3).
    ("shapeDecl", "1 | a |  | b=c/ | "),
];

#[test]
fn the_xml_error_document_has_firefox_153s_structure() {
    let wrong = firefox_misses(
        include_str!("xmlerr/page.html"),
        include_str!("xmlerr/probe.js"),
        include_str!("xmlerr/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
