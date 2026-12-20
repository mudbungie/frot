//! getElementsByName (`bl-8946`): `byname/probe.js` run over `byname/page.html`
//! in frot, against Firefox 153.0esr's answers to the same probe
//! (`byname/firefox153.json`, the identity.md §3.19 rig, 2026-12-19). A name
//! is matched as written among HTML elements (`a"b`, `x\y`), never parsed as
//! a selector; `""` finds nothing.

use super::firefox_misses;

/// Keys frot answers differently, declared residuals, with what frot answers.
const DECLARED: [(&str, &str); 1] = [
    // A collection is a snapshot (bl-114d).
    ("live", "2>2"),
];

#[test]
fn a_name_is_matched_as_written_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("byname/page.html"),
        include_str!("byname/probe.js"),
        include_str!("byname/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
