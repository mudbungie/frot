//! ES-module evaluation and its §10 rejection accounting (js.md §4.1/§6).
//!
//! The other half of [`Engine`]'s eval surface, split out under the 300-line
//! cap: a module is not a script — it links through the installed loader, it is
//! strict by definition (no mode to choose, unlike a classic script — see
//! [`Engine::eval_script`]), and it *settles* rather than returning, so its
//! outcome is a promise the §10 unhandled-rejection net has to account for.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::Ordering;

use rquickjs::function::This;
use rquickjs::loader::{Loader, Resolver};
use rquickjs::module::Declared;
use rquickjs::promise::{Promise, PromiseState};
use rquickjs::{Ctx, Function, Module, Value};

use super::{caught_text, report, Engine, EvalError};

/// Compile `src` as the module named `name` (its URL) with `import.meta.url`
/// set to that URL, as a browser's module script has it — an external
/// module's own URL, an inline one's document base URL (HTML's "create a
/// JavaScript module script"). The top-level module and every module the
/// loader fetches come through here.
pub(crate) fn declare<'js>(
    ctx: &Ctx<'js>,
    name: &str,
    src: &str,
) -> rquickjs::Result<Module<'js, Declared>> {
    Module::declare(ctx.clone(), name, src).and_then(|module| {
        let meta = module.meta().and_then(|m| m.set("url", name));
        meta.map(|()| module)
    })
}

impl Engine {
    /// Install the ES-module resolver/loader (js.md §4.1/§6) on the runtime — the
    /// `import` graph resolves specifiers and loads source through it. Gated by
    /// rquickjs's `loader` feature; `js::loader` supplies the concrete pair over
    /// the shared §6 subfetch cache, and counts each module fetch that failed in
    /// [`fetch_failures`](Self::fetch_failures). rquickjs types stay inside `src/js/`.
    pub fn set_loader<R, L>(&self, resolver: R, loader: L)
    where
        R: Resolver + 'static,
        L: Loader + 'static,
    {
        self.rt.set_loader(resolver, loader);
    }

    /// The count of module fetches that failed, which the loader keeps: how
    /// [`eval_module`](Self::eval_module) tells a graph that failed to fetch
    /// from one that failed to parse, resolve or link — each throws the same.
    pub fn fetch_failures(&self) -> Rc<Cell<u32>> {
        self.fetch_failures.clone()
    }

    /// Evaluate `src` as an ES module named `name` (its URL, the base every
    /// `import` resolves against, js.md §4.1/§6) inside the current budget
    /// window, then drain microtasks. The whole `import` graph loads
    /// synchronously through the installed loader ([`Engine::set_loader`]), so
    /// a graph that fails throws here, before a promise exists, sibling scripts
    /// continuing. HTML tells the failures apart, and so does this (`bl-f92e`,
    /// measured on Firefox 153.0esr): a module that failed to *fetch* is
    /// [`EvalError::Fetch`] — no exception reaches the page, the element hears
    /// `error` — while a syntax, resolution or link error is reported to the
    /// window like any uncaught exception ([`report`]). Module evaluation is
    /// async by spec — the returned promise settles as its top-level await /
    /// dynamic `import()` drain here and, for timer-bound waits, across the §5
    /// settle loop; however late it rejects, the watcher reports it. A budget
    /// trip anywhere is [`EvalError::Budget`]. `realm` is the frame window it
    /// runs in, `None` the top's (`bl-b34e`).
    pub fn eval_module(
        &self,
        realm: Option<usize>,
        name: &str,
        src: &str,
    ) -> Result<String, EvalError> {
        let (before, fetched) = (self.rejections.get(), self.fetch_failures.get());
        let res = self.realm(realm).with(|ctx| -> Result<(), EvalError> {
            let promise = match declare(&ctx, name, src).and_then(Module::eval) {
                Ok((_, promise)) => promise,
                Err(_) if self.fetch_failures.get() != fetched => {
                    return Err(EvalError::Fetch(caught_text(&ctx.catch())));
                }
                Err(_) => return report(&ctx, ctx.catch()).map_err(EvalError::Exception),
            };
            self.watch_rejection(&ctx, &promise);
            // A module that throws *synchronously* at top level is already rejected
            // here, and quickjs may report that rejection to the tracker more than
            // once. The watcher owns this promise's outcome, so undo the tracker's
            // report for it (nothing else ran between `before` and now) — the watcher
            // reports it exactly once when its reject microtask drains.
            if promise.state() == PromiseState::Rejected {
                self.rejections.set(before);
            }
            Ok(())
        });
        self.drain_jobs();
        if self.tripped.load(Ordering::Relaxed) {
            Err(EvalError::Budget)
        } else {
            res.map(|()| String::new())
        }
    }

    /// Attach a rejection watcher to a module evaluation promise (js.md §10). As a
    /// handler it keeps the promise's *own* rejection out of the unhandled-
    /// rejection tracker; its reject arm is HTML's: the evaluation's error — a
    /// top-level throw, a dependency's, a rejected top-level await — is reported
    /// to the window ([`report`]) and, unless a handler canceled it, counted as a
    /// `throw` with its message through the report syscall
    /// (`__frot_report_error`), exactly once, whenever it settles (inline, or
    /// later across the §5 loop) — the same text a classic script's throw has.
    fn watch_rejection<'js>(&self, ctx: &Ctx<'js>, promise: &Promise<'js>) {
        let on_reject = Function::new(ctx.clone(), |ctx: Ctx<'js>, v: Value<'js>| {
            if let Err(text) = report(&ctx, v) {
                let count = ctx.globals().get::<_, Function>("__frot_report_error");
                let _ = count.and_then(|f| f.call::<_, ()>((text, "throw")));
            }
        })
        .expect("module rejection watcher");
        let noop = Function::new(ctx.clone(), || {}).expect("module settle noop");
        promise
            .then()
            .and_then(|t| t.call::<_, ()>((This(promise.clone()), noop, on_reject)))
            .expect("attach module rejection watcher");
    }

    /// Net unhandled promise rejections observed so far (§10). A late `.catch`
    /// un-counts an earlier report, so the net never ends negative in practice;
    /// it is clamped at zero and reported as a `u32`.
    pub fn rejections(&self) -> u32 {
        self.rejections.get().max(0) as u32
    }
}
