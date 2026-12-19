//! DOMException (`bl-7658`): `domex/probe.js` run over `domex/page.html` in
//! frot, against Firefox 153.0esr's answers to the same probe
//! (`domex/firefox153.json`, the identity.md §3.19 rig, 2026-12-18): the
//! interface's shape, and the error each DOM member throws — name, `code`,
//! message, `instanceof DOMException`, tag.

use serde_json::Value;

use super::drive;
use crate::dom::NodeKind;

const PAGE: &str = include_str!("domex/page.html");
const PROBE: &str = include_str!("domex/probe.js");
const CAPTURE: &str = include_str!("domex/firefox153.json");

/// Keys frot answers differently, declared residuals, with what frot answers.
const DECLARED: [(&str, &str); 5] = [
    // The engine's DOMException: none of Gecko's extras (`result`,
    // `filename`, `lineNumber`, `columnNumber`, `data`, `stack`), and
    // `constructor` before the constants.
    (
        "protoKeys",
        "name,message,code,constructor,INDEX_SIZE_ERR,DOMSTRING_SIZE_ERR,\
         HIERARCHY_REQUEST_ERR,WRONG_DOCUMENT_ERR,INVALID_CHARACTER_ERR,NO_DATA_ALLOWED_ERR,\
         NO_MODIFICATION_ALLOWED_ERR,NOT_FOUND_ERR,NOT_SUPPORTED_ERR,INUSE_ATTRIBUTE_ERR,\
         INVALID_STATE_ERR,SYNTAX_ERR,INVALID_MODIFICATION_ERR,NAMESPACE_ERR,INVALID_ACCESS_ERR,\
         VALIDATION_ERR,TYPE_MISMATCH_ERR,SECURITY_ERR,NETWORK_ERR,ABORT_ERR,URL_MISMATCH_ERR,\
         QUOTA_EXCEEDED_ERR,TIMEOUT_ERR,INVALID_NODE_TYPE_ERR,DATA_CLONE_ERR",
    ),
    // removeChild of a non-child takes it from its own parent (bl-140d).
    ("notChild", "undef"),
    // The engine's atob, with the engine's message (bl-0f94).
    (
        "atob",
        "THROW InvalidCharacterError|5|The string to be decoded is not correctly encoded|true|\
         true|[object DOMException]|InvalidCharacterError: The string to be decoded is not \
         correctly encoded|true|[]",
    ),
    // No CSS error recovery: an unclosed `[` or string is refused (bl-7f00).
    (
        "qsaEl",
        "THROW SyntaxError|12|Element.querySelectorAll: 'a[b' is not a valid selector|true|true|\
         [object DOMException]|SyntaxError: Element.querySelectorAll: 'a[b' is not a valid \
         selector|true|[]",
    ),
    (
        "qsEl",
        "THROW SyntaxError|12|Element.querySelector: '[x=\"' is not a valid selector|true|true|\
         [object DOMException]|SyntaxError: Element.querySelector: '[x=\"' is not a valid \
         selector|true|[]",
    ),
];

#[test]
fn dom_errors_are_domexceptions_as_in_firefox_153() {
    let page = PAGE.replace(
        "</body>",
        &format!(
            "<script>var resolve=function(o){{document.documentElement\
             .setAttribute('data-out',JSON.stringify(o))}};\n(function(){{{PROBE}\n}})()</script></body>"
        ),
    );
    let (doc, _) = drive(&page);
    let html = doc.find_by_tag("html")[0];
    let NodeKind::Element(el) = &doc.node(html).kind else {
        unreachable!("html is an element")
    };
    let got: Value = serde_json::from_str(el.attr("data-out").unwrap()).unwrap();
    let want: Value = serde_json::from_str(CAPTURE).unwrap();
    let wrong: Vec<String> = want
        .as_object()
        .unwrap()
        .iter()
        .filter(|(k, v)| {
            let frot = DECLARED
                .iter()
                .find(|d| d.0 == k.as_str())
                .map(|d| Value::from(d.1));
            got[k.as_str()] != frot.unwrap_or_else(|| (*v).clone())
        })
        .map(|(k, v)| format!("{k}:\n  got  {}\n  want {v}", got[k.as_str()]))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
