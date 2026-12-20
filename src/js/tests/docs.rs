//! Second documents against the real binary (js.md §17): `docs/probe.js`
//! makes documents every way a script can — `DOMParser` (HTML and XML),
//! `Document.parseHTMLUnsafe`, `DOMImplementation`, `new Document()`, a
//! document's clone, a template's contents — and moves nodes and custom
//! elements between them; `docs/firefox153.json` is what Firefox 153.0esr
//! answered (identity.md §3.19 rig, over `docs/page.html`). frot must answer
//! every key the same but those declared in js.md §17. The capture is the
//! oracle.

use super::{answers, misses};

/// Declared (js.md §22.3): SVG has one interface.
const DECLARED: [(&str, &str); 1] = [(
    "svgNames",
    "http://www.w3.org/2000/svg | [object SVGElement] | linearGradient | <svg \
     xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 2 2\"><linearGradient id=\"g\"/><path \
     d=\"M0\"/></svg>",
)];

#[test]
fn every_second_document_answer_is_firefox_153s() {
    let (got, report) = answers(
        include_str!("docs/page.html"),
        include_str!("docs/probe.js"),
        "https://example.com/",
    );
    assert_eq!(report.errors, 0);
    let wrong = misses(&got, include_str!("docs/firefox153.json"), &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
