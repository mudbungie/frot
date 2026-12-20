//! `hidden=until-found` (`bl-e2a5`): `untilfound/probe.js` run over
//! `untilfound/page.html` in frot, against Firefox 153.0esr's answers to the
//! same probe (`untilfound/firefox153.json`, the identity.md §3.19 rig,
//! 2026-12-19). The element keeps an empty box — full width, no height,
//! focusable — and its contents are skipped; a plain `hidden` element has no
//! box.

use super::firefox_misses;

/// Keys frot answers differently, declared residuals, with what frot answers.
/// Firefox still lays out skipped contents for a script that asks (each keeps
/// its `display` and its box) while painting none of it; frot treats them as a
/// closed `<details>` body, `display: none` with no box (dom/conceal.rs).
const DECLARED: [(&str, &str); 3] = [
    ("displayC", "none"),
    ("offsetC", "0,0"),
    ("rectC", "0,0,0,0"),
];

#[test]
fn until_found_keeps_an_empty_box_as_in_firefox_153() {
    let wrong = firefox_misses(
        include_str!("untilfound/page.html"),
        include_str!("untilfound/probe.js"),
        include_str!("untilfound/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
