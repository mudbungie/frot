//! Boolean reflections (`bl-5e8c`): `boolset/probe.js` run over
//! `boolset/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`boolset/firefox153.json`, the identity.md §3.19 rig, 2026-12-19). A
//! truthy set writes the attribute empty — `disabled=""`, never
//! `disabled="disabled"` — and over a value it rewrites it empty.

use super::firefox_misses;

#[test]
fn a_boolean_reflection_set_true_writes_the_empty_string_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("boolset/page.html"),
        include_str!("boolset/probe.js"),
        include_str!("boolset/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
