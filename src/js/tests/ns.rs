//! Namespaces (js.md §22, `bl-5f05`): `ns/probe.js` run over `ns/page.html`
//! in frot, against Firefox 153.0esr's answers to the same probe
//! (`ns/firefox153.json`, the identity.md §3.19 rig, 2026-12-18).

use serde_json::Value;

use super::drive;
use crate::dom::NodeKind;

const PAGE: &str = include_str!("ns/page.html");
const PROBE: &str = include_str!("ns/probe.js");
const CAPTURE: &str = include_str!("ns/firefox153.json");

/// Keys frot still answers differently: the later steps of js.md §22.2 and
/// the residuals of §22.3. Each must differ, so a key that starts matching
/// leaves this list.
const OPEN: &[&str] = &[
    // Step 3, attributes.
    "attrCase",
    "attrNsBad",
    "attrSet",
    "attrSetNS",
    "attrSetNSHtml",
    "attrXlink",
    "outerSvg",
    "selAttr",
    "xmlAttr",
    "xmlPrefix",
    // Step 4, XML serialization.
    "serArgs",
    "serBad",
    "serCall",
    "serDoc",
    "serHtml",
    "serMk",
    "serNull",
    "serSvg",
    "serText",
    "serType",
    "serVoid",
    "serXlink",
    "svgDoc",
    "xhtml",
    "xmlDefault",
    "xmlHtmlEl",
    "xmlInner",
    "xmlInnerBad",
    // §22.3: one SVG interface, no SVGAnimatedString; the namespace lookups
    // and node-NS methods; a fragment's context is always an HTML element;
    // the error document has no `sourcetext`.
    "ifaceWin",
    "ifaces",
    "svgStyle",
    "members",
    "nodeNs",
    "innerOnSvg",
    "xmlBadKid",
];

#[test]
fn every_namespace_answer_matches_firefox_153() {
    let page = PAGE.replace(
        "</body>",
        &format!(
            "<script>var resolve=function(o){{document.documentElement\
             .setAttribute('data-out',JSON.stringify(o))}};\n(function(){{{PROBE}\n}})()</script></body>"
        ),
    );
    let (doc, _) = drive(&page);
    let html = doc.find_by_tag("html")[0];
    let NodeKind::Element(el) = &doc.node(html).kind else {
        unreachable!("html is an element")
    };
    let got: Value = serde_json::from_str(el.attr("data-out").unwrap()).unwrap();
    let want: Value = serde_json::from_str(CAPTURE).unwrap();
    let wrong: Vec<String> = want
        .as_object()
        .unwrap()
        .iter()
        .filter(|(k, v)| OPEN.contains(&k.as_str()) == (got[k.as_str()] == **v))
        .map(|(k, v)| format!("{k}:\n  got  {}\n  want {v}", got[k.as_str()]))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
