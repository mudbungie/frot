//! Forms and the document's address (`bl-09c8`): `form/probe.js` run over
//! `form/page.html` in frot, against Firefox 153.0esr's answers to the same
//! probe (`form/firefox153.json`, the identity.md §3.19 rig, 2026-11-24).

use super::{answers, misses};

/// Keys frot answers differently, each a declared residual, with what frot
/// answers: a collection is a snapshot, so `document.forms`, `images`, `links`
/// and `elements` are a new object per read and `forms` does not grow (js.md
/// §3, "DOM collections"); named access on a form and the document is not built
/// (`bl-de60`), nor on the window (`bl-226d`).
const DECLARED: [(&str, &str); 8] = [
    (
        "elements",
        "8|[object HTMLFormControlsCollection]|qq/fs/s/ta/b/o/ob/os|false|8",
    ),
    ("forms", "4|[object HTMLCollection]|false|f|f|g"),
    ("formsLive", "4>4"),
    ("imagesSame", "false"),
    ("linksSame", "false"),
    (
        "formNamed",
        "undefined|undefined|undefined|undefined|undefined",
    ),
    ("docNamed", "undefined|undefined|undefined|undefined"),
    (
        "winNamed",
        "undefined|undefined|undefined|undefined|undefined|undefined",
    ),
];

#[test]
fn every_captured_form_answer_matches_firefox_153() {
    let (got, _) = answers(
        include_str!("form/page.html"),
        include_str!("form/probe.js"),
        "https://example.com/page.html",
    );
    let wrong = misses(&got, include_str!("form/firefox153.json"), &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
