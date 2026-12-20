//! The UI events (`bl-ff46`): `uievent/probe.js` constructs, coerces, inits
//! and dispatches UIEvent, MouseEvent, PointerEvent, KeyboardEvent,
//! FocusEvent and InputEvent; `uievent/firefox153.json` is what Firefox
//! 153.0esr answered over `uievent/page.html` (identity.md §3.19 rig). frot
//! must answer every key identically. The capture is the oracle.

use super::{eval_answers, misses, sess};

const PROBE: &str = include_str!("uievent/probe.js");
const PAGE: &str = include_str!("uievent/page.html");
const CAPTURE: &str = include_str!("uievent/firefox153.json");

#[test]
fn every_captured_ui_event_answer_matches_firefox_153() {
    let got = eval_answers(&sess(PAGE), PROBE);
    let wrong = misses(&got, CAPTURE, &[]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// `offsetX/Y` are measured from the target's box: the capture's target sits
/// at the origin in both engines, so this places one where frot's own layout
/// puts it lower (layout.md §6 — no positioning or margins to agree on) and
/// holds the offset to that box. A pointer event keeps the fraction.
#[test]
fn an_offset_is_taken_from_the_targets_box() {
    let got = sess("<!DOCTYPE html><html><body><p>line</p><div id=d>x</div></body></html>")
        .eval(
            "(function(){var d=document.getElementById('d'),r=d.getBoundingClientRect(),\
             m=new MouseEvent('click',{clientX:30,clientY:70.5}),\
             p=new PointerEvent('click',{clientX:30.5,clientY:70.5});\
             d.dispatchEvent(m);d.dispatchEvent(p);\
             return [r.top>0,m.offsetX===30-r.left,m.offsetY===Math.floor(70-r.top),\
             p.offsetY===70.5-r.top].join()})()",
        )
        .unwrap();
    assert_eq!(got, "true,true,true,true");
}
