//! The `CSS` namespace (`bl-07bb`): `cssns/probe.js` run over
//! `cssns/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`cssns/firefox153.json`, the identity.md §3.19 rig) — the object's
//! shape, `escape`, `supports` both ways, `registerProperty` and the
//! Highlight API. The capture, not this file, is the oracle.

use super::{answers, misses};

/// Keys frot answers differently, each a declared residual (js.md §21),
/// with what frot answers: the engine's own wording for a bad `new`, call or
/// Symbol (identity.md §11, "Engine error messages"); a value that is not one
/// keyword, checked only for form; a functional pseudo's argument and a
/// namespace prefix, left to frot's selector parser; a registered property's
/// initial value, held to well-formedness rather than to its syntax.
const DECLARED: [(&str, &str); 16] = [
    ("new", "THROW TypeError: not a constructor"),
    ("call", "THROW TypeError: not a function"),
    ("new supports", "THROW TypeError: not a constructor"),
    ("new escape", "THROW TypeError: not a constructor"),
    ("new registerProperty", "THROW TypeError: not a constructor"),
    ("esc sym", SYM),
    ("s sym", SYM),
    ("s display:5", "true"),
    ("s margin:1px 2px 3px 4px 5px", "true"),
    ("s width:url(x)", "true"),
    ("s color:\"red\"", "true"),
    ("s color:red,", "true"),
    ("c selector(:nth-child(bogus))", "true"),
    ("c selector(*|a)", "false"),
    ("rp9", "undefined"),
    ("rp24", "undefined"),
];
const SYM: &str = "THROW TypeError: cannot convert symbol to string";

#[test]
fn every_captured_css_answer_matches_firefox_153() {
    let (got, _) = answers(
        include_str!("cssns/page.html"),
        include_str!("cssns/probe.js"),
        "http://127.0.0.1/page.html",
    );
    let wrong = misses(&got, include_str!("cssns/firefox153.json"), &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
