//! A relative `fetch`/XHR/`Request` URL resolves against the document base URL
//! (bl-640d): the first `<base href>` against the document URL — the fetch
//! spec's "API base URL" of a Window. (frot's `history.pushState` leaves
//! `location` where it is, js.md §7, so the document URL is the fetched one.)

use super::session_at;
use mockito::Server;

#[test]
fn a_relative_url_resolves_against_base_href() {
    let mut server = Server::new();
    let _root = server.mock("GET", "/d").with_body("root").create();
    let _app = server.mock("GET", "/app/d").with_body("app").create();
    let s = session_at(&server.url());
    s.eval(
        "globalThis.o = []; \
         fetch('d').then(function (r) { return r.text(); }).then(function (t) { o.push(t); });",
    )
    .unwrap();
    s.eval(
        "var b = document.createElement('base'); b.href = '/app/'; document.head.appendChild(b); \
         var x = new XMLHttpRequest(); x.open('GET', 'd'); x.send(); o.push(x.responseText); \
         o.push(new Request('d').url.replace(location.origin, '')); \
         fetch('d').then(function (r) { return r.text(); }).then(function (t) { o.push(t); });",
    )
    .unwrap();
    assert_eq!(s.eval("o.join()").unwrap(), "root,app,/app/d,app");
}

#[test]
fn an_unparsable_url_is_firefoxs_error_from_fetch_request_and_open() {
    let s = session_at("https://example.com/");
    s.eval(
        "globalThis.e = []; \
         try { new XMLHttpRequest().open('GET', 'http://['); } catch (x) { e.push(x.name + ':' + x.message); } \
         try { new Request('http://['); } catch (x) { e.push(x.name + ':' + x.message); } \
         fetch('http://[').catch(function (x) { e.push(x.name + ':' + x.message); });",
    )
    .unwrap();
    assert_eq!(
        s.eval("e.join(' | ')").unwrap(),
        "SyntaxError:XMLHttpRequest.open: 'http://[' is not a valid URL. | \
         TypeError:Request constructor: http://[ is not a valid URL. | \
         TypeError:Window.fetch: http://[ is not a valid URL."
    );
}
