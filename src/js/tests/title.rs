//! `document.title` and `document.referrer` (`bl-dc63`) against the real
//! binary: `title/probe.js` reads, writes and removes titles — two of them,
//! none, one in the body, one inside SVG, no head, an iframe's — and reads the
//! referrer of a typed navigation; `title/firefox153.json` is what Firefox
//! 153.0esr answered (identity.md §3.19 rig, over `title/page.html`). frot must
//! answer every key identically.

use super::{eval_answers, misses, sess};

const PROBE: &str = include_str!("title/probe.js");
const PAGE: &str = include_str!("title/page.html");
const CAPTURE: &str = include_str!("title/firefox153.json");

#[test]
fn every_captured_title_answers_as_firefox_153_does() {
    let got = eval_answers(&sess(PAGE), PROBE);
    let wrong = misses(&got, CAPTURE, &[]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
