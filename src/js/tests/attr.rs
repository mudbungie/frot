//! An element's attribute list beyond get/set (js.md §15): `getAttributeNames`,
//! `hasAttributes`, `toggleAttribute`, `localName`, and `attributes` with its
//! `Attr` handles, against `attr/firefox153.json` — what Firefox 153.0esr
//! answered to `attr/probe.js` over `attr/page.html` (identity.md §3.19 rig).
//! frot must answer every key the same but `nnmProto`: frot builds the read
//! half of `NamedNodeMap` only (js.md §15.3).

use super::{eval_answers, misses, sess};

const PROBE: &str = include_str!("attr/probe.js");
const PAGE: &str = include_str!("attr/page.html");
const CAPTURE: &str = include_str!("attr/firefox153.json");

/// The read half of `NamedNodeMap` only (js.md §15.3).
const DECLARED: [(&str, &str); 1] = [("nnmProto", "getNamedItem item length constructor")];

#[test]
fn every_attribute_list_answer_is_firefox_153s() {
    let got = eval_answers(&sess(PAGE), PROBE);
    let wrong = misses(&got, CAPTURE, &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
