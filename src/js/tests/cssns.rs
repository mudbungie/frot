//! The `CSS` namespace (`bl-07bb`): `cssns/probe.js` run over
//! `cssns/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`cssns/firefox153.json`, the identity.md §3.19 rig) — the object's
//! shape, `escape`, `supports` both ways, `registerProperty` and the
//! Highlight API. The capture, not this file, is the oracle.

use serde_json::Value;

use super::drive_at;
use crate::dom::NodeKind;

const PAGE: &str = include_str!("cssns/page.html");
const PROBE: &str = include_str!("cssns/probe.js");
const CAPTURE: &str = include_str!("cssns/firefox153.json");

/// Keys frot answers differently, each a declared residual (js.md §21),
/// with what frot answers: the engine's own wording for a bad `new`, call or
/// Symbol (identity.md §11, "Engine error messages"); a value that is not one
/// keyword, checked only for form; a functional pseudo's argument and a
/// namespace prefix, left to frot's selector parser; a registered property's
/// initial value, held to well-formedness rather than to its syntax.
const DECLARED: [(&str, &str); 16] = [
    ("new", "THROW TypeError: not a constructor"),
    ("call", "THROW TypeError: not a function"),
    ("new supports", "THROW TypeError: not a constructor"),
    ("new escape", "THROW TypeError: not a constructor"),
    ("new registerProperty", "THROW TypeError: not a constructor"),
    ("esc sym", SYM),
    ("s sym", SYM),
    ("s display:5", "true"),
    ("s margin:1px 2px 3px 4px 5px", "true"),
    ("s width:url(x)", "true"),
    ("s color:\"red\"", "true"),
    ("s color:red,", "true"),
    ("c selector(:nth-child(bogus))", "true"),
    ("c selector(*|a)", "false"),
    ("rp9", "undefined"),
    ("rp24", "undefined"),
];
const SYM: &str = "THROW TypeError: cannot convert symbol to string";

fn run() -> Value {
    let page = PAGE.replace(
        "</body>",
        &format!(
            "<script>var resolve=function(o){{document.documentElement\
             .setAttribute('data-out',JSON.stringify(o))}};\n(function(){{{PROBE}\n}})()</script></body>"
        ),
    );
    let (doc, _) = drive_at(&page, "http://127.0.0.1/page.html");
    let html = doc.find_by_tag("html")[0];
    let NodeKind::Element(el) = &doc.node(html).kind else {
        unreachable!("html is an element")
    };
    serde_json::from_str(el.attr("data-out").unwrap()).unwrap()
}

#[test]
fn every_captured_css_answer_matches_firefox_153() {
    let got = run();
    let want: Value = serde_json::from_str(CAPTURE).unwrap();
    assert_eq!(want.as_object().unwrap().len(), 357);
    let mut wrong = Vec::new();
    for (key, value) in want.as_object().unwrap() {
        match DECLARED.iter().find(|d| d.0 == key) {
            Some((_, frot)) => assert_eq!(got[key].to_string().trim_matches('"'), *frot, "{key}"),
            None if &got[key] != value => {
                wrong.push(format!("{key}: got {} want {value}", got[key]))
            }
            None => {}
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
