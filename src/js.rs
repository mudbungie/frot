//! `--js` capability (Phase 4).
//!
//! The one capability permitted to mutate the DOM: page scripts run in an
//! embedded engine against a facade over the *same* arena everything else
//! reads (single source of truth — no mirror DOM). See `docs/design/js.md`.
//!
//! Layering (js.md §3): [`engine`] is the swappable rquickjs seam; [`syscall`]
//! installs the narrow host-function table over a shared [`Document`];
//! `prelude.rs` lists the JS web-API built on those calls, which `build.rs`
//! compiles to bytecode. No `rquickjs` type
//! escapes `src/js/`, mirroring how no `markup5ever` type leaks past `dom.rs`.

pub mod engine;
mod eventloop;
mod geometry;
mod loader;
mod probe;
mod queue;
mod script;
mod session;
mod subfetch;
mod syscall;
mod wasm;

use crate::dom::Document;
use crate::envelope::JsStop;
use crate::fetch::FetchSession;
use engine::{Deadline, NetBudget};

pub use engine::EvalError;
pub use geometry::StyleSource;
pub use probe::{measure, Measurement};
pub use session::Session;
pub(crate) use subfetch::ScriptBody;
pub use syscall::{Env, Log, Message};

/// The `--js` execution outcome (`docs/design/js.md` §10), which the pipeline
/// maps into the envelope `js` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Scripts that executed (§10 `scripts`); a script that threw still ran.
    pub scripts: u32,
    /// Counted failures (§10 `errors`): throws — from scripts *and* from event-
    /// loop timer callbacks / lifecycle listeners (§5) — unhandled promise
    /// rejections (§10, including refused/failed `fetch`), refused navigations
    /// (the §7/§11 counted no-ops the environment shim tallies), unhandled errors
    /// reported via `reportError`/`window.onerror`/a dispatched window `'error'`
    /// event (§10 — the caught-and-reported failures frameworks like React route
    /// here instead of throwing), plus every external `src` script whose §6
    /// subfetch failed or was non-2xx, which §4.2 skips-and-counts like a failed
    /// stylesheet.
    pub errors: u32,
    /// Which §5 bound ended the run (§10 `stopped`), or `None` when it reached
    /// quiescence within both — script queue *and* settle loop. The run's one
    /// termination fact: [`settled`](Report::settled) is exactly its absence, so
    /// there is nothing to keep in step.
    pub stopped: Option<JsStop>,
    /// How the page's script asked to reload its own document, if it did — a
    /// refused navigation `run.rs` may honour as a re-issue (`challenge.md` §12).
    pub reload: Option<crate::fetch::Reissue>,
    /// The bounded §10 error-message detail behind `errors` (js.md §10): the
    /// first `MESSAGES_MAX` captured `throw` / `report` / `subfetch` messages, in
    /// occurrence order. Captured unconditionally; the pipeline surfaces it only
    /// behind `--js-errors`. Rejections, refused navigations, and timer/
    /// lifecycle-listener throws stay count-only.
    pub messages: Vec<Message>,
}

impl Report {
    /// Whether the run reached §5 quiescence *within* its bounds — i.e. no bound
    /// ended it (§10). Derived, never stored: one fact, one home.
    pub fn settled(&self) -> bool {
        self.stopped.is_none()
    }
}

/// The two §5 bounds one run is spent against, carried as one value because
/// they are one policy: [`EXEC_CPU_MS`](engine::EXEC_CPU_MS) of *CPU* time for
/// frot's own compute, and [`NET_BUDGET_MS`](engine::NET_BUDGET_MS) of *wire*
/// time for §6 network.
///
/// It is a parameter rather than a constant read inside, so a caller that
/// cannot afford a host clock can supply one it controls: the golden fixture
/// suite serves from an in-process mock and takes the network window on a
/// frozen [`Clock::manual`](engine::Clock::manual) (bl-c81a). Explicit through
/// the call signature is the opposite of hidden test-only state — the same
/// posture `run::deliver` already takes with the SIGPIPE disposition.
///
/// One `Bounds` is one **invocation's** allowance. A clone shares both meters,
/// and [`run`] banks what a finished run left, so an invocation that runs two
/// documents — a page whose script asked to reload, then what came back
/// (`challenge.md` §12) — spends one budget across both, never two. The one
/// document that does not draw on it is a *declared* challenge, which runs on
/// [`Bounds::challenge`] (js.md §26.7).
#[derive(Clone)]
pub struct Bounds {
    /// Compute, spent on a CPU clock.
    pub cpu: Deadline,
    /// Network, metered on the clock the page also observes as `Date.now` and
    /// spendable only by real dispatch (`bl-79dc`).
    pub net: NetBudget,
}

impl Bounds {
    /// What every shipping invocation runs under: the two host clocks.
    pub fn shipping() -> Self {
        Bounds {
            cpu: Deadline::compute(),
            net: NetBudget::network(),
        }
    }

    /// The allowance of a document a header or a redirect declared a
    /// challenge (js.md §26.7): its own, on these same clocks, so the page
    /// behind it starts with this invocation's budget whole.
    pub fn challenge(&self) -> Self {
        let ms = std::time::Duration::from_millis;
        Bounds {
            cpu: self.cpu.fresh(ms(engine::CHALLENGE_CPU_MS)),
            net: NetBudget::on(self.net.clock(), ms(engine::CHALLENGE_NET_MS)),
        }
    }
}

/// Run a page's JS against `doc` under the bounded virtual-clock event loop
/// (`docs/design/js.md` §4–§5), returning the post-JS document and the [`Report`].
/// `styles`/`env` seed the geometry cache (§8) and environment shims (§7).
///
/// `bounds` spans the whole run — the script queue *and* the settle loop — the
/// compute window armed once ([`Session::begin`]) and the network budget spent
/// only by real §6 dispatch. The phases run in order (§4.4): the script
/// queue drains, then `DOMContentLoaded`, then `load`, then the virtual-clock
/// settle loop. A budget trip anywhere stops the run and marks it unsettled
/// (§5); a script/callback throw is counted and the run continues.
pub fn run(
    doc: Document,
    styles: StyleSource,
    env: Env,
    fetch: &FetchSession,
    bounds: Bounds,
) -> (Document, Report) {
    let cpu = bounds.cpu.clone();
    let session = Session::with_bounds(doc, styles, env, fetch, bounds.cpu, bounds.net);
    session.begin();
    let report = run_session(&session);
    cpu.bank();
    (session.into_document(), report)
}

/// Drive an already-armed [`Session`] through the whole run (§4–§5), folding the
/// deferred §10 tallies into one [`Report`]. Shared by the shipping [`run`] path
/// and the [`probe::measure`] instrument (distinct from the one-step [`drive`]).
pub(crate) fn run_session(session: &Session) -> Report {
    let mut report = Report {
        scripts: 0,
        errors: 0,
        stopped: None,
        reload: None,
        messages: Vec::new(),
    };
    // Preload-scan (bl-08f6): warm the §6 cache concurrently with the initial
    // external scripts discovered after parse, under the run's armed network
    // deadline and byte pool, so the source-ordered queue below finds each
    // external `src` already frozen instead of blocking on it serially. It only
    // warms statically present scripts — a script a script inserts is fetched
    // when discovered, never speculatively.
    session.warm_initial_scripts();
    let deferred = queue::run_script_queue(session, &mut report);
    if report.settled() {
        eventloop::run(session, deferred, &mut report);
    }
    // Quiescence within bounds is `settled`'s one meaning (§5): the loop can
    // conclude *because* the §6 seam refused dispatch once the run had spent its
    // whole network budget on the wire, while the engine interrupt — firing only
    // between JS instructions, and spending CPU a blocked socket never burns —
    // never tripped. That refusal is a recorded fact, so the driver asks for it
    // rather than measuring at conclusion; and since only real dispatch can spend
    // that budget, `Network` here always names network (bl-79dc).
    report.stopped = report
        .stopped
        .or_else(|| session.refused_network().then_some(JsStop::Network));
    // Fold the deferred §10 tallies into `errors`: refused navigations (counted
    // no-ops), unhandled promise rejections (net after the run's microtasks drain
    // — a late `.catch` un-counts), and unhandled errors the shim reported.
    report.errors += session.denials();
    report.reload = session.reload_asked();
    report.errors += session.rejections();
    report.errors += session.reported_errors();
    let (ran, threw) = session.inserted_tally();
    report.scripts += ran;
    report.errors += threw;
    // The bounded §10 message detail captured across the run (§10).
    report.messages = session.messages();
    report
}

#[cfg(test)]
mod tests;
