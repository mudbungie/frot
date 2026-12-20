//! `setHTMLUnsafe` against the real binary (js.md §15.10): `sethtml/probe.js`
//! parses markup with declarative shadow roots into elements, a shadow root
//! and a template, beside `innerHTML`'s refusal of them;
//! `sethtml/firefox153.json` is what Firefox 153.0esr answered (identity.md
//! §3.19 rig, over `sethtml/page.html`). frot must answer every key the same
//! but one, declared in js.md §15.10: frot upgrades a defined element
//! `setHTMLUnsafe` makes at once, as `innerHTML` does (`custom`). The capture
//! is the oracle.

use super::{eval_answers, misses, sess};

const PROBE: &str = include_str!("sethtml/probe.js");
const PAGE: &str = include_str!("sethtml/page.html");
const CAPTURE: &str = include_str!("sethtml/firefox153.json");

const DECLARED: [(&str, &str); 1] = [("custom", "ctor:1:true,conn true")];

#[test]
fn every_set_html_answer_is_firefox_153s() {
    let got = eval_answers(&sess(PAGE), PROBE);
    let wrong = misses(&got, CAPTURE, &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
