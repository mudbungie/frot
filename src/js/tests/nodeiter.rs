//! NodeIterator (`bl-33df`): `nodeiter/probe.js` run over `nodeiter/page.html`
//! in frot, against Firefox 153.0esr's answers to the same probe
//! (`nodeiter/firefox153.json`, the identity.md §3.19 rig, 2026-11-24).

use super::firefox_misses;

#[test]
fn every_captured_iteration_matches_firefox_153() {
    let wrong = firefox_misses(
        include_str!("nodeiter/page.html"),
        include_str!("nodeiter/probe.js"),
        include_str!("nodeiter/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
