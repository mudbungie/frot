//! `HTMLElement.hidden` (`bl-ee63`): `hidden/probe.js` run over
//! `hidden/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`hidden/firefox153.json`, the identity.md §3.19 rig, 2026-12-18).

use serde_json::Value;

use super::drive;
use crate::dom::NodeKind;

const PAGE: &str = include_str!("hidden/page.html");
const PROBE: &str = include_str!("hidden/probe.js");
const CAPTURE: &str = include_str!("hidden/firefox153.json");

/// Keys frot answers differently, declared residuals, with what frot
/// answers: a true `hidden` writes the attribute's name, as every boolean
/// reflection does (`bl-5e8c`); `hidden=until-found` is `display: none`, and
/// `contentVisibility` is not computed (`bl-e2a5`).
const DECLARED: [(&str, &str); 2] = [
    ("setTrue", r#"["hidden","hidden"]"#),
    (
        "layout",
        "a:none:undefined b:none:undefined d:none:undefined p:block:undefined",
    ),
];

#[test]
fn hidden_reflects_the_attribute_as_firefox_153_does() {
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
        .filter(|(k, v)| {
            let frot = DECLARED
                .iter()
                .find(|d| d.0 == k.as_str())
                .map(|d| Value::from(d.1));
            got[k.as_str()] != frot.unwrap_or_else(|| (*v).clone())
        })
        .map(|(k, v)| format!("{k}:\n  got  {}\n  want {v}", got[k.as_str()]))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
