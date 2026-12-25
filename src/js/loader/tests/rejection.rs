//! Unhandled promise rejections (HTML "notify about rejected promises",
//! js.md §10, `bl-293b`): `unhandledrejection` and `rejectionhandled` at the
//! window, a `PromiseRejectionEvent` each, as Firefox 153.0esr fires them, and
//! what the error accounting counts. The log each page keeps is what Firefox
//! kept on the same page (identity.md §3.19 rig, served over local HTTP).

use std::fs;

use super::{drive_at, page_url, tmpdir};
use crate::js::engine::Engine;
use crate::js::syscall::Message;

/// What every page runs first: a log of each rejection event (its class,
/// flags, whether its `promise` is the page's `P`, and the reason), of any
/// window `error`, written onto `<html data-out>` 300 ms after `load`.
const LOG: &str = r#"<script>var L=[];function d(r){return r===null?'null':typeof r==='string'?'str:'+r:r&&r.name?r.name+':'+r.message:String(r)}function h(e){L.push(e.type+' '+e.constructor.name+' c='+e.cancelable+' b='+e.bubbles+' t='+e.isTrusted+' w='+(e.target===window)+' p='+(e.promise===window.P)+' '+d(e.reason))}addEventListener('unhandledrejection',h);addEventListener('rejectionhandled',h);addEventListener('error',function(e){L.push('error '+d(e.error))});addEventListener('load',function(){setTimeout(function(){document.documentElement.setAttribute('data-out',JSON.stringify(L))},300)})</script>"#;

/// Each case's body and the log Firefox 153.0esr kept for it.
const CASES: &[(&str, &str, &str)] = &[
    // A frame's promise is its window's, whoever rejects it.
    (
        "frame",
        r#"<body><iframe></iframe><script>var w=frames[0];w.addEventListener('unhandledrejection',function(e){L.push('frame '+e.reason)});w.eval('Promise.reject(1)');w.Promise.reject(2);Promise.reject(3)</script></body>"#,
        r#"["frame 1","frame 2","unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=false 3"]"#,
    ),
    (
        "plain",
        r#"<body><script>P=Promise.reject(new Error('rj'))</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:rj"]"#,
    ),
    (
        "same",
        r#"<body><script>P=Promise.reject(new Error('h'));P.catch(function(){L.push('caught')})</script></body>"#,
        r#"["caught"]"#,
    ),
    (
        "microlater",
        r#"<body><script>P=Promise.reject(new Error('h'));Promise.resolve().then(function(){P.catch(function(){L.push('caught')})})</script></body>"#,
        r#"["caught"]"#,
    ),
    (
        "later",
        r#"<body><script>P=Promise.reject(new Error('l'));setTimeout(function(){P.catch(function(){L.push('caught')})},50)</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:l","caught","rejectionhandled PromiseRejectionEvent c=false b=false t=true w=true p=true Error:l"]"#,
    ),
    (
        "prevent",
        r#"<body><script>addEventListener('unhandledrejection',function(e){e.preventDefault()});P=Promise.reject(new Error('x'))</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:x"]"#,
    ),
    (
        "preventlater",
        r#"<body><script>addEventListener('unhandledrejection',function(e){e.preventDefault()});P=Promise.reject(new Error('x'));setTimeout(function(){P.catch(function(){})},50)</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:x","rejectionhandled PromiseRejectionEvent c=false b=false t=true w=true p=true Error:x"]"#,
    ),
    (
        "inevent",
        r#"<body><script>addEventListener('unhandledrejection',function(e){e.promise.catch(function(){L.push('caught')})});P=Promise.reject(new Error('x'));setTimeout(function(){L.push('tick')},50)</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:x","caught","tick"]"#,
    ),
    (
        "timer",
        r#"<body><script>setTimeout(function(){P=Promise.reject(new TypeError('t'))},0)</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true TypeError:t"]"#,
    ),
    (
        "order",
        r#"<body><script>setTimeout(function(){L.push('timer0')},0);P=Promise.reject(new Error('o'));Promise.resolve().then(function(){L.push('micro')})</script></body>"#,
        r#"["micro","timer0","unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:o"]"#,
    ),
    (
        "two",
        r#"<body><script>Promise.reject(new Error('a'));P=Promise.reject(new Error('b'))</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=false Error:a","unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:b"]"#,
    ),
    (
        "module",
        r#"<body><script type=module>window.P=Promise.reject(new TypeError('m'))</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true TypeError:m"]"#,
    ),
    (
        "import",
        r#"<body><script>P=import('./dep.js')</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true TypeError:d"]"#,
    ),
    (
        "importcaught",
        r#"<body><script>P=import('./dep.js');P.catch(function(e){L.push('caught '+d(e))})</script></body>"#,
        r#"["caught TypeError:d"]"#,
    ),
    (
        "attr",
        r#"<body><script>onunhandledrejection=function(e){L.push('attr '+d(e.reason))};P=Promise.reject(new Error('a'))</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:a","attr Error:a"]"#,
    ),
    (
        "attrfalse",
        r#"<body><script>onunhandledrejection=function(e){L.push('attr '+e.defaultPrevented);return false};P=Promise.reject(new Error('a'));setTimeout(function(){L.push('dp')},0)</script></body>"#,
        r#"["dp","unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:a","attr false"]"#,
    ),
    (
        "null",
        r#"<body><script>P=Promise.reject(null)</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true null"]"#,
    ),
    (
        "string",
        r#"<body><script>P=Promise.reject('s')</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true str:s"]"#,
    ),
    (
        "thenthrow",
        r#"<body><script>P=Promise.resolve().then(function(){throw new RangeError('r')})</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true RangeError:r"]"#,
    ),
    (
        "async",
        r#"<body><script>async function f(){throw new Error('af')};P=f()</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:af"]"#,
    ),
    (
        "dcl",
        r#"<body><script>P=Promise.reject(new Error('d'));document.addEventListener('DOMContentLoaded',function(){L.push('dcl')})</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:d","dcl"]"#,
    ),
    (
        "twoscripts",
        r#"<body><script>P=Promise.reject(new Error('a'))</script><script>L.push('s2')</script></body>"#,
        r#"["s2","unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:a"]"#,
    ),
    (
        "attrcancel",
        r#"<body><script>onunhandledrejection=function(){return false};addEventListener('unhandledrejection',function(e){L.push('dp '+e.defaultPrevented)});P=Promise.reject(new Error('a'))</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:a","dp true"]"#,
    ),
];

/// Where frot still differs: each case's body, Firefox's log, then frot's.
/// `bodyattr`: a parsed attribute's handler runs before the listeners a
/// `<head>` script added (handlers.js places it first, the document being
/// parsed before any script runs; `bl-fee0`). `pairs`: a page rejecting with one reason
/// twice in a row, the second handled at once, looks to frot like the engine
/// artifact `rejection.js` folds, so the first is not notified.
const DIFFERS: &[(&str, &str, &str, &str)] = &[
    (
        "bodyattr",
        r#"<body onunhandledrejection="L.push('body '+d(event.reason))"><script>P=Promise.reject(new Error('b'))</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:b","body Error:b"]"#,
        r#"["body Error:b","unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=true Error:b"]"#,
    ),
    (
        "pairs",
        r#"<body><script>var e=new Error('same');Promise.reject(e);P=Promise.reject(e);P.catch(function(){})</script></body>"#,
        r#"["unhandledrejection PromiseRejectionEvent c=true b=false t=true w=true p=false Error:same"]"#,
        r#"[]"#,
    ),
];

/// The page `html` makes, served beside a `dep.js` that throws.
fn page(html: &str) -> (crate::dom::Document, crate::js::Report) {
    let dir = tmpdir("rejection");
    fs::write(dir.join("dep.js"), "throw new TypeError('d')").unwrap();
    let out = drive_at(html, &page_url(&dir));
    fs::remove_dir_all(&dir).unwrap();
    out
}

/// The log a case's body keeps, under [`LOG`].
fn log(body: &str) -> Option<String> {
    let (doc, _) = page(&format!("<head>{LOG}</head>{body}"));
    let html = doc.find_by_tag("html")[0];
    doc.element(html)
        .and_then(|el| el.attr("data-out"))
        .map(str::to_string)
}

#[test]
fn every_rejection_is_notified_as_firefox_notifies_it() {
    let misses: Vec<String> = CASES
        .iter()
        .filter_map(|(case, body, firefox)| {
            let got = log(body);
            (got.as_deref() != Some(*firefox))
                .then(|| format!("{case}: got {got:?}, want {firefox}"))
        })
        .collect();
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn where_frot_differs_it_differs_as_declared() {
    for (case, body, firefox, frot) in DIFFERS {
        assert_ne!(firefox, frot, "{case}");
        assert_eq!(log(body).as_deref(), Some(*frot), "{case}");
    }
}

/// What `--js-errors` carries for a page: `js.errors` and its messages.
fn counted(body: &str) -> (u32, Vec<Message>) {
    let (_, r) = page(body);
    (r.errors, r.messages)
}

fn report(text: &str) -> (u32, Vec<Message>) {
    let m = Message {
        kind: "report".into(),
        text: text.into(),
    };
    (1, vec![m])
}

#[test]
fn an_uncanceled_rejection_is_counted_once_with_firefoxs_console_words() {
    let s = |js: &str| format!("<body><script>{js}</script></body>");
    let cases = [
        ("P=Promise.reject(new Error('rj'))", "Error: rj"),
        // Notified before the handler came: counted, then `rejectionhandled`.
        (
            "P=Promise.reject(new Error('l'));setTimeout(function(){P.catch(function(){})},50)",
            "Error: l",
        ),
        ("P=Promise.reject(null)", "null"),
        ("P=Promise.reject('s')", "s"),
        (
            "P=Promise.reject({toString:function(){throw 1}})",
            "unknown (can't convert to string)",
        ),
        // One rejection, the import() promise's: the module's own is not one.
        ("P=import('./dep.js')", "TypeError: d"),
    ];
    for (js, text) in cases {
        let want = report(&format!("Uncaught (in promise) {text}"));
        assert_eq!(counted(&s(js)), want, "{js}");
    }
}

#[test]
fn a_canceled_or_handled_rejection_is_not_counted() {
    for js in [
        "addEventListener('unhandledrejection',function(e){e.preventDefault()});Promise.reject(1)",
        "onunhandledrejection=function(){return false};Promise.reject(1)",
        "Promise.reject(1).catch(function(){})",
        "import('./dep.js').catch(function(){})",
    ] {
        let body = format!("<body><script>{js}</script></body>");
        assert_eq!(counted(&body), (0, vec![]), "{js}");
    }
}

#[test]
fn a_realm_without_the_prelude_tracks_nothing() {
    // The engine alone: no `__frot_track_rejection` to hand a rejection to.
    let e = Engine::new();
    assert_eq!(e.eval("Promise.reject(1); 'ran'"), Ok("ran".into()));
}

#[test]
fn a_hostile_pages_rejections_are_let_go_at_the_heap_cap() {
    // Every rejection is held until its notification task; a page that fills
    // the heap with them throws out of memory, and the batch is still let go:
    // the next script runs and the page's log is written.
    let body =
        "<body><script>for(var i=0;i<3e6;i++)Promise.reject(new Array(1e5).fill(i))</script>\
                <script>L.push('next')</script></body>";
    let (doc, r) = page(&format!("<head>{LOG}</head>{body}"));
    let html = doc.find_by_tag("html")[0];
    let out = doc
        .element(html)
        .and_then(|el| el.attr("data-out"))
        .unwrap();
    assert!(out.starts_with(r#"["error InternalError:out of memory","next","unhandledrejection"#));
    assert!(r.settled() && r.errors > 1, "{r:?}");
}

mod shape;
