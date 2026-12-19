//! `XMLHttpRequest`'s document responses (js.md §17): `responseXML`, and
//! `responseType` 'document' and 'json', each answer as Firefox 153.0esr gave
//! it (`xhrdoc.js` over a local server's `x.xml`, `p.html` and a malformed
//! `bad.xml`; `xhrdoc.json`).

use super::session_at;
use mockito::Server;
use serde_json::Value;

const PROBE: &str = include_str!("xhrdoc.js");
const CAPTURE: &str = include_str!("xhrdoc.json");

#[test]
fn every_document_response_is_firefox_153s() {
    let mut server = Server::new();
    let files = [
        ("/x.xml", "application/xml", "<r a=\"1\"><k>t</k></r>"),
        ("/p.html", "text/html", "<title>P</title><p id=q>q"),
        ("/bad.xml", "application/xml", "<r><k></r>"),
    ];
    let _m: Vec<_> = files
        .iter()
        .map(|(path, ty, body)| {
            let m = server.mock("GET", *path).with_header("content-type", ty);
            m.with_body(body).create()
        })
        .collect();
    let s = session_at(&format!("{}/page.html", server.url()));
    s.eval(&format!(
        "globalThis.out=null;var resolve=function(o){{globalThis.out=JSON.stringify(o)}};{PROBE}"
    ))
    .unwrap();
    let got: Value = serde_json::from_str(&s.eval("out").unwrap()).unwrap();
    let want: Value = serde_json::from_str(CAPTURE).unwrap();
    assert_eq!(got, want);
}

/// `responseType` 'arraybuffer' answers the body's bytes and 'blob' a Blob of
/// them with the response's type, as Firefox 153.0esr does (`bl-681a`); each
/// shaped response is one object, and none exists before the response.
#[test]
fn binary_responses_are_the_body_bytes() {
    let mut server = Server::new();
    let _m = server
        .mock("GET", "/b")
        .with_header("content-type", "text/plain;charset=utf-8")
        .with_body("{\"a\":\"\u{e9}\"}")
        .create();
    let s = session_at(&format!("{}/page.html", server.url()));
    let got = s
        .eval(
            "['arraybuffer','blob','json','text'].map(function(t){var x=new XMLHttpRequest();\
             x.open('GET','/b');x.responseType=t;var b=x.response;x.send();var r=x.response;\
             return [t,b,r===x.response,Object.prototype.toString.call(r),r&&r.byteLength,\
             r&&r.size,r&&r.type,r instanceof ArrayBuffer&&new Uint8Array(r).join('.')]\
             .join(':')}).join(' ')",
        )
        .unwrap();
    assert_eq!(
        got,
        "arraybuffer::true:[object ArrayBuffer]:10:::123.34.97.34.58.34.195.169.34.125 \
         blob::true:[object Blob]::10:text/plain;charset=utf-8:false \
         json::true:[object Object]::::false text::true:[object String]::::false"
    );
}
