//! `HTMLElement.hidden` (`bl-ee63`): `hidden/probe.js` run over
//! `hidden/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`hidden/firefox153.json`, the identity.md §3.19 rig, 2026-12-18).

use super::firefox_misses;

/// Keys frot answers differently, declared residuals, with what frot
/// answers: `contentVisibility` is not among the properties frot's
/// `getComputedStyle` computes (js.md §8).
const DECLARED: [(&str, &str); 1] = [(
    "layout",
    "a:none:undefined b:block:undefined d:none:undefined p:block:undefined",
)];

#[test]
fn hidden_reflects_the_attribute_as_firefox_153_does() {
    let wrong = firefox_misses(
        include_str!("hidden/page.html"),
        include_str!("hidden/probe.js"),
        include_str!("hidden/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
