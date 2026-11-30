//! Second documents against the real binary (js.md §17): `docs/probe.js`
//! makes documents every way a script can — `DOMParser` (HTML and XML),
//! `Document.parseHTMLUnsafe`, `DOMImplementation`, `new Document()`, a
//! document's clone, a template's contents — and moves nodes and custom
//! elements between them; `docs/firefox153.json` is what Firefox 153.0esr
//! answered (identity.md §3.19 rig, over `docs/page.html`). frot must answer
//! every key the same but those declared in js.md §17. The capture is the
//! oracle.

use serde_json::Value;

use super::drive;

const PROBE: &str = include_str!("docs/probe.js");
const PAGE: &str = include_str!("docs/page.html");
const CAPTURE: &str = include_str!("docs/firefox153.json");

/// The arena keeps lower-cased local names and no namespace (js.md §17,
/// "What this does not solve"): an XML document's names lose their case, an
/// element has no `namespaceURI`, its interface follows its tag alone, and
/// markup serializes as HTML.
const DECLARED: [(&str, &str); 6] = [
    (
        "xmlNames",
        "kid | kid |  | <root><kid>t</kid><b></b></root>",
    ),
    ("xmlBadNs", "undefined"),
    (
        "svgNames",
        " | [object SVGElement] | lineargradient | <svg viewbox=\"0 0 2 2\"><lineargradient \
         id=\"g\"></lineargradient><path d=\"M0\"></path></svg>",
    ),
    (
        "createDocNames",
        "div | div | [object HTMLDivElement] | [object HTMLUnknownElement]",
    ),
    (
        "createDocNsNames",
        "undefined,[object HTMLHtmlElement] ; undefined,[object HTMLHtmlElement] ; \
         undefined,[object HTMLHtmlElement]",
    ),
    ("newDocNames", "div"),
];

#[test]
fn every_second_document_answer_is_firefox_153s() {
    let page = PAGE.replace(
        "</body>",
        &format!(
            "<script>var resolve=function(o){{document.documentElement\
             .setAttribute('data-out',JSON.stringify(o))}};\n{PROBE}</script></body>"
        ),
    );
    let (doc, report) = drive(&page);
    assert_eq!(report.errors, 0);
    let html = doc.find_by_tag("html")[0];
    let out = doc.element(html).unwrap().attr("data-out").unwrap();
    let got: Value = serde_json::from_str(out).unwrap();
    let want: Value = serde_json::from_str(CAPTURE).unwrap();
    let want = want.as_object().unwrap();
    assert_eq!(want.len(), 63);
    let wrong: Vec<String> = want
        .iter()
        .filter_map(|(k, v)| {
            let declared = DECLARED.iter().find(|d| d.0 == k).map(|d| Value::from(d.1));
            let v = declared.unwrap_or_else(|| v.clone());
            (got[k.as_str()] != v).then(|| format!("{k}:\n got {}\nwant {v}", got[k.as_str()]))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
