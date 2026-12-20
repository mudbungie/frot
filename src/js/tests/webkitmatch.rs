//! `Element.webkitMatchesSelector` and `mozMatchesSelector` (`bl-a8c9`):
//! `webkitmatch/probe.js` run over `webkitmatch/page.html` in frot, against
//! Firefox 153.0esr's answers to the same probe (`webkitmatch/firefox153.json`,
//! the identity.md §3.19 rig, 2026-12-19). Each is `matches` under its own
//! name: a distinct function, placed where Firefox lists it on
//! `Element.prototype`, naming itself in its errors.

use super::firefox_misses;

#[test]
fn webkit_matches_selector_is_firefox_153s() {
    let wrong = firefox_misses(
        include_str!("webkitmatch/page.html"),
        include_str!("webkitmatch/probe.js"),
        include_str!("webkitmatch/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
