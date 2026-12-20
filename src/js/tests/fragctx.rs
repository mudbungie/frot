//! The fragment parser's context (`bl-538f`): `fragctx/probe.js` over
//! `fragctx/page.html` in frot, against Firefox 153.0esr's answers to the same probe
//! (`fragctx/firefox153.json`, the identity.md §3.19 rig, 2026-11-24).

use super::firefox_misses;

#[test]
fn every_captured_fragment_matches_firefox_153() {
    let wrong = firefox_misses(
        include_str!("fragctx/page.html"),
        include_str!("fragctx/probe.js"),
        include_str!("fragctx/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
