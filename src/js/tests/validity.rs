//! Constraint validation (`bl-27b2`, js.md §29): `validity/flags.js` (each
//! control's flags, candidacy, message, `checkValidity` and `:invalid`),
//! `validity/message.js` (Firefox's messages and the flags at the edges) and
//! `validity/api.js` (the members' shapes, the `invalid` event, reports,
//! forms, `showPicker`, `autocomplete`, `autofocus`) over
//! `validity/page.html` in frot, against Firefox 153.0esr's answers
//! (`flags153.json`, `message153.json`, `api153.json`; the identity.md §3.19
//! rig, 2026-12-24).

use super::firefox_misses;

/// Keys frot answers differently, each a declared residual, with what frot
/// answers. Focus goes to a control that is not rendered (`display:none`):
/// frot's focus rule reads no style (`css/focus.rs` `focusable`). frot keeps
/// no dirty value, so setting a textarea's `value` sets its text, and its
/// default value with it (Firefox leaves both).
const DECLARED: [(&str, &str); 3] = [
    ("report.hidden", "false|x"),
    ("focus.first.hidden", "a|b|false|active=a"),
    ("ta.value", "b|b|b|true"),
];

#[test]
fn each_control_validates_as_firefox_153_does() {
    let wrong = firefox_misses(
        include_str!("validity/page.html"),
        include_str!("validity/flags.js"),
        include_str!("validity/flags153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn validation_messages_are_firefox_153s() {
    let wrong = firefox_misses(
        include_str!("validity/page.html"),
        include_str!("validity/message.js"),
        include_str!("validity/message153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_validation_surface_answers_as_firefox_153_does() {
    let wrong = firefox_misses(
        include_str!("validity/page.html"),
        include_str!("validity/api.js"),
        include_str!("validity/api153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
