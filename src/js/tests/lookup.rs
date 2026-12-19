//! getElementById and getElementsByClassName (`bl-6daa`): `lookup/probe.js`
//! run over `lookup/page.html` in frot, against Firefox 153.0esr's answers to
//! the same probe (`lookup/firefox153.json`, the identity.md §3.19 rig,
//! 2026-12-18). An id or a class with selector syntax in it (`x.y`, `a:b`,
//! `#r`) is matched as written.

use super::firefox_misses;

/// Keys frot answers differently, declared residuals, with what frot answers.
const DECLARED: [(&str, &str); 5] = [
    // No argument is `undefined`, looked up as a string (bl-e7f7).
    ("idNone", "null"),
    ("clsNone", "0:"),
    // A class attribute is split on Unicode whitespace, so U+00A0 separates
    // two classes (bl-e039).
    ("clsNbsp", "1:b#"),
    ("qsNbsp", "1:b#"),
    // A collection is a snapshot (bl-114d).
    ("clsLive", "0>0"),
];

#[test]
fn ids_and_classes_are_matched_as_written_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("lookup/page.html"),
        include_str!("lookup/probe.js"),
        include_str!("lookup/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
