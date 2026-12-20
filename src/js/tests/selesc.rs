//! CSS escapes in selector identifiers (`bl-03e4`): `selesc/probe.js` run over
//! `selesc/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`selesc/firefox153.json`, the identity.md §3.19 rig, 2026-12-19).
//! `.md\:flex` is the class `md:flex`, `.\31 a` the class `1a`, `.a\` the class
//! `a\u{fffd}`; `.1a` is no selector at all. `roundTrip` checks the inverse of
//! `CSS.escape`: `'.' + CSS.escape(c)` finds the class `c`.

use super::firefox_misses;

#[test]
fn an_escaped_identifier_is_decoded_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("selesc/page.html"),
        include_str!("selesc/probe.js"),
        include_str!("selesc/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The page's own sheet, under `--css`: every escaped rule applies, the order
/// Firefox 153.0esr computes for each element (`getComputedStyle(el).order`,
/// measured on the same page).
#[test]
fn an_escaped_stylesheet_rule_applies_as_in_firefox_153() {
    let doc = crate::dom::Document::parse(include_str!("selesc/page.html"));
    let style = crate::css::compute(&doc);
    let order = |t| style.order(doc.find_by_tag(t)[0]);
    let got: Vec<i32> = ["b", "i", "u", "s", "em", "kbd"].map(order).to_vec();
    assert_eq!(got, [4, 2, 3, 5, 6, 0]);
}
