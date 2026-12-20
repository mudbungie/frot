//! User Timing against the real binary (bl-95e5): `usertiming/probe.js` marks,
//! measures, clears and observes every way the interface allows;
//! `usertiming/firefox153.json` is what Firefox 153.0esr answered (identity.md
//! §3.19 rig, over `usertiming/page.html`). frot must answer every key the
//! same. The capture is the oracle.

use super::{answers, misses};

#[test]
fn every_user_timing_answer_is_firefox_153s() {
    let (got, report) = answers(
        include_str!("usertiming/page.html"),
        include_str!("usertiming/probe.js"),
        "https://example.com/",
    );
    assert_eq!(report.errors, 0);
    let wrong = misses(&got, include_str!("usertiming/firefox153.json"), &[]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
