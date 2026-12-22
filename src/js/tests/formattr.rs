//! HTMLFormElement's attributes (`bl-7202`): `formattr/probe.js` run over
//! `formattr/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`formattr/firefox153.json`, the identity.md §3.19 rig, 2026-12-21):
//! the prototype's own keys in order, each descriptor, and every reflected
//! attribute's getter and setter over a row of values.

use super::firefox_misses;

/// Keys frot answers differently, each a declared residual, with what frot
/// answers: a form is not iterable (`bl-3166`), so the prototype has no
/// `@@iterator`; and a token list is a new object at every read (`bl-2147`),
/// the `false` in `relList`.
const DECLARED: [(&str, &str); 3] = [
    (
        "names",
        "submit requestSubmit reset checkValidity reportValidity acceptCharset action \
         autocomplete enctype encoding method name noValidate target rel relList elements \
         length constructor @@toStringTag",
    ),
    ("desc.@@iterator", "null"),
    (
        "relList",
        "[object DOMTokenList]|false|0|3|\"noopener  x X\"|true|true|false|\"a b\"|2|\"a b c\"",
    ),
];

#[test]
fn every_form_attribute_reflects_as_firefox_153_does() {
    let wrong = firefox_misses(
        include_str!("formattr/page.html"),
        include_str!("formattr/probe.js"),
        include_str!("formattr/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
