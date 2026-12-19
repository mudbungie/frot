//! A shown popover whose `popover` attribute changes state is hidden
//! (`bl-3cd1`): `popattr/probe.js` run over `popattr/page.html` in frot,
//! against Firefox 153.0esr's answers to the same probe
//! (`popattr/firefox153.json`, the identity.md §3.19 rig, 2026-12-18).

use serde_json::Value;

use super::drive;
use crate::dom::NodeKind;

const PAGE: &str = include_str!("popattr/page.html");
const PROBE: &str = include_str!("popattr/probe.js");
const CAPTURE: &str = include_str!("popattr/firefox153.json");

#[test]
fn a_popover_attribute_change_hides_and_gives_focus_back_as_firefox_153_does() {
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
    assert_eq!(got, want);
}
