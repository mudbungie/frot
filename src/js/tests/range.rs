//! Range (`bl-7b6b`, js.md §19): `range/probe.js` sets, collapses, selects
//! and stringifies ranges and parses markup with `createContextualFragment`;
//! `range/firefox153.json` is what Firefox 153.0esr answered (identity.md
//! §3.19 rig, over `range/page.html`). frot must answer every key the same
//! but the declared ones.

use super::{eval_answers, misses, sess};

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
    let got = eval_answers(&sess(PAGE), PROBE);
    let wrong = misses(&got, CAPTURE, &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
