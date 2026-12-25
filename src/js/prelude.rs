//! The bundled JS prelude (js.md §3) — the web-facing API, written in JS on top
//! of the syscall table so shim breadth grows without widening the Rust
//! interface. `build.rs` includes this file and compiles the concatenation to
//! the bytecode `engine::bytecode` runs before any page script (js.md §27).
//!
//! Coverage note (js.md §3): `cargo llvm-cov` cannot see these JS lines; the
//! prelude is exercised end-to-end by the golden fixture suite (subtask 9). The
//! Rust syscall closures it calls are covered directly in `syscall::tests`.
//!
//! What each module builds is said once, beside its `include_str!` below and
//! in the module's own header — not restated here, where it drifted.

/// **Cite the document, not just the section.** `identity.md` and `js.md` both
/// number their sections 1-13, and the same number means different things in
/// each — §11 is *Residuals* in one and *Non-goals* in the other. A bare `(§11)`
/// once sent an auditing agent to the wrong document and had it report a
/// correctly-declared residual as undeclared (`bl-6438`), so every section
/// reference in this module and the prelude names its file.
///
/// The concatenated prelude source. Each module is an IIFE over `globalThis`, so
/// order matters only where one module extends another's globals: `elem.js`/
/// `elem2.js` (and `doc.js`, `env.js`, `loop.js`) run after `dom.js` because
/// they extend the `document` and `Node` it defines — `elem2.js` after
/// `elem.js`, `doc.js` after `elem2.js` — and `net.js` runs after `events.js`
/// because its XHR uses `g.Event`. `url.js` is standalone, so its place is free.
pub const SOURCE: &str = concat!(
    // brand.js FIRST: the one Function#toString wrapper + branding registry every
    // later module (and the six later capability balls) registers through (§8).
    include_str!("prelude/brand.js"),
    "\n",
    // iterator.js next: replaces the engine's two process-aborting iterator
    // helpers (bl-5249). Needs only brand.js, and must precede any page script.
    include_str!("prelude/iterator.js"),
    "\n",
    include_str!("prelude/console.js"),
    "\n",
    include_str!("prelude/dom.js"),
    "\n",
    // node.js right after dom.js: the members of Node and CharacterData, on
    // the interfaces dom.js builds (bl-78cb); nodedata.js the ones listed last.
    include_str!("prelude/node.js"),
    include_str!("prelude/nodedata.js"),
    // markup.js after dom.js: it owns the HTML-string <-> arena direction pair
    // (`innerHTML`/`outerHTML`) over the Element prototype dom.js defines (bl-273b).
    include_str!("prelude/markup.js"),
    "\n",
    include_str!("prelude/elem.js"),
    "\n",
    include_str!("prelude/elem2.js"),
    include_str!("prelude/reflect.js"), // elem2.js's form-control reflections
    // attr.js (js.md §15): the attribute list beyond get/set — names, toggle,
    // Attr handles — after elem2.js's accessors; attrmap.js `attributes`.
    include_str!("prelude/attr.js"),
    include_str!("prelude/attrmap.js"),
    // DOMTokenList (bl-3a36): classList/relList as the spec-named interface —
    // after elem2.js (extends the same Element prototype), before any reader.
    include_str!("prelude/tokenlist.js"),
    "\n",
    include_str!("prelude/geometry.js"),
    "\n",
    // event.js (the Event interfaces), eventpath.js (the path across shadow
    // trees), events.js (the ONE listener registry and EventTarget, before every
    // module that is one, bl-6438), then the UI events over Event (bl-ff46).
    include_str!("prelude/event.js"),
    include_str!("prelude/eventpath.js"),
    include_str!("prelude/events.js"),
    include_str!("prelude/uievent.js"),
    include_str!("prelude/uievent2.js"),
    // handlers.js (bl-93c8): the on* handlers over that registry, before every
    // module that gives an interface one through `__frot_onevent`.
    include_str!("prelude/handlers.js"),
    "\n",
    // window.js (bl-226d): the Window interface and the named properties
    // object under it; the window inherits the EventTarget trio from here on.
    include_str!("prelude/window.js"),
    "\n",
    // adopt.js (bl-2aaa): another window's node inserted here is adopted —
    // node.js and doc.js call it, so it is in place before any page script.
    include_str!("prelude/adopt.js"),
    "\n",
    // doc.js (bl-6da7): the `document` object's members, split off elem2.js.
    include_str!("prelude/doc.js"),
    "\n",
    // form.js (bl-09c8): document.URL/forms, form owners, form.elements; select.js
    // (bl-425a) select/option; docs.js (§17) second documents; xmlser.js (§22).
    include_str!("prelude/form.js"),
    include_str!("prelude/select.js"),
    include_str!("prelude/docs.js"),
    include_str!("prelude/xmlser.js"),
    "\n",
    // TreeWalker/NodeFilter (bl-b8c0): on the Document prototype doc.js completes.
    include_str!("prelude/treewalker.js"),
    "\n",
    include_str!("prelude/nodeiter.js"), // NodeIterator (bl-33df), on the walker's filter
    include_str!("prelude/range.js"),    // Range (bl-7b6b), on the same Document
    // template.js (js.md §15): HTMLTemplateElement's `content` and its
    // declarative-shadow-root reflections, on the interface dom.js builds.
    include_str!("prelude/template.js"),
    "\n",
    // shadow.js (js.md §15): ShadowRoot, attachShadow and slots, over the
    // arena's shadow roots; after template.js, on the interfaces dom.js builds.
    include_str!("prelude/shadow.js"),
    "\n",
    // cssom.js (js.md §15): constructable sheets and adoptedStyleSheets, on
    // the Document and the ShadowRoot shadow.js builds.
    include_str!("prelude/cssom.js"),
    "\n",
    // The Highlight API, then the CSS object publishing it (bl-07bb); after range.js.
    include_str!("prelude/highlight.js"),
    "\n",
    include_str!("prelude/cssns.js"),
    "\n",
    // The identity surface (bl-3972), derived from __frot_env_profile: after
    // dom.js (extends document/Node), any order among themselves.
    include_str!("prelude/navigator.js"),
    "\n",
    // Permissions API + Notification (bl-1548): coherent presence, no grant. AFTER
    // navigator.js because it extends Navigator.prototype (navigator.permissions).
    include_str!("prelude/permissions.js"),
    "\n",
    include_str!("prelude/screen.js"),
    "\n",
    include_str!("prelude/intl.js"),
    "\n",
    include_str!("prelude/crypto.js"),
    "\n",
    // SubtleCrypto + CryptoKey (bl-0647): the real WebCrypto subset over the
    // `__frot_subtle_*` syscalls. subtlekey.js (CryptoKey, normalization, the
    // error table), subtlealg.js (each algorithm's rules, `bl-db8f`), then
    // subtle.js (the twelve methods). AFTER crypto.js — they add `subtle` to
    // the Crypto.prototype that module builds.
    include_str!("prelude/subtlekey.js"),
    "\n",
    include_str!("prelude/subtlealg.js"),
    "\n",
    include_str!("prelude/subtlepk.js"),
    "\n",
    include_str!("prelude/subtlersa.js"),
    "\n",
    include_str!("prelude/subtle.js"),
    "\n",
    // Worker/SharedWorker (bl-342a): coherent constructor presence, no thread —
    // needs only brand.js, so its position among the identity surface is free.
    include_str!("prelude/worker.js"),
    "\n",
    include_str!("prelude/env.js"),
    "\n",
    // The environment's four ambient objects as interfaces (bl-643d): Storage,
    // Location, History, MediaQueryList. Split out of env.js; after events.js
    // because MediaQueryList inherits its EventTarget.
    include_str!("prelude/envobj.js"),
    "\n",
    include_str!("prelude/url.js"),
    "\n",
    // TextEncoder/TextDecoder (bl-53b7): UTF-8 both ways; position is free.
    include_str!("prelude/encoding.js"),
    "\n",
    // Blob + blob: URLs (bl-78c5): after encoding.js (its UTF-8 codec) and
    // url.js (adds the two statics to `URL`); before formdata.js, which stores
    // a Blob value as one.
    include_str!("prelude/blob.js"),
    "\n",
    include_str!("prelude/loop.js"),
    "\n",
    // requestIdleCallback (bl-b584): over loop.js's timer queue, through the
    // `__frot_idle_hook` seam that module leaves for it.
    include_str!("prelude/idle.js"),
    "\n",
    // PerformanceObserver (bl-b129) on loop.js's `__frot_perf_hook`; User Timing.
    include_str!("prelude/perfobserver.js"),
    include_str!("prelude/usertiming.js"),
    "\n",
    // FileReader + ProgressEvent (bl-8c46): after blob.js (the bytes), events.js
    // (EventTarget, Event) and loop.js (a read is one timer task).
    include_str!("prelude/filereader.js"),
    "\n",
    // Abort surface (bl-e81b): AbortController/AbortSignal over events.js's
    // EventTarget and loop.js's virtual-clock setTimeout.
    include_str!("prelude/abort.js"),
    "\n",
    // Streams (bl-96f7, js.md §16): the core, then its parts, in the order
    // each names; after abort.js and blob.js, before response.js.
    include_str!("prelude/streams.js"),
    include_str!("prelude/streamread.js"),
    include_str!("prelude/streambyte.js"),
    include_str!("prelude/streambyob.js"),
    include_str!("prelude/streamwrite.js"),
    include_str!("prelude/streamwriter.js"),
    include_str!("prelude/streampipe.js"),
    include_str!("prelude/streamiter.js"),
    include_str!("prelude/streamxform.js"),
    // Focus (bl-3a36) and toggle events (bl-ed2e) — after events.js: both
    // dispatch through Node.dispatchEvent.
    include_str!("prelude/focus.js"),
    include_str!("prelude/toggle.js"),
    "\n",
    // Observers (bl-07ab). observer.js is the GENUINE MutationObserver seam: it
    // captures the five raw mutation syscalls and republishes them wrapped, so
    // it must load after every module that calls them by global name at run
    // time (all do — none captures the raw functions) and before page scripts;
    // its notify path uses g.reportError (loop.js). observer2.js is the
    // MutationObserver interface over observer.js's __frot_mo_hook seam (split
    // under the 300-line cap). viewobserver.js is the genuine-initial-delivery
    // IntersectionObserver/ResizeObserver over the §8 geometry syscall,
    // delivering on loop.js's timer queue.
    include_str!("prelude/observer.js"),
    "\n",
    include_str!("prelude/observer2.js"),
    "\n",
    // ce.js (js.md §15) after observer.js: the custom element reactions wrap
    // the same mutation syscalls MutationObserver wraps, and the registry
    // drives the HTML constructors dom.js builds.
    include_str!("prelude/cereact.js"),
    "\n",
    include_str!("prelude/ce.js"),
    "\n",
    // internals.js, facereact.js (js.md §15.6): ElementInternals, after ce.js;
    // then formsubmit.js, a form's reset (formResetCallback) and submission.
    include_str!("prelude/internals.js"),
    "\n",
    include_str!("prelude/facereact.js"),
    include_str!("prelude/formsubmit.js"),
    include_str!("prelude/viewobserver.js"),
    "\n",
    // FormData (bl-6eb9): its multipart serializer net.js takes off the global.
    include_str!("prelude/formdata.js"),
    "\n",
    include_str!("prelude/response.js"),
    include_str!("prelude/net.js"),
    "\n",
    // IndexedDB (bl-8dde): coherent IDBFactory + interface-zoo presence, no
    // persistence. AFTER events.js because IDBVersionChangeEvent subclasses its
    // `g.Event`; open()/deleteDatabase() hand out a permanently-pending request.
    include_str!("prelude/idb.js"),
    "\n",
    // Canvas 2D fingerprint (bl-05e6): a coherent, deterministic simulation.
    // canvaspng.js (the PNG serialiser) first, then canvasexp.js (the two digest
    // expansions a page reads back — the bitmap and the twelve TextMetrics fields —
    // plus the ImageData they arrive in), then canvas.js (the context: state
    // properties, draw API, element bridge, and the digest fold seeded by the
    // profile's fixed `canvasSeed`), then canvaselem.js (getContext/toDataURL on the
    // element). After dom.js (extends Node) and env.js is immaterial — it reads the
    // always-bound profile syscall.
    include_str!("prelude/canvaspng.js"),
    "\n",
    include_str!("prelude/canvasexp.js"),
    "\n",
    include_str!("prelude/canvas.js"),
    "\n",
    include_str!("prelude/canvaselem.js"),
    "\n",
    // Image (bl-1404): what an <img>'s `src` does (imageload.js, bl-91a4 — after
    // observer.js, whose mutation seam it wraps in turn, and loop.js, whose timer
    // driver it runs ahead of), then `new Image()` and the members of
    // HTMLImageElement.prototype over it.
    include_str!("prelude/imageload.js"),
    "\n",
    include_str!("prelude/image.js"),
    "\n",
    // A finished external <script>'s load/error (bl-a86b), fired the way
    // imageload.js fires an image's.
    include_str!("prelude/scriptload.js"),
    include_str!("prelude/rejection.js"), // unhandledrejection (bl-293b): on loop.js's tasks
    // WebGL fingerprint (bl-f624), deterministic: webglpix.js (FNV digest + xorshift bitmap)
    // then webgl.js (WebGL/WebGL2 contexts, masked VENDOR/RENDERER, Mesa/llvmpipe UNMASKED,
    // limits/extensions/precision, readPixels/toDataURL). After canvaselem.js (routes
    // getContext('webgl'…) here) and canvaspng.js (reuses its PNG serialiser).
    include_str!("prelude/webglpix.js"),
    "\n",
    include_str!("prelude/webgl.js"),
    "\n",
    // Web Audio fingerprint (bl-8733), deterministic: audiobuf.js (FNV digest, xorshift
    // FLOAT expansion, branded-class helper), audionode.js (AudioParam, the node zoo,
    // AudioBuffer, factories), audio.js (the contexts; startRendering's buffer is a function
    // of the graph digest). After events.js (OfflineAudioCompletionEvent extends Event).
    include_str!("prelude/audiobuf.js"),
    "\n",
    include_str!("prelude/audionode.js"),
    "\n",
    include_str!("prelude/audio.js"),
    "\n",
    // message.js (bl-0af7): postMessage, MessageChannel, BroadcastChannel —
    // tasks on loop.js's queue; before frame.js, which takes `__frot_loop`.
    include_str!("prelude/message.js"),
    "\n",
    include_str!("prelude/wasm.js"), // WebAssembly (js.md §26): values, calls
    include_str!("prelude/wasmobj.js"), // … Memory, Table, Global
    include_str!("prelude/wasmmod.js"), // … Module, Instance; before frame.js
    // Iframe windows (bl-54ac, js.md §14): after loop.js, whose agent state it
    // hands every window it opens, and dom.js/elem.js (HTMLIFrameElement).
    include_str!("prelude/frame.js"),
    "\n",
    // srcdoc.js (bl-7b86): an <iframe srcdoc> navigates its window in place —
    // after frame.js, whose contentWindow it opens.
    include_str!("prelude/srcdoc.js"),
    "\n",
    // nativebrand.js LAST: sweeps the whole existing web-API surface into the
    // brand registry so no function's toString discloses prelude source (§8).
    include_str!("prelude/nativebrand.js"),
);
