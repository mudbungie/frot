//! `@supports` end-of-input recovery (`bl-a7ec`): `supopen/probe.js` run over
//! `supopen/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`supopen/firefox153.json`, the identity.md §3.19 rig, 2026-12-19). A
//! string, `[` or `(` still open where `CSS.supports()`'s condition ends is
//! closed there, as a query's selector is (`selrecover`).

use super::firefox_misses;

#[test]
fn an_unclosed_supports_condition_is_closed_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("supopen/page.html"),
        include_str!("supopen/probe.js"),
        include_str!("supopen/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
