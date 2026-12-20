//! The window's everyday members (`bl-d8f7`): `winmembers/probe.js`
//! run over `winmembers/page.html` in frot, against Firefox 153.0esr's answers
//! to the same probe (`winmembers/firefox153.json`, the identity.md §3.19 rig, 2026-11-24).

use super::{answers, misses};

/// Keys frot answers differently, each a declared residual, with what frot
/// answers: a popup is blocked (the rig's Marionette session allows them, so
/// Firefox opened one); and Selection carries only the members an
/// always-empty selection can answer (no Range is built).
const DECLARED: [(&str, &str); 2] = [
    ("openNoGesture", "null"),
    (
        "selProto",
        "getRangeAt removeAllRanges empty containsNode toString anchorNode anchorOffset focusNode \
         focusOffset isCollapsed rangeCount type direction constructor",
    ),
];

#[test]
fn every_captured_window_member_answer_matches_firefox_153() {
    let (got, _) = answers(
        include_str!("winmembers/page.html"),
        include_str!("winmembers/probe.js"),
        "https://example.com/page.html",
    );
    let wrong = misses(&got, include_str!("winmembers/firefox153.json"), &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
