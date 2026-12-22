//! `offsetParent`, and `offsetTop`/`offsetLeft` measured from it (`bl-a111`,
//! layout.md §6.1): `offsetparent/probe.js` run over `offsetparent/page.html`
//! in frot, against Firefox 153.0esr's answers to the same probe
//! (`offsetparent/firefox153.json`, the identity.md §3.19 rig, 2026-12-20).

//!
//! Declared, each a `layout.md` §6 non-goal and not this ball's: an inline
//! box's origin is the font's (Firefox: 1px down the line, 9.6px a glyph);
//! table cells do not sit side by side, and a block in a cell is flowed as
//! words; an absolutely positioned box stays in flow, so it is found at its
//! static position and pushes what follows it down. One is `offsetParent`'s
//! own (§6.1): an absolutely positioned child of `<html>` answers `null`
//! where Firefox falls back to `<body>`.

use super::firefox_misses;

#[test]
fn offset_parent_is_firefox_153s() {
    let wrong = firefox_misses(
        include_str!("offsetparent/page.html"),
        include_str!("offsetparent/probe.js"),
        include_str!("offsetparent/firefox153.json"),
        &[
            ("plainspan.at", "0,16"),
            ("nestb.at", "20,16"),
            ("irelkid.at", "0,16"),
            ("th.at", "20,0"),
            ("intdrel.at", "0,16"),
            ("abs.at", "2220,0"),
            ("fixed.at", "2240,0"),
            ("frelfixed.at", "2300,0"),
            ("ftransformfixed.at", "20,0"),
            ("htmlstatic.at", "2720,0"),
            ("htmlabsolute", "null"),
        ],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
