//! Focus events (`bl-25e4`, js.md §15.11): `focusev/probe.js` moves focus
//! between inputs, into, inside and out of a shadow tree and into a host
//! that delegates it, logging every focus event a listener at the document,
//! the window, each input and the shadow root hears, then dispatches a
//! page's own `MouseEvent`s across the shadow boundary;
//! `focusev/firefox153.json` is what Firefox 153.0esr answered (identity.md
//! §3.19 rig, over `focusev/page.html`). frot must answer every key the same.

use serde_json::Value;

use super::sess;

const PROBE: &str = include_str!("focusev/probe.js");
const PAGE: &str = include_str!("focusev/page.html");
const CAPTURE: &str = include_str!("focusev/firefox153.json");

#[test]
fn every_focus_event_answer_is_firefox_153s() {
    let got = sess(PAGE)
        .eval(&format!(
            "(function(){{var r;var resolve=function(o){{r=o}};{PROBE}\nreturn JSON.stringify(r)}})()"
        ))
        .unwrap();
    let got: Value = serde_json::from_str(&got).unwrap();
    let want: Value = serde_json::from_str(CAPTURE).unwrap();
    let want = want.as_object().unwrap();
    assert_eq!(want.len(), 12);
    let wrong: Vec<String> = want
        .iter()
        .filter(|(k, v)| got[k.as_str()] != **v)
        .map(|(k, v)| format!("{k}:\n got {}\nwant {v}", got[k.as_str()]))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
