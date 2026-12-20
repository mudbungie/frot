//! Selectors Firefox refuses (`bl-bf71`): `selbad/probe.js` run over
//! `selbad/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`selbad/firefox153.json`, the identity.md §3.19 rig, 2026-12-19). An
//! attribute operator with no value (`[x=]`) and a leading, trailing or doubled
//! combinator (`> i`, `div >`, `a + ~ i`) are no selectors; `:has(> i)` leads
//! with one by right.

use super::firefox_misses;

/// Keys frot answers differently, declared residuals, with what frot answers.
const DECLARED: [(&str, &str); 2] = [
    // `:is()` drops an invalid argument in Firefox; frot voids the whole
    // pseudo-class, so the query throws (css.md, `:is()` limits; bl-cc4e).
    (
        "isLead",
        "THROW SyntaxError|Document.querySelectorAll: ':is(> i)' is not a valid selector",
    ),
    (
        "isTrail",
        "THROW SyntaxError|Document.querySelectorAll: ':is(div >)' is not a valid selector",
    ),
];

#[test]
fn an_invalid_selector_is_refused_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("selbad/page.html"),
        include_str!("selbad/probe.js"),
        include_str!("selbad/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The page's own sheet, under `--css`: every rule holds an invalid selector,
/// so none applies — Firefox 153.0esr computes `order` 0 for each element.
#[test]
fn a_rule_with_an_invalid_selector_is_dropped_as_in_firefox_153() {
    let doc = crate::dom::Document::parse(include_str!("selbad/page.html"));
    let style = crate::css::compute(&doc);
    let order = |t| style.order(doc.find_by_tag(t)[0]);
    let got: Vec<i32> = ["div", "a", "i", "b"].map(order).to_vec();
    assert_eq!(got, [0; 4]);
}
