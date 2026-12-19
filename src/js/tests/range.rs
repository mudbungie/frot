//! Range (`bl-7b6b`, js.md §19): `range/probe.js` sets, collapses, selects
//! and stringifies ranges and parses markup with `createContextualFragment`;
//! `range/firefox153.json` is what Firefox 153.0esr answered (identity.md
//! §3.19 rig, over `range/page.html`). frot must answer every key the same
//! but the declared ones.

use serde_json::Value;

use super::sess;

const PROBE: &str = include_str!("range/probe.js");
const PAGE: &str = include_str!("range/page.html");
const CAPTURE: &str = include_str!("range/firefox153.json");

/// A range is not live (js.md §19): inserting before its boundary point does
/// not move it, and removing its node leaves it there. `StaticRange` is not
/// built.
const DECLARED: [(&str, &str); 3] = [
    ("live", "p,3,p,3,true,p"),
    ("liveRemove", "Q,0,Q,0,true,Q"),
    (
        "shape",
        "function|function|undefined|AbstractRange|0|length name prototype START_TO_START START_TO_END END_TO_END END_TO_START",
    ),
];

#[test]
fn every_range_answer_is_firefox_153s() {
    let got = sess(PAGE)
        .eval(&format!(
            "(function(){{var r;var resolve=function(o){{r=o}};{PROBE}\nreturn JSON.stringify(r)}})()"
        ))
        .unwrap();
    let got: Value = serde_json::from_str(&got).unwrap();
    let want: Value = serde_json::from_str(CAPTURE).unwrap();
    let want = want.as_object().unwrap();
    assert_eq!(want.len(), 32);
    let mut wrong = Vec::new();
    for (key, value) in want {
        match DECLARED.iter().find(|d| d.0 == key) {
            Some((_, frot)) => assert_eq!(got[key], *frot, "{key}"),
            None if &got[key] != value => {
                wrong.push(format!("{key}: got {} want {value}", got[key]))
            }
            None => {}
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
