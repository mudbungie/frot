//! Messaging (`bl-0af7`) against the real binary: `message/probe.js` posts to
//! its own window (every targetOrigin form), through MessageChannels (queued
//! before `start`, closed, transferred), across BroadcastChannels, and between
//! a window and its iframe, logging each delivery in order;
//! `message/firefox153.json` is what Firefox 153.0esr answered (identity.md
//! §3.19 rig, over `message/page.html`). frot must answer every key
//! identically, with the page's origin read as the test's, but one declared
//! residual in the log: the `source` of a post made by frame code its parent
//! ran synchronously (`FW.eval`) is the parent — the entry window, not the
//! caller's realm (js.md §3, "Messaging").

use super::{answers, misses};

const PROBE: &str = include_str!("message/probe.js");
const PAGE: &str = include_str!("message/page.html");
const CAPTURE: &str = include_str!("message/firefox153.json");

#[test]
fn every_captured_message_answers_as_firefox_153_does() {
    let (got, report) = answers(PAGE, PROBE, "https://example.com/");
    assert_eq!(report.errors, 0);
    let capture = CAPTURE
        .replace("http://127.0.0.1:8947", "https://example.com")
        .replace(".com|frame|", ".com|win|");
    let wrong = misses(&got, &capture, &[]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
