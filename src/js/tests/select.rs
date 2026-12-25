//! `<select>`, `<option>`, `<optgroup>` and HTMLOptionsCollection (`bl-425a`):
//! `select/probe.js` (the interfaces' shapes and every member's behaviour)
//! and `select/state.js` (selectedness through a run of script writes, and
//! which descendants are listed) over `select/page.html` in frot, against
//! Firefox 153.0esr's answers (`select/firefox153.json`, `state153.json`;
//! the identity.md §3.19 rig, 2026-12-24).

use super::firefox_misses;

/// Keys frot answers differently, each a declared residual, with what frot
/// answers. The constraint validation members (`checkValidity`,
/// `reportValidity`, `setCustomValidity`, `willValidate`, `validity`,
/// `validationMessage`), `showPicker`, `autocomplete` and
/// `HTMLElement.autofocus` are not built on any control (`bl-27b2`). An
/// options collection's indices are answered at the read, so they are not
/// own enumerable keys, and assigning to one does nothing (Firefox puts the
/// option there); `selectedOptions` is a snapshot, a new one at each read
/// (`bl-114d`).
const DECLARED: [(&str, &str); 13] = [
    (
        "sel.names",
        "item namedItem add remove disabled form multiple name required size type options length \
         selectedOptions selectedIndex value labels constructor @@iterator @@toStringTag",
    ),
    ("sel.desc.checkValidity", "null"),
    ("sel.desc.reportValidity", "null"),
    ("sel.desc.setCustomValidity", "null"),
    ("sel.desc.showPicker", "null"),
    ("sel.desc.autocomplete", "null"),
    ("sel.desc.willValidate", "null"),
    ("sel.desc.validity", "null"),
    ("sel.desc.validationMessage", "null"),
    (
        "options",
        "[object HTMLOptionsCollection]|3|3|true|a,b,c|<option#b>|<option#c>|null|<option#b>|null|\
         <option#a>|<option#c>|<option#a>|undef|true|",
    ),
    ("indexset", "a,b,c a,b,c 3 a,b,c a,b,c"),
    ("selectedOptions", "[object HTMLCollection]|0|false|0||a,c"),
    (
        "select.attrs",
        "|false|undef|\"\"|false||0|[object NodeList]|undef|",
    ),
];

#[test]
fn select_and_option_answer_as_firefox_153_does() {
    let wrong = firefox_misses(
        include_str!("select/page.html"),
        include_str!("select/probe.js"),
        include_str!("select/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn selectedness_follows_firefox_153_through_script_writes() {
    let wrong = firefox_misses(
        include_str!("select/page.html"),
        include_str!("select/state.js"),
        include_str!("select/state153.json"),
        &[],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
