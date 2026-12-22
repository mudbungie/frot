//! Named properties (`bl-de60`, js.md §25): `named/probe.js` and
//! `namedorder/probe.js` run over their pages in frot, against Firefox
//! 153.0esr's answers to the same probes (identity.md §3.19 rig, 2026-12-19).

use super::firefox_misses;

/// Keys frot answers differently, each a declared residual (js.md §25.2),
/// with what frot answers.
const DECLARED: [(&str, &str); 9] = [
    // A collection is a new object per read (js.md §3).
    (
        "docDup",
        "HTMLCollection,2,HTMLCollection,2,HTMLImageElement,false",
    ),
    (
        "formDup",
        "RadioNodeList,2,RadioNodeList,2,b,HTMLInputElement,false",
    ),
    // A document's name does not shadow a Document member.
    ("docOverride", "function,Function,object,function"),
    // Enumeration lists no named or indexed property, and each reports
    // non-enumerable.
    ("docEnum", "true,false,vc,vc,location,location,false,true"),
    ("formEnum", "true,false,true,false,vc,vc,vc,,,false,false"),
    // defineProperty, and assignment on the window's named properties object
    // in strict code, are the ordinary ones.
    ("docDefine", "9,object"),
    ("winSetStrict", "set"),
    // No past names.
    ("formPast", "true,false,true,undefined"),
    // Not named access: a form is not iterable here (bl-de60 filed it).
    ("docSymbol", "undefined,undefined,undefined"),
];

#[test]
fn every_captured_named_answer_matches_firefox_153() {
    let wrong = firefox_misses(
        include_str!("named/page.html"),
        include_str!("named/probe.js"),
        include_str!("named/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_captured_precedence_answer_matches_firefox_153() {
    let wrong = firefox_misses(
        include_str!("namedorder/page.html"),
        include_str!("namedorder/probe.js"),
        include_str!("namedorder/firefox153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
