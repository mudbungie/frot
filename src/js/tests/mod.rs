//! JS-layer tests, split to stay under the 300-line source cap: [`facade`]
//! guards the prelude web-API over the syscalls (Node/Element/Document, console,
//! geometry, the script queue), [`evloop`] the bounded virtual-clock event loop
//! (§5). Prelude JS lines are not `llvm-cov` visible; these guard the facade and
//! loop end-to-end until the golden fixture suite (4.9) owns them.

use std::time::Duration;

use super::engine::{Clock, Deadline, NetBudget, EXEC_CPU_MS, NET_BUDGET_MS};
use super::{run, Bounds, Env, Report, Session, StyleSource};
use crate::dom::Document;
use crate::fetch::FetchSession;

mod anchor;
mod argc;
mod assign;
mod attr;
mod audioctx;
mod blob;
mod boolset;
mod brandck;
mod byname;
mod clock;
mod clsws;
mod composed;
mod cssns;
mod cssom;
mod currentscript;
mod customel;
mod delegates;
mod dispatch;
mod docnode;
mod docs;
mod domex;
mod domiface;
mod domrect;
mod encoding;
mod envgold;
mod equal;
mod evloop;
mod evparse;
mod facade;
mod file;
mod filereader;
mod focus;
mod focusev;
mod focusmove;
mod form;
mod formattr;
mod formsubmit;
mod fragctx;
mod fragment;
mod frame;
mod framelife;
mod handlers;
mod hidden;
mod idle;
mod image;
mod imagefetch;
mod imageload;
mod imagesource;
mod inserted;
mod internals;
mod isforgive;
mod iterator;
mod lookup;
mod message;
mod named;
mod net;
mod netbudget;
mod newrequired;
mod nodeiter;
mod ns;
mod offsetparent;
mod perf;
mod persona_gold;
mod popattr;
mod range;
mod receiver;
mod reflect;
mod scriptmode;
mod scriptprops;
mod selbad;
mod select;
mod selesc;
mod selrecover;
mod sethtml;
mod shadow;
mod sheetbrace;
mod slotchange;
mod srcdoc;
mod streams;
mod subtle;
mod supopen;
mod template;
mod title;
mod tokenset;
mod traverse;
mod treewalker;
mod uievent;
mod untilfound;
mod usertiming;
mod validity;
mod wasm;
mod webkitmatch;
mod window;
mod winmembers;
mod writable;
mod xmlerr;

fn test_env() -> Env {
    Env {
        url: "https://example.com/".into(),
        stands_for: None,
        user_agent: "frot-test/1".into(),
        accept_language: "en-US,en;q=0.5".into(),
        images: false,
        referrer: String::new(),
    }
}

/// The shipping bounds measured on *frozen* manual clocks (bl-1e54/bl-8dc0):
/// nothing the test never advances can expire, and a dispatch measured on a
/// frozen clock costs nothing, so neither §5 bound can be spent by a loaded
/// host. Two separate clocks, because the two bounds are two resources and a
/// test may drive them apart.
fn frozen_bounds() -> Bounds {
    Bounds {
        cpu: Deadline::on(Clock::manual(), Duration::from_millis(EXEC_CPU_MS)),
        net: NetBudget::on(Clock::manual(), Duration::from_millis(NET_BUDGET_MS)),
    }
}

fn sess(html: &str) -> Session {
    let bounds = frozen_bounds();
    Session::with_bounds(
        Document::parse(html),
        StyleSource::Bare,
        test_env(),
        &FetchSession::new(Vec::new()),
        bounds.cpu,
        bounds.net,
    )
}

/// Drive a page with the shipping bounds measured on *manual* clocks (bl-1e54).
/// These tests assert what the run produced — DOM effects, counts, `settled` —
/// never how long it took, so a host clock only exposed them to the host: under
/// contention the same work costs more elapsed time, a §5 window expires mid-run,
/// and a correct engine reports unsettled. Frozen clocks the test never advances
/// remove that input; the budget-trip tests below keep a real CPU clock, because
/// there the compute budget *is* the subject.
fn drive(html: &str) -> (Document, Report) {
    drive_env(html, test_env())
}

/// Drive a page whose §6 subfetches resolve against `url` — used by the external-
/// `src` path, where a `file://` base with an absent sibling fails deterministically
/// and offline (the repo test rule: never touch the real network).
fn drive_at(html: &str, url: &str) -> (Document, Report) {
    drive_env(
        html,
        Env {
            url: url.into(),
            stands_for: None,
            user_agent: "frot-test/1".into(),
            accept_language: "en-US,en;q=0.5".into(),
            images: false,
            referrer: String::new(),
        },
    )
}

/// [`drive`] with a caller-supplied [`Env`] — the golden persona gate drives the
/// real wire UA through here rather than the test stub.
fn drive_env(html: &str, env: Env) -> (Document, Report) {
    run(
        Document::parse(html),
        StyleSource::Bare,
        env,
        &FetchSession::new(Vec::new()),
        frozen_bounds(),
    )
}

/// Drive a page with a tight *CPU* budget so budget-trip paths resolve fast and
/// deterministically (the 4.1 spike's short-budget pattern): a spinning script
/// burns CPU, so the real production clock trips it without any host dependence.
fn drive_bounded(html: &str, budget_ms: u64) -> (Document, Report) {
    run(
        Document::parse(html),
        StyleSource::Bare,
        test_env(),
        &FetchSession::new(Vec::new()),
        Bounds {
            cpu: Deadline::on(Clock::cpu(), Duration::from_millis(budget_ms)),
            net: NetBudget::network(),
        },
    )
}

/// A probe measured on Firefox 153.0esr (identity.md §3.19 rig): `probe` run
/// as a page script over `page` in frot, its answers read back from
/// `<html data-out>` and compared with `capture`, Firefox's. Answers the keys
/// frot answers otherwise, each with both answers — save where `declared`
/// names the key with what frot answers instead, a declared residual.
fn firefox_misses(
    page: &str,
    probe: &str,
    capture: &str,
    declared: &[(&str, &str)],
) -> Vec<String> {
    misses(
        &answers(page, probe, "https://example.com/").0,
        capture,
        declared,
    )
}

/// What `probe`, run as a page script at the end of `page` loaded from `url`,
/// hands `resolve`; and the run's report.
fn answers(page: &str, probe: &str, url: &str) -> (serde_json::Value, Report) {
    let page = page.replace(
        "</body>",
        &format!(
            "<script>var resolve=function(o){{document.documentElement\
             .setAttribute('data-out',JSON.stringify(o))}};\n(function(){{{probe}\n}})()</script></body>"
        ),
    );
    let (doc, report) = drive_at(&page, url);
    let html = doc.find_by_tag("html")[0];
    let out = doc.element(html).and_then(|el| el.attr("data-out"));
    (serde_json::from_str(out.unwrap()).unwrap(), report)
}

/// What `probe`, evaluated in `s` — no event loop, so no task runs, only the
/// microtasks each evaluation ends with — hands `resolve`.
fn eval_answers(s: &Session, probe: &str) -> serde_json::Value {
    let run = format!("var __r;(function(){{var resolve=function(o){{__r=o}};{probe}\n}})()");
    s.eval(&run).unwrap();
    serde_json::from_str(&s.eval("JSON.stringify(__r)").unwrap()).unwrap()
}

/// The keys of `capture` that `got` answers otherwise, each with both answers
/// — `declared` naming a key with the answer frot gives instead, as text (a
/// string as itself, any other value as JSON).
fn misses(got: &serde_json::Value, capture: &str, declared: &[(&str, &str)]) -> Vec<String> {
    let want: serde_json::Value = serde_json::from_str(capture).unwrap();
    let text = |v: &serde_json::Value| v.as_str().map_or_else(|| v.to_string(), str::to_string);
    want.as_object()
        .unwrap()
        .iter()
        .filter(|(k, v)| match declared.iter().find(|d| d.0 == k.as_str()) {
            Some(d) => text(&got[k.as_str()]) != d.1,
            None => got[k.as_str()] != **v,
        })
        .map(|(k, v)| format!("{k}:\n  got  {}\n  want {v}", got[k.as_str()]))
        .collect()
}
