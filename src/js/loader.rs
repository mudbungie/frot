//! ES module resolver + loader over the §6 subfetch cache (js.md §4.1/§6).
//!
//! `type="module"` scripts and their `import` graph resolve and load through the
//! *same* once-then-frozen [`SharedSubfetch`] that `fetch`/XHR and external
//! `<script src>` ride — GET-only, resolved-URL cache key, same-origin header
//! rules, the §6 deadline/byte bounds, remote→local refused. No side channel: a
//! module's bytes come from exactly one subfetch, drawn from the one pool. The
//! deadline check lives in the cache precisely for this path: a module graph is
//! a chain of blocking host fetches the engine interrupt cannot interrupt.
//!
//! Installed on the engine's runtime via rquickjs's `loader` feature
//! ([`Runtime::set_loader`], gated behind that feature — the sole reason the
//! `relative-path` dep rides in; see js.md §1 decision log). No `rquickjs` type
//! escapes `src/js/` (js.md §1): these trait impls live here.

use std::cell::Cell;
use std::rc::Rc;

use rquickjs::loader::{ImportAttributes, Loader, Resolver};
use rquickjs::module::Declared;
use rquickjs::{Ctx, Error, Exception, Module, Result};
use url::Url;

use super::engine::{declare, Engine};
use super::script::document_base;
use super::subfetch::{Outcome, SharedSubfetch};
use super::syscall::SharedDoc;

/// Wire the module loader onto `engine`, resolving and loading through the shared
/// §6 cache. Called once at [`super::Session`] construction, before any module
/// evaluates. `doc` and `page_url` are the document base URL's two facts.
pub fn install(engine: &Engine, subfetch: &SharedSubfetch, doc: &SharedDoc, page_url: &str) {
    let resolver = SubfetchResolver {
        doc: doc.clone(),
        page_url: page_url.to_string(),
    };
    engine.set_loader(
        resolver,
        SubfetchLoader(subfetch.clone(), engine.fetch_failures()),
    );
}

/// Resolve a module specifier against the importing script's base URL (js.md
/// §4.1/§6). A relative reference (`/`, `./`, `../`) or an absolute-URL
/// specifier joins against `base`, the file name of the code that imports: a
/// module's URL (an inline one's document base URL, a dependency's own
/// resolved URL — so nested imports chain correctly) or an external classic
/// script's. Code with no URL of its own — an inline classic script, an event
/// handler attribute, `eval` — carries a name that is not a URL, and its
/// `import()` resolves against the document base URL (`bl-675a`). A *bare*
/// specifier has no import map here, so it is unresolvable exactly as in a
/// browser without one — the `TypeError` Firefox throws, reported and counted
/// as a §10 error rather than being silently guessed at.
struct SubfetchResolver {
    doc: SharedDoc,
    page_url: String,
}

impl Resolver for SubfetchResolver {
    fn resolve<'js>(
        &mut self,
        ctx: &Ctx<'js>,
        base: &str,
        name: &str,
        _attributes: Option<ImportAttributes<'js>>,
    ) -> Result<String> {
        if is_bare(name) {
            // Firefox 153.0esr's own TypeError, word for word (measured, `bl-f92e`).
            return Err(Exception::throw_type(
                ctx,
                &format!(
                    "The specifier \u{201c}{name}\u{201d} was a bare specifier, but was not \
                     remapped to anything. Relative module specifiers must start with \
                     \u{201c}./\u{201d}, \u{201c}../\u{201d} or \u{201c}/\u{201d}."
                ),
            ));
        }
        Url::parse(base)
            .or_else(|_| Url::parse(&document_base(&self.doc.borrow(), &self.page_url)))
            .and_then(|b| b.join(name))
            .map(|u| u.to_string())
            .map_err(|_| Error::new_resolving(base, name))
    }
}

/// A bare specifier is neither a relative reference nor an absolute URL — a
/// browser rejects it without an import map (js.md §4.1).
fn is_bare(name: &str) -> bool {
    !(name.starts_with('/')
        || name.starts_with("./")
        || name.starts_with("../")
        || Url::parse(name).is_ok())
}

/// Load a resolved module URL's source through the once-then-frozen §6 cache,
/// declaring it under its own URL so nested imports resolve against it. A refused
/// or transport-failed fetch, or a non-2xx response, is a load error — surfaced
/// through the §5/§10 unified channel (the importing `import` throws, counted),
/// with sibling scripts continuing — and counted in the engine's
/// [`Engine::fetch_failures`], so a static graph's fetch failure reaches the
/// element as `error`, not the window as an exception (HTML; `bl-f92e`).
struct SubfetchLoader(SharedSubfetch, Rc<Cell<u32>>);

impl Loader for SubfetchLoader {
    fn load<'js>(
        &mut self,
        ctx: &Ctx<'js>,
        name: &str,
        _attributes: Option<ImportAttributes<'js>>,
    ) -> Result<Module<'js, Declared>> {
        // Bind the outcome so the cache borrow is released before `declare`
        // recurses into this loader for the module's own imports (nested graphs).
        let outcome = self.0.borrow_mut().get(name, crate::fetch::Intent::Module);
        let reason = match outcome {
            Outcome::Got(f) if f.ok => return declare(ctx, name, &f.text()),
            Outcome::Got(_) => "module fetch was not ok".to_string(),
            Outcome::Failed(reason) => reason,
        };
        self.1.set(self.1.get() + 1);
        Err(Error::new_loading_message(name, reason))
    }
}

#[cfg(test)]
mod tests;
