//! A form's reset and submission (bl-435e): `formsubmit/probe.js` resets,
//! submits and request-submits forms with every kind of control and submitter;
//! `formsubmit/firefox153.json` is what Firefox 153.0esr answered (identity.md
//! §3.19 rig, over `formsubmit/page.html`). frot must answer every key the
//! same but `resetValues`: frot keeps no dirty value — setting an input's
//! `value` writes its attribute, a textarea's its text — so reset has none
//! to restore (js.md §15.6).
//! The capture is the oracle.

use super::{answers, misses};

const DECLARED: [(&str, &str); 1] = [("resetValues", "typed | typed | typed")];

#[test]
fn every_form_submission_answer_is_firefox_153s() {
    let (got, report) = answers(
        include_str!("formsubmit/page.html"),
        include_str!("formsubmit/probe.js"),
        "https://example.com/",
    );
    // `submitNoEvent`'s submit() is a navigation, refused and counted.
    assert_eq!(report.errors, 1);
    let wrong = misses(&got, include_str!("formsubmit/firefox153.json"), &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
