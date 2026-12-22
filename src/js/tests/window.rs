//! The Window interface and named properties (`bl-226d`): `window/probe.js`
//! run over `window/page.html` in frot, against Firefox 153.0esr's answers
//! to the same probe (`window/firefox153.json`, the identity.md §3.19 rig, 2026-11-24).

use super::{answers, misses};

/// The key frot answers differently, a declared residual, with what frot
/// answers: the named properties object (js.md §25) refuses a definition in
/// quickjs's words.
const DECLARED: [(&str, &str); 1] = [("defPP", "TypeError:object is not extensible")];

#[test]
fn every_captured_window_answer_matches_firefox_153() {
    let (got, _) = answers(
        include_str!("window/page.html"),
        include_str!("window/probe.js"),
        "https://example.com/page.html",
    );
    let wrong = misses(&got, include_str!("window/firefox153.json"), &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
