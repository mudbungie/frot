//! `slotchange` against the real binary (js.md §15.8): `slotchange/probe.js`
//! changes slot assignment every way a tree can — inserting, removing and
//! renaming slottables and slots, fallback edits, nested and detached hosts —
//! and logs each `slotchange` a task later; `slotchange/firefox153.json` is
//! what Firefox 153.0esr answered (identity.md §3.19 rig, over
//! `slotchange/page.html`). frot must answer every key the same.

use super::{answers, misses};

#[test]
fn every_slotchange_answer_is_firefox_153s() {
    let (got, report) = answers(
        include_str!("slotchange/page.html"),
        include_str!("slotchange/probe.js"),
        "https://example.com/",
    );
    assert_eq!(report.errors, 0);
    let wrong = misses(&got, include_str!("slotchange/firefox153.json"), &[]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
