//! Events across shadow boundaries against the real binary (js.md §15.7):
//! `composed/probe.js` dispatches composed and uncomposed, bubbling and
//! non-bubbling events from open, closed, nested and slotted positions and
//! logs every listener's phase, target and `composedPath()`;
//! `composed/firefox153.json` is what Firefox 153.0esr answered (identity.md
//! §3.19 rig, over `composed/page.html`). frot must answer every key the same.

use super::{eval_answers, misses, sess};

const PROBE: &str = include_str!("composed/probe.js");
const PAGE: &str = include_str!("composed/page.html");
const CAPTURE: &str = include_str!("composed/firefox153.json");

#[test]
fn every_composed_answer_is_firefox_153s() {
    let got = eval_answers(&sess(PAGE), PROBE);
    let wrong = misses(&got, CAPTURE, &[]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
