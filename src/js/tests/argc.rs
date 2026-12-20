//! Lookups called with too few arguments (`bl-e7f7`): `argc/probe.js` run over
//! `argc/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`argc/firefox153.json`, the identity.md §3.19 rig, 2026-12-19).
//! `getElementById()` and its family throw `TypeError: <Interface>.<member>:
//! At least N argument(s) required, but only M passed`; an explicit
//! `undefined` is the string `"undefined"`.

use super::firefox_misses;

#[test]
fn a_lookup_short_of_arguments_throws_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("argc/page.html"),
        include_str!("argc/probe.js"),
        include_str!("argc/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
