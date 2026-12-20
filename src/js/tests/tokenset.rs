//! DOMTokenList as an ordered set (`bl-3e27`): `tokenset/probe.js` run over
//! `tokenset/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`tokenset/firefox153.json`, the identity.md §3.19 rig, 2026-12-19).
//! Duplicates are dropped (`class="a a b"` has length 2), every change writes
//! the set back (`remove('b')` on `a  a b` leaves `a`), and add, remove,
//! toggle and replace refuse an empty token (SyntaxError) or one holding
//! ASCII whitespace (InvalidCharacterError); contains does not.

use super::firefox_misses;

#[test]
fn a_token_list_is_an_ordered_set_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("tokenset/page.html"),
        include_str!("tokenset/probe.js"),
        include_str!("tokenset/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
