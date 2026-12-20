//! Class tokens (`bl-e039`): `clsws/probe.js` run over `clsws/page.html` in
//! frot, against Firefox 153.0esr's answers to the same probe
//! (`clsws/firefox153.json`, the identity.md §3.19 rig, 2026-12-19). A class
//! attribute splits on ASCII whitespace only — tab, LF, FF, CR, space — so a
//! no-break space, an em space or a vertical tab is part of a class, for
//! `getElementsByClassName`, a class selector, `~=` and `classList` alike.

use super::firefox_misses;

#[test]
fn a_class_attribute_splits_on_ascii_whitespace_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("clsws/page.html"),
        include_str!("clsws/probe.js"),
        include_str!("clsws/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The page's own sheet, under `--css`: `.p` and `.m` match nothing, since
/// `p&nbsp;q` and `m&emsp;n` are one class each — Firefox 153.0esr computes
/// `order` 0 for both.
#[test]
fn a_class_rule_sees_one_class_across_a_no_break_space_as_in_firefox_153() {
    let doc = crate::dom::Document::parse(include_str!("clsws/page.html"));
    let style = crate::css::compute(&doc);
    let order = |t| style.order(doc.find_by_tag(t)[0]);
    assert_eq!(["b", "i"].map(order), [0, 0]);
}
