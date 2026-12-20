//! A stand-in a redirect declared (`docs/design/needs.md` §3.1): the caller's
//! URL answered by a redirect to a URL that holds it as a query-parameter
//! value takes the declared-challenge path, `challenge.declared: "location"`.
//! The measured shape is eBay's `/splashui/challenge?ru=<url>` (`bl-c7ad`);
//! offline pins beside the header-declared ones in `challenge_tests.rs`.

use super::*;
use mockito::Matcher::{Any, Missing};
use serde_json::json;

fn run_capture(args: &[&str]) -> Value {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    run_io(&argv, &mut out, &mut err);
    serde_json::from_str(String::from_utf8(out).unwrap().trim()).expect("envelope JSON")
}

const ITEM: &str = "/itm/387024231404";
const GATE: &str = "/splashui/challenge";

/// `GATE` with the caller's URL kept in `ru`, as eBay's 307 spells it.
fn gate_url(server: &mockito::Server) -> String {
    let item = format!("{}{ITEM}", server.url());
    let ru: String = url::form_urlencoded::byte_serialize(item.as_bytes()).collect();
    format!("{GATE}?ap=1&appName=orch&ru={ru}&iid=7")
}

/// The item URL, answered to a request without the pass cookie by a 307 to
/// the stand-in — every time, so a re-issue without one is caught too.
fn redirect(server: &mut mockito::Server) -> mockito::Mock {
    let to = gate_url(server);
    server
        .mock("GET", ITEM)
        .match_header("cookie", Missing)
        .with_status(307)
        .with_header("location", &to)
        .create()
}

fn stand_in(server: &mut mockito::Server, status: usize, body: &str) -> mockito::Mock {
    let page = format!("<title>Security Measure</title><p>Checking your browser</p>{body}");
    server
        .mock("GET", GATE)
        .match_query(Any)
        .with_status(status)
        .with_body(page)
        .create()
}

/// eBay's script, in outline: POST the answers, then navigate to the form's
/// action — the URL the caller asked for.
fn answering(server: &mockito::Server) -> String {
    format!(
        "<form action='{}{ITEM}'></form><script>var x = new XMLHttpRequest(); \
         x.open('POST', '/splashui/challengesvc/answer', false); \
         x.addEventListener('loadend', function () {{ \
           window.location.href = document.querySelector('form').getAttribute('action'); }}); \
         x.send('[1]');</script>",
        server.url()
    )
}

fn answer(server: &mut mockito::Server) -> mockito::Mock {
    server
        .mock("POST", "/splashui/challengesvc/answer")
        .with_header("set-cookie", "pass=1; Path=/")
        .expect(1)
        .create()
}

#[test]
fn without_js_the_stand_in_is_never_the_page() {
    let mut server = mockito::Server::new();
    let (_r, _g) = (redirect(&mut server), stand_in(&mut server, 200, ""));
    let env = run_capture(&[&format!("{}{ITEM}", server.url()), "--out", "text"]);
    assert_eq!(env["status"], "needs", "{env}");
    assert_eq!(env["needs"], json!(["js"]));
    let block = json!({"declared": "location", "rounds": 0, "passed": false});
    assert_eq!(env["challenge"], block);
    assert!(env.get("out").is_none(), "no impression of a stand-in");
    // The evidence a caller can see is the two URLs: `http` is the delivered
    // response's, and the redirect's `location` is not among its headers.
    assert_eq!(env["http"]["status"], 200);
    assert_eq!(env["http"]["headers"], json!([]));
    let landed = format!("{}{}", server.url(), gate_url(&server));
    assert_eq!(env["url"]["final"], landed.as_str());
}

#[test]
fn a_script_that_changes_nothing_ends_in_needs_human() {
    let mut server = mockito::Server::new();
    let (r, _g) = (
        redirect(&mut server).expect(1),
        stand_in(&mut server, 200, ""),
    );
    let env = run_capture(&[&format!("{}{ITEM}", server.url()), "--js", "--out", "text"]);
    r.assert();
    assert_eq!(env["needs"], json!(["human"]), "{env}");
    let block = json!({"declared": "location", "rounds": 0, "passed": false});
    assert_eq!(env["challenge"], block);
    assert_eq!(env["js"]["scripts"], 0);
}

#[test]
fn a_script_that_answers_and_navigates_back_gets_the_page() {
    let mut server = mockito::Server::new();
    let script = answering(&server);
    let (_r, _g) = (redirect(&mut server), stand_in(&mut server, 200, &script));
    let posted = answer(&mut server);
    // What is asked again is the caller's URL, as the stand-in's document
    // navigating there: it is the referrer, same-origin, not user-activated.
    let from = format!("{}{}", server.url(), gate_url(&server));
    let item = server
        .mock("GET", ITEM)
        .match_header("cookie", "pass=1")
        .match_header("referer", from.as_str())
        .match_header("sec-fetch-site", "same-origin")
        .match_header("sec-fetch-user", Missing)
        .with_body("<p>the listing</p>")
        .expect(1)
        .create();
    let env = run_capture(&[&format!("{}{ITEM}", server.url()), "--js", "--out", "text"]);
    posted.assert();
    item.assert();
    assert_eq!(env["status"], "ok", "{env}");
    assert_eq!(env["out"], "the listing");
    let block = json!({"declared": "location", "rounds": 1, "passed": true});
    assert_eq!(env["challenge"], block);
    assert_eq!(env["url"]["final"], format!("{}{ITEM}", server.url()));
}

#[test]
fn a_script_that_earns_the_round_and_asks_nothing_gets_the_callers_url_again() {
    // Through a canonicalising redirect first: the return address is the URL
    // the request was redirected through, and that is what is asked again —
    // as a reload, with no referrer.
    let mut server = mockito::Server::new();
    let first = server
        .mock("GET", "/Itm/1")
        .with_status(301)
        .with_header("location", "/itm/1")
        .expect(1)
        .create();
    let _to_gate = server
        .mock("GET", "/itm/1")
        .match_header("cookie", Missing)
        .with_status(302)
        .with_header("location", "/gate?next=%2Fitm%2F1")
        .create();
    let _gate = server
        .mock("GET", "/gate")
        .match_query(Any)
        .with_body("<p>one moment</p><script>document.cookie = 'pass=1; path=/'</script>")
        .create();
    let item = server
        .mock("GET", "/itm/1")
        .match_header("cookie", "pass=1")
        .match_header("referer", Missing)
        .match_header("sec-fetch-site", "none")
        .with_body("<p>the listing</p>")
        .expect(1)
        .create();
    let env = run_capture(&[&format!("{}/Itm/1", server.url()), "--js", "--out", "text"]);
    first.assert();
    item.assert();
    assert_eq!(env["out"], "the listing", "{env}");
    let block = json!({"declared": "location", "rounds": 1, "passed": true});
    assert_eq!(env["challenge"], block);
}

#[test]
fn a_round_answered_by_the_stand_in_again_is_needs_human() {
    // The answer sets a cookie the server does not honour: the re-issue is
    // redirected to the stand-in again, and the second stand-in is not run.
    let mut server = mockito::Server::new();
    let script = answering(&server);
    let gate = stand_in(&mut server, 200, &script).expect(2);
    let posted = answer(&mut server);
    let to = gate_url(&server);
    let again = server
        .mock("GET", ITEM)
        .with_status(307)
        .with_header("location", &to)
        .expect(2)
        .create();
    let env = run_capture(&[&format!("{}{ITEM}", server.url()), "--js", "--out", "text"]);
    gate.assert();
    posted.assert();
    again.assert();
    assert_eq!(env["needs"], json!(["human"]), "{env}");
    let block = json!({"declared": "location", "rounds": 1, "passed": false});
    assert_eq!(env["challenge"], block);
    assert_eq!(env["js"]["scripts"], 1, "the answered stand-in's run");
}

#[test]
fn a_bounce_that_refreshes_back_is_a_redirect_not_a_stand_in() {
    // A cookie check: redirect out with a cookie, refresh straight back. The
    // navigation does not rest on the URL that holds the return address, so
    // nothing was declared — the page, no `challenge` block, as before.
    let mut server = mockito::Server::new();
    let out = server
        .mock("GET", "/a")
        .match_header("cookie", Missing)
        .with_status(302)
        .with_header("set-cookie", "seen=1; Path=/")
        .with_header("location", "/check?ret=%2Fa")
        .expect(1)
        .create();
    let _check = server
        .mock("GET", "/check")
        .match_query(Any)
        .with_body("<meta http-equiv=refresh content='0; url=/a'><p>checking</p>")
        .create();
    let _page = server
        .mock("GET", "/a")
        .match_header("cookie", "seen=1")
        .with_body("<p>the page</p>")
        .create();
    let env = run_capture(&[&format!("{}/a", server.url()), "--out", "text"]);
    out.assert();
    assert_eq!(env["status"], "ok", "{env}");
    assert_eq!(env["out"], "the page");
    assert!(env.get("challenge").is_none());
}

#[test]
fn a_refusal_at_the_stand_in_url_keeps_its_status() {
    // 400 and above is already an honest answer; the redirect adds nothing.
    let mut server = mockito::Server::new();
    let (_r, _g) = (redirect(&mut server), stand_in(&mut server, 403, ""));
    let env = run_capture(&[&format!("{}{ITEM}", server.url()), "--js", "--out", "text"]);
    assert_eq!(env["error"]["kind"], "http.403", "{env}");
    assert!(env.get("challenge").is_none());
}

#[test]
fn a_header_on_the_stand_in_names_the_declaration_and_the_callers_url_is_asked_again() {
    // Both declarations at once: the response's own header is the name, and
    // the URL it stands in for is still the one re-issued.
    let mut server = mockito::Server::new();
    let _r = redirect(&mut server);
    let _gate = server
        .mock("GET", GATE)
        .match_query(Any)
        .with_header("retry-after", "0")
        .with_body("<script>document.cookie = 'pass=1; path=/'</script>")
        .create();
    let item = server
        .mock("GET", ITEM)
        .match_header("cookie", "pass=1")
        .with_body("<p>the listing</p>")
        .expect(1)
        .create();
    let env = run_capture(&[&format!("{}{ITEM}", server.url()), "--js", "--out", "text"]);
    item.assert();
    let block = json!({"declared": "retry-after", "rounds": 1, "passed": true});
    assert_eq!(env["challenge"], block, "{env}");
}
