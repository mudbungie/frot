//! Namespaces (js.md §22, `bl-5f05`): `ns/probe.js` run over `ns/page.html`
//! in frot, against Firefox 153.0esr's answers to the same probe
//! (`ns/firefox153.json`, the identity.md §3.19 rig, 2026-12-18; re-taken
//! with the keys of `bl-67f4`, `bl-47e4` and `bl-8d7b`).

use super::firefox_misses;

const PAGE: &str = include_str!("ns/page.html");
const PROBE: &str = include_str!("ns/probe.js");
const CAPTURE: &str = include_str!("ns/firefox153.json");

/// Keys frot answers differently, declared residuals of js.md §22.3, with
/// what frot answers.
const DECLARED: [(&str, &str); 6] = [
    // §22.3: a parsed declaration comes before the other attributes.
    (
        "xdOrder",
        "xmlns:a|xmlns|a|http://www.w3.org/2000/xmlns/|urn:a ; xmlns||xmlns|http://www.w3.org/2000/xmlns/|urn:d ; \
         b||b||1 ; c||c||2 ; a:e|a|e|urn:a|3 || <r xmlns:a=\"urn:a\" xmlns=\"urn:d\" b=\"1\" c=\"2\" a:e=\"3\"/>",
    ),
    // §22.3: one SVG interface, no SVGAnimatedString; the error document has
    // no `sourcetext`.
    (
        "ifaceWin",
        "undefined,undefined,undefined,function,function,function,function",
    ),
    (
        "ifaces",
        "[object SVGElement],[object SVGElement],[object SVGElement],[object SVGElement],\
         [object SVGElement],[object SVGElement],[object SVGElement],[object SVGElement],\
         [object SVGElement]",
    ),
    (
        "svgStyle",
        "object,object,function,str,string,undefined,undefined",
    ),
    (
        "xmlBadKid",
        "THROW TypeError:cannot read property 'namespaceURI' of null",
    ),
    // §22.3: a renamed attribute moves to the end.
    ("snPos", "a/b/q:href"),
];

#[test]
fn every_namespace_answer_matches_firefox_153() {
    let wrong = firefox_misses(PAGE, PROBE, CAPTURE, &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
