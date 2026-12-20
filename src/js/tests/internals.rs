//! ElementInternals against the real binary (js.md §15.6):
//! `internals/probe.js` attaches internals to form-associated and plain custom
//! elements, logs their form reactions, sets validity, states and ARIA
//! defaults; `internals/firefox153.json` is what Firefox 153.0esr answered
//! (identity.md §3.19 rig, over `internals/page.html`). frot must answer every
//! key the same. The capture, not this file, is the oracle.

use super::{eval_answers, misses, sess};

const PROBE: &str = include_str!("internals/probe.js");
const PAGE: &str = include_str!("internals/page.html");
const CAPTURE: &str = include_str!("internals/firefox153.json");

#[test]
fn every_internals_answer_is_firefox_153s() {
    let got = eval_answers(&sess(PAGE), PROBE);
    let wrong = misses(&got, CAPTURE, &[]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
