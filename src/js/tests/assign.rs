//! Manual slot assignment against the real binary (js.md §15.9):
//! `assign/probe.js` assigns nodes to slots of a manual-assignment root —
//! out of order, stolen, duplicated, not the host's, moved in and out, with
//! the slot itself moved — and reads `assignedNodes()`, `assignedSlot` and
//! the `slotchange`s a task later; `assign/firefox153.json` is what Firefox
//! 153.0esr answered (identity.md §3.19 rig, over `assign/page.html`). frot
//! must answer every key the same.

use super::{answers, misses};

#[test]
fn every_assign_answer_is_firefox_153s() {
    let (got, report) = answers(
        include_str!("assign/page.html"),
        include_str!("assign/probe.js"),
        "https://example.com/",
    );
    assert_eq!(report.errors, 0);
    let wrong = misses(&got, include_str!("assign/firefox153.json"), &[]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
