//! Selector end-of-input recovery (`bl-7f00`): `selrecover/probe.js` run over
//! `selrecover/page.html` in frot, against Firefox 153.0esr's answers to the
//! same probe (`selrecover/firefox153.json`, the identity.md §3.19 rig,
//! 2026-12-18). `a[b` is `a[b]`, `[x="` is `[x=""]`.

use super::firefox_misses;

/// Keys frot answers differently, declared residuals, with what frot answers.
const DECLARED: [(&str, &str); 5] = [
    // An operator with no value, and a dangling combinator, parse (bl-bf71).
    ("attrNoVal", "1"),
    ("combinator", "1"),
    // No escapes in an identifier (bl-03e4).
    (
        "escEnd",
        "THROW SyntaxError|Document.querySelectorAll: 'a\\' is not a valid selector",
    ),
    (
        "escEndAttr",
        "THROW SyntaxError|Document.querySelectorAll: '[x\\' is not a valid selector",
    ),
    // No end-of-input recovery in an @supports condition (bl-a7ec).
    ("supportsOpen", "false"),
];

#[test]
fn an_unclosed_selector_is_closed_at_its_end_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("selrecover/page.html"),
        include_str!("selrecover/probe.js"),
        include_str!("selrecover/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
