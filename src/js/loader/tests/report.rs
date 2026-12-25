//! An uncaught exception is reported (HTML "report the exception", js.md §10,
//! `bl-f92e`): a classic script's, an inserted script's, a timer callback's
//! and a module's — its top level, a dependency's, a rejected top-level
//! await, a syntax or resolution error — reach the window as an `ErrorEvent`
//! and `window.onerror`, while a module graph that failed to fetch reaches
//! its element as `error`. The log each page keeps is what Firefox 153.0esr
//! kept on the same pages (identity.md §3.19 rig, served over local HTTP).

use std::fs;

use super::{drive_at, page_url, tmpdir};
use crate::js::syscall::Message;

/// What every page runs first: a log of the window's `error` events (with
/// the event's class, the error's, and whether the message is the error's
/// text), every `window.onerror` call, and the `error` an element hears —
/// written onto `<html data-out>` after `load`.
const LOG: &str = "<script>var L=[];\
  window.onerror=function(m,s,l,c,e){L.push('onerror '+(m===String(e))+' '+e.name)};\
  addEventListener('error',function(e){var t=e.target;L.push(t===window?'error@window '+e.constructor.name+' '+e.error.name+' '+(e.message===String(e.error)):'error@'+t.tagName+' '+e.constructor.name)},true);\
  addEventListener('load',function(){setTimeout(function(){document.documentElement.setAttribute('data-out',JSON.stringify(L))},0)})\
  </script>";

const WINDOW: &str = r#"["error@window ErrorEvent TypeError true","onerror true TypeError"]"#;

/// Each case's markup and the log Firefox 153.0esr kept for it.
const CASES: &[(&str, &str, &str)] = &[
    ("classic", "<script>throw new TypeError('c')</script>", WINDOW),
    ("inserted", "<script>var s=document.createElement('script');s.textContent=\"throw new TypeError('i')\";document.body.appendChild(s)</script>", WINDOW),
    ("timer", "<script>setTimeout(function(){throw new TypeError('t')},0)</script>", WINDOW),
    ("module", "<script type=module>throw new TypeError('m')</script>", WINDOW),
    ("tla", "<script type=module>await 0; throw new TypeError('a')</script>", WINDOW),
    ("dep", "<script type=module>import './dep.js'</script>", WINDOW),
    ("syntax", "<script type=module>1 +;</script>", r#"["error@window ErrorEvent SyntaxError true","onerror true SyntaxError"]"#),
    ("bare", "<script type=module>import 'foo'</script>", WINDOW),
    ("missing", "<script type=module>import './nope.js'</script>", r#"["error@SCRIPT Event"]"#),
    ("extmissing", "<script type=module src=ext.js></script>", r#"["error@SCRIPT Event"]"#),
    ("canceled", "<script>onerror=function(){L.push('canceled');return true}</script><script type=module>throw new TypeError('x')</script>", r#"["error@window ErrorEvent TypeError true","canceled"]"#),
];

#[test]
fn every_uncaught_exception_is_reported_as_firefox_reports_it() {
    let dir = tmpdir("report");
    fs::write(dir.join("dep.js"), "throw new TypeError('d')").unwrap();
    fs::write(dir.join("ext.js"), "import './nope.js'").unwrap();
    let misses: Vec<String> = CASES
        .iter()
        .filter_map(|(case, markup, firefox)| {
            let (doc, _) = drive_at(&format!("<body>{LOG}{markup}</body>"), &page_url(&dir));
            let html = doc.find_by_tag("html")[0];
            let got = doc.element(html).and_then(|el| el.attr("data-out"));
            (got != Some(*firefox)).then(|| format!("{case}: got {got:?}, want {firefox}"))
        })
        .collect();
    fs::remove_dir_all(&dir).unwrap();
    assert!(misses.is_empty(), "{misses:#?}");
}

/// What `--js-errors` carries for a page: `js.errors` and its messages.
fn reported(markup: &str) -> (u32, Vec<Message>) {
    let dir = tmpdir("report-msg");
    fs::write(dir.join("dep.js"), "throw new TypeError('d')").unwrap();
    let (_, r) = drive_at(&format!("<body>{markup}</body>"), &page_url(&dir));
    fs::remove_dir_all(&dir).unwrap();
    (r.errors, r.messages)
}

#[test]
fn a_modules_throw_carries_its_message_as_a_classic_scripts_does() {
    // Before bl-f92e a module's evaluation error was counted with no message.
    // Now each is one `throw` with the text a classic script's has — rquickjs's
    // `Error: <message>` and the stack, which names the module.
    let throw = |text: &str| Message {
        kind: "throw".into(),
        text: text.into(),
    };
    let (n, m) = reported("<script>throw new TypeError('c')</script>");
    assert_eq!(
        (n, m),
        (
            1,
            vec![throw("Error: c\n    at <eval> (eval_script:1:10)\n")]
        )
    );
    let (n, m) = reported("<script type=module>import './dep.js'</script>");
    assert_eq!(n, 1);
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].kind, "throw");
    assert!(
        m[0].text
            .starts_with("Error: d\n    at <anonymous> (file://"),
        "{:?}",
        m[0]
    );
    assert!(m[0].text.ends_with("/dep.js:1:10)\n"), "{:?}", m[0]);
}

#[test]
fn a_handler_that_cancels_a_modules_error_leaves_nothing_to_count() {
    // `window.onerror` returning true handles it, as for a listener's throw.
    for markup in [
        "<script type=module>throw new TypeError('x')</script>",
        "<script>var s=document.createElement('script');s.textContent='null.x';document.body.appendChild(s)</script>",
        "<script>null.x</script>",
    ] {
        let page = format!("<script>onerror=function(){{return true}}</script>{markup}");
        assert_eq!(reported(&page), (0, vec![]), "{markup}");
    }
}
