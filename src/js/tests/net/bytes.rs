//! A fetched body is the wire bytes (bl-2932): `arrayBuffer()`, `blob()` and
//! XHR's 'arraybuffer'/'blob' hand the page exactly what the server sent; text
//! is decoded from them — `Response.text()` always as UTF-8, XHR's
//! `responseText` by the Content-Type charset (else UTF-8). Measured on Firefox
//! 153.0esr (identity.md §3.19 rig): `caf\xe9` served as iso-8859-1 reads
//! `[63 61 66 e9]`, text() `caf\u{fffd}`, responseText `café`.

use super::session_at;
use mockito::Server;

const PROBE: &str = "globalThis.o = []; \
    function hex(b) { return Array.from(new Uint8Array(b)).map(function (x) { return x.toString(16); }).join(' '); } \
    ['/l1', '/l0', '/b'].forEach(function (u) { \
      var x = new XMLHttpRequest(); x.open('GET', u); x.send(); \
      var a = new XMLHttpRequest(); a.open('GET', u); a.responseType = 'arraybuffer'; a.send(); \
      fetch(u).then(function (r) { return r.arrayBuffer(); }).then(function (b) { \
        return fetch(u).then(function (r) { return r.text(); }).then(function (t) { \
          o.push(u + ' ' + hex(b) + ' ' + JSON.stringify(t) + ' ' + JSON.stringify(x.responseText) \
            + ' ' + hex(a.response)); }); }); });";

#[test]
fn bodies_are_the_wire_bytes_and_text_decodes_from_them() {
    let mut server = Server::new();
    let _l1 = server
        .mock("GET", "/l1")
        .with_header("content-type", "text/plain; charset=iso-8859-1")
        .with_body(b"caf\xe9")
        .create();
    let _l0 = server
        .mock("GET", "/l0")
        .with_header("content-type", "text/plain")
        .with_body(b"caf\xe9")
        .create();
    let _b = server
        .mock("GET", "/b")
        .with_header("content-type", "image/png")
        .with_body(b"\x89PNG\x00\xff\xfe")
        .create();
    let s = session_at(&server.url());
    s.eval(PROBE).unwrap();
    assert_eq!(
        s.eval("o.join('\\n')").unwrap(),
        "/l1 63 61 66 e9 \"caf\u{fffd}\" \"café\" 63 61 66 e9\n\
         /l0 63 61 66 e9 \"caf\u{fffd}\" \"caf\u{fffd}\" 63 61 66 e9\n\
         /b 89 50 4e 47 0 ff fe \"\u{fffd}PNG\\u0000\u{fffd}\u{fffd}\" \"\u{fffd}PNG\\u0000\u{fffd}\u{fffd}\" 89 50 4e 47 0 ff fe"
    );
}

#[test]
fn an_xhr_blob_is_the_wire_bytes_typed_by_the_content_type() {
    let mut server = Server::new();
    let _b = server
        .mock("GET", "/b")
        .with_header("content-type", "image/png")
        .with_body(b"\x89PNG\xff")
        .create();
    let s = session_at(&server.url());
    s.eval(
        "globalThis.o = ''; var x = new XMLHttpRequest(); x.open('GET', '/b'); \
         x.responseType = 'blob'; x.send(); \
         x.response.arrayBuffer().then(function (b) { \
           o = x.response.type + ' ' + Array.from(new Uint8Array(b)).join(' '); });",
    )
    .unwrap();
    assert_eq!(s.eval("o").unwrap(), "image/png 137 80 78 71 255");
}
