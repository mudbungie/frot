//! Receiver checks (`bl-a1a1`): `brandck/probe.js` run over `brandck/page.html`
//! in frot, against Firefox 153.0esr's answers to the same probe
//! (`brandck/firefox153.json`, the identity.md §3.19 rig, 2026-11-24).

use serde_json::Value;

use super::drive;
use crate::dom::NodeKind;

const PAGE: &str = include_str!("brandck/page.html");
const PROBE: &str = include_str!("brandck/probe.js");
const CAPTURE: &str = include_str!("brandck/firefox153.json");
const SWEEP: &str = include_str!("brandck/sweep.js");
const SWEEP_CAPTURE: &str = include_str!("brandck/sweep153.json");

/// The key frot answers differently, a declared residual, with what frot
/// answers: the arena keeps no namespace, so a created SVG `g` is an HTML
/// element (identity.md §11, `bl-5f05`).
const DECLARED: [(&str, &str); 1] = [("htmlOnSvg", "0")];

/// What the sweep finds frot answering differently (js.md §20 "Not solved"):
/// `DOMException` is the engine's own class and `forEach` Array's, each with
/// the engine's message; the [LegacyLenientThis] handlers throw (`bl-0fc8`).
fn declared(key: &str) -> bool {
    let lenient = ["onmouseenter", "onmouseleave", "onreadystatechange"];
    let node = ["Document.", "HTMLElement.", "SVGElement."];
    key.starts_with("DOMException.get ")
        || key.ends_with("List.forEach")
        || node.iter().any(|i| key.starts_with(i)) && lenient.iter().any(|h| key.ends_with(h))
}

/// What `probe` hands `resolve`, run as a script at the end of the page.
fn answers(probe: &str) -> Value {
    let page = PAGE.replace(
        "</body>",
        &format!(
            "<script>var resolve=function(o){{document.documentElement\
             .setAttribute('data-out',JSON.stringify(o))}};\n(function(){{{probe}\n}})()</script></body>"
        ),
    );
    let (doc, _) = drive(&page);
    let html = doc.find_by_tag("html")[0];
    let NodeKind::Element(el) = &doc.node(html).kind else {
        unreachable!("html is an element")
    };
    serde_json::from_str(el.attr("data-out").unwrap()).unwrap()
}

#[test]
fn every_captured_receiver_check_matches_firefox_153() {
    let got = answers(PROBE);
    let want: Value = serde_json::from_str(CAPTURE).unwrap();
    let wrong: Vec<String> = want
        .as_object()
        .unwrap()
        .iter()
        .filter(|(k, v)| {
            let frot = DECLARED
                .iter()
                .find(|d| d.0 == k.as_str())
                .map(|d| Value::from(d.1));
            got[k.as_str()] != frot.unwrap_or_else(|| (*v).clone())
        })
        .map(|(k, v)| format!("{k}: got {} want {v}", got[k.as_str()]))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The whole surface: each member frot has, called on a plain object, answers
/// the receiver error unless Firefox 153.0esr's sweep says otherwise; and every
/// constructor frot leaves untagged — so unchecked — is one Firefox does too.
#[test]
fn every_member_answers_a_foreign_receiver_as_firefox_153_does() {
    let got = answers(SWEEP);
    let want: Value = serde_json::from_str(SWEEP_CAPTURE).unwrap();
    let keys = |v: &Value| -> Vec<String> {
        let list = v.as_array().unwrap().iter();
        list.map(|k| k.as_str().unwrap().to_string()).collect()
    };
    let wrong: Vec<String> = keys(&got["seen"])
        .into_iter()
        .filter(|k| declared(k) == (got["odd"][k] == want["odd"][k]))
        .collect();
    assert_eq!(wrong, [""; 0], "answers");
    let plain = keys(&want["plain"]);
    let untagged: Vec<String> = keys(&got["plain"])
        .into_iter()
        .filter(|k| !plain.contains(k))
        .collect();
    assert_eq!(untagged, [""; 0], "untagged");
}
