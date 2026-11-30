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
