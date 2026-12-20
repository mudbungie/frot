//! `Node.isEqualNode` (`bl-d5dc`): `equal/probe.js` run over `equal/page.html`
//! in frot, against Firefox 153.0esr's answers to the same probe
//! (`equal/firefox153.json`, the identity.md §3.19 rig, 2026-11-24).

use super::firefox_misses;

#[test]
fn every_captured_equality_matches_firefox_153() {
    let wrong = firefox_misses(
        include_str!("equal/page.html"),
        include_str!("equal/probe.js"),
        include_str!("equal/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
