//! PromiseRejectionEvent's interface (`bl-293b`), read off Firefox 153.0esr
//! (identity.md §3.19 rig).

use super::page;

/// PromiseRejectionEvent's shape, each line as Firefox 153.0esr answered it.
const SHAPE: &[(&str, &str)] = &[
    ("C.length", "2"),
    ("Object.getOwnPropertyNames(C.prototype).join()", "promise,reason,constructor"),
    ("Object.getPrototypeOf(C.prototype)===Event.prototype", "true"),
    ("Object.getOwnPropertyDescriptor(window,'PromiseRejectionEvent').enumerable", "false"),
    ("new C()", "TypeError: PromiseRejectionEvent constructor: At least 2 arguments required, but only 0 passed"),
    ("new C('x')", "TypeError: PromiseRejectionEvent constructor: At least 2 arguments required, but only 1 passed"),
    ("new C('x',{})", "TypeError: PromiseRejectionEvent constructor: Missing required 'promise' member of PromiseRejectionEventInit."),
    ("new C('x',{promise:1})", "TypeError: PromiseRejectionEvent constructor: 'promise' member of PromiseRejectionEventInit is not an object."),
    ("new C('x',{promise:null})", "TypeError: PromiseRejectionEvent constructor: 'promise' member of PromiseRejectionEventInit is not an object."),
    ("new C('x',5)", "TypeError: PromiseRejectionEvent constructor: Value can't be converted to a dictionary."),
    ("C('x',{promise:{}})", "TypeError: PromiseRejectionEvent constructor: 'new' is required"),
    ("Object.prototype.toString.call(new C('x',{promise:{}}).promise)", "[object Object]"),
    ("new C('x',{promise:Promise.resolve()}).reason", "undefined"),
    ("var pp=Promise.resolve();var e=new C('x',{promise:pp,reason:7});[e.promise===pp,e.reason,e.cancelable,e.bubbles,e.isTrusted].join()", "true,7,false,false,false"),
    ("Object.getOwnPropertyDescriptor(C.prototype,'promise').get.name", "get promise"),
    ("typeof onunhandledrejection+typeof onrejectionhandled", "objectobject"),
    ("document.createEvent('PromiseRejectionEvent')", "NotSupportedError: Operation is not supported"),
];

#[test]
fn promise_rejection_event_is_shaped_as_firefoxs() {
    let probes: Vec<String> = SHAPE.iter().map(|(src, _)| format!("{src:?}")).collect();
    let body = format!(
        "<body><script>var C=PromiseRejectionEvent;document.documentElement.setAttribute('data-shape',\
         JSON.stringify([{}].map(function(s){{try{{return String(eval(s))}}catch(e){{return e.name+': '+e.message}}}})))</script></body>",
        probes.join(",")
    );
    let (doc, _) = page(&body);
    let html = doc.find_by_tag("html")[0];
    let got: Vec<String> =
        serde_json::from_str(doc.element(html).unwrap().attr("data-shape").unwrap()).unwrap();
    let want: Vec<&str> = SHAPE.iter().map(|(_, w)| *w).collect();
    assert_eq!(got, want);
}
