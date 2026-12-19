//! DOMException (`bl-7658`): `domex/probe.js` run over `domex/page.html` in
//! frot, against Firefox 153.0esr's answers to the same probe
//! (`domex/firefox153.json`, the identity.md §3.19 rig, 2026-12-18): the
//! interface's shape, and the error each DOM member throws — name, `code`,
//! message, `instanceof DOMException`, tag.

use super::firefox_misses;

/// Keys frot answers differently, declared residuals, with what frot answers.
const DECLARED: [(&str, &str); 4] = [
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
    let wrong = firefox_misses(
        include_str!("domex/page.html"),
        include_str!("domex/probe.js"),
        include_str!("domex/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
