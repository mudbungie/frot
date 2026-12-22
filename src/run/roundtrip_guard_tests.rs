//! What the declared-challenge round trip must **not** do
//! (`docs/design/challenge.md` §6–§8): cost the ordinary page anything, raise a
//! budget to pass a gate, or originate a request the page's script did not.

use super::golden_tests::capture_bounded;
use super::*;
use crate::js::engine::{
    Clock, Deadline, NetBudget, CHALLENGE_CPU_MS, CHALLENGE_NET_MS, EXEC_CPU_MS, NET_BUDGET_MS,
};
use crate::js::Bounds;
use mockito::Matcher::Missing;
use std::time::Duration;

fn envelope(out: &str) -> Value {
    serde_json::from_str(out.trim()).expect("envelope JSON")
}

fn net() -> NetBudget {
    NetBudget::on(Clock::manual(), Duration::from_millis(NET_BUDGET_MS))
}

#[test]
fn a_page_that_declares_no_challenge_is_byte_identical_and_fetched_once() {
    // The guard for the 99%: no `challenge` key, no second request, and the
    // envelope byte for byte what it was before the round trip existed.
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/")
        .with_body("<p>plain page</p><script>document.cookie = 'seen=1';</script>")
        .expect(2)
        .create();
    let url = server.url();
    let head = format!(
        "{{\"frot\":\"0\",\"url\":{{\"requested\":\"{url}\",\"final\":\"{url}/\"}},\
         \"view\":\"text\",\"status\":\"ok\",\"out\":\"plain page\",\
         \"http\":{{\"status\":200,\"headers\":[]}}"
    );
    let bounds = || Bounds {
        cpu: Deadline::compute(),
        net: net(),
    };
    let (_, plain) = capture_bounded(&[&url, "--out", "text"], bounds());
    assert_eq!(plain.trim(), format!("{head}}}"));
    // Under `--js` the page's script even changes the cookie jar — and that
    // still earns nothing, because nothing declared a challenge.
    let (_, js) = capture_bounded(&[&url, "--js", "--out", "text"], bounds());
    let block = "\"js\":{\"scripts\":1,\"errors\":0,\"settled\":true}";
    assert_eq!(js.trim(), format!("{head},{block}}}"));
    page.assert();
}

/// A request that stands for `ms` of compute on a clock the test owns.
fn work(clock: &Clock, ms: u64) -> impl Fn(&mockito::Request) -> Vec<u8> + Send + Sync + 'static {
    let clock = clock.clone();
    move |_| {
        clock.advance(Duration::from_millis(ms));
        Vec::new()
    }
}

/// A script that spends what `/work<n>` stands for, then runs long enough for
/// the engine to look at the clock. Distinct URLs: a repeated one would be
/// served from the invocation cache.
fn burn(n: u8) -> String {
    format!(
        "var x = new XMLHttpRequest(); x.open('GET', '/work{n}'); x.send(); \
         for (var i = 0; i < 1e6; i++) {{}}"
    )
}

/// A declared challenge that burns `/work1` and mints a cookie, and the page
/// behind it, which burns `/work2`; each `/work` stands for the given compute.
/// Answers the envelope.
fn round(declared: bool, challenge_ms: u64, page_ms: u64) -> Value {
    let cpu = Clock::manual();
    let mut server = mockito::Server::new();
    let _one = server
        .mock("GET", "/work1")
        .with_body_from_request(work(&cpu, challenge_ms))
        .create();
    let _two = server
        .mock("GET", "/work2")
        .with_body_from_request(work(&cpu, page_ms))
        .create();
    let gate = server.mock("GET", "/?page").match_header("cookie", Missing);
    let gate = match declared {
        true => gate
            .with_status(202)
            .with_header("x-amzn-waf-action", "challenge")
            .with_body(format!(
                "<script>{} document.cookie = 'waf=1';</script>",
                burn(1)
            )),
        false => gate.with_body(format!(
            "<script>{} document.cookie = 'waf=1'; location.reload();</script>",
            burn(1)
        )),
    };
    let _gate = gate.create();
    let _page = server
        .mock("GET", "/?page")
        .match_header("cookie", "waf=1")
        .with_body(format!("<p>the real page</p><script>{}</script>", burn(2)))
        .create();
    let bounds = Bounds {
        cpu: Deadline::on(cpu, Duration::from_millis(EXEC_CPU_MS)),
        net: net(),
    };
    let url = format!("{}/?page", server.url());
    let (code, out) = capture_bounded(&[&url, "--js", "--out", "text"], bounds);
    assert_eq!(code, 0);
    envelope(&out)
}

#[test]
fn a_proof_of_work_that_outruns_its_allowance_is_an_honest_stop() {
    // The challenge allowance is a bound too (js.md §26.7): past it the run
    // stops on `budget`, nothing was minted, and frot says so.
    let v = round(true, CHALLENGE_CPU_MS + 100, 0);
    assert_eq!(v["needs"], serde_json::json!(["human"]));
    assert_eq!(
        v["challenge"],
        serde_json::json!({"declared": "x-amzn-waf-action", "rounds": 0, "passed": false})
    );
    assert_eq!(v["js"]["settled"], false, "{v}");
    assert_eq!(v["js"]["stopped"], "budget", "{v}");
}

#[test]
fn a_declared_challenge_runs_on_its_own_allowance_and_the_page_on_the_ordinary_one() {
    // A challenge that costs more than the ordinary budget, inside its own,
    // is answered — and the page behind it has the ordinary budget whole.
    let v = round(true, CHALLENGE_CPU_MS - 500, EXEC_CPU_MS - 100);
    assert_eq!(v["challenge"]["passed"], true, "{v}");
    assert_eq!(v["out"], "the real page");
    assert_eq!(v["js"]["settled"], true, "{v}");
    // The ordinary budget is not raised: the page that outruns it stops.
    let v = round(true, 100, EXEC_CPU_MS + 100);
    assert_eq!(v["out"], "the real page");
    assert_eq!(v["js"]["stopped"], "budget", "{v}");
}

#[test]
fn an_undeclared_page_and_its_reload_spend_one_ordinary_budget() {
    // No header and no redirect declared anything, so nothing here runs on
    // the challenge allowance: two documents, 600 ms each, one 1 s budget —
    // the second is the one that stops.
    let v = round(false, 600, 600);
    assert_eq!(
        v["challenge"],
        serde_json::json!({"rounds": 1, "passed": true})
    );
    assert_eq!(v["out"], "the real page");
    assert_eq!(v["js"]["stopped"], "budget", "{v}");
}

#[test]
fn the_challenge_allowance_is_five_seconds_of_cpu_and_three_of_network() {
    let clock = Clock::manual();
    let ours = Bounds {
        cpu: Deadline::on(clock.clone(), Duration::from_millis(EXEC_CPU_MS)),
        net: net(),
    };
    let theirs = ours.challenge();
    assert_eq!(theirs.net.left(), Duration::from_millis(CHALLENGE_NET_MS));
    assert_eq!(ours.net.left(), Duration::from_millis(NET_BUDGET_MS));
    theirs.cpu.arm();
    clock.advance(Duration::from_millis(CHALLENGE_CPU_MS - 1));
    assert!(!theirs.cpu.expired());
    clock.advance(Duration::from_millis(1));
    assert!(theirs.cpu.expired());
}

#[test]
fn frot_originates_no_submission() {
    // Only the page's own `fetch`/XHR can issue a POST. A form is never
    // submitted — by `submit()`, `requestSubmit()`, or a dispatched event — and
    // a challenge page that only *contains* one is an honest stop.
    let mut server = mockito::Server::new();
    let _gate = server
        .mock("GET", "/")
        .with_status(202)
        .with_header("x-amzn-waf-action", "challenge")
        .with_body(
            "<form action='/verify' method='post'><input name='token' value='t'>\
             <button type='submit'>Continue</button></form>\
             <script>var f = document.querySelector('form');\
             try { f.submit(); } catch (e) {}\
             try { f.requestSubmit(); } catch (e) {}\
             f.dispatchEvent(new Event('submit'));\
             f.querySelector('button').dispatchEvent(new Event('click'));</script>",
        )
        .expect(1)
        .create();
    let any = mockito::Matcher::Any;
    let post = server.mock("POST", any.clone()).expect(0).create();
    let get = server.mock("GET", "/verify").expect(0).create();
    let (_, out) = capture_bounded(
        &[&server.url(), "--js", "--out", "text"],
        Bounds {
            cpu: Deadline::compute(),
            net: net(),
        },
    );
    post.assert();
    get.assert();
    assert_eq!(envelope(&out)["challenge"]["rounds"], 0);
}
