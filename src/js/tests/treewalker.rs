//! `TreeWalker` and `NodeFilter` against the real binary (`bl-b8c0`):
//! `treewalker/probe.js` walks one tree under seven filters and seven
//! `whatToShow` masks in every direction, then pokes the argument, filter-call
//! and receiver edges; `treewalker/firefox153.json` is what Firefox 153.0esr
//! answered (identity.md §3.19 rig, over `treewalker/page.html`). frot must
//! answer every key identically but the declared few below. The capture, not
//! this file, is the oracle.

use super::{eval_answers, misses, sess};

const PROBE: &str = include_str!("treewalker/probe.js");
const PAGE: &str = include_str!("treewalker/page.html");
const CAPTURE: &str = include_str!("treewalker/firefox153.json");

/// The key frot answers differently, a declared residual: the engine's own
/// wording for a Symbol (identity.md §11, "Engine error messages").
const DECLARED: [(&str, &str); 1] =
    [("retSym", "THROW TypeError: cannot convert symbol to number")];

#[test]
fn every_captured_walk_answers_as_firefox_153_does() {
    let got = eval_answers(&sess(PAGE), PROBE);
    let wrong = misses(&got, CAPTURE, &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
