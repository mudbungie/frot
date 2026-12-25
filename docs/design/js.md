# JS execution design (Phase 4)

Living design for frot's `--js` capability. Scope-setting document: it decides
the engine, the DOM binding architecture, the execution semantics (event loop,
timers, budgets), the network and persistence policy, the honest-signal story,
and the non-goals *before* any JS code exists. It fits inside `VISION.md`
("Phase 4 — JavaScript", principle 1 "stateless per process", principle 5
"honest signals", principle 6 "elegance over completeness") and extends the
as-built patterns in `ARCHITECTURE.md`. When code and this doc disagree, fix
whichever is wrong.

## The one-sentence shape

`--js` is the one capability permitted to mutate the DOM: page scripts run in
an embedded engine against a handle-based facade over the *same* arena
everything else reads (single source of truth — no mirror DOM), under a
bounded, virtual-clock event loop; when execution settles, the rest of the
pipeline — needs detection, CSS, layout, views — consumes the post-JS document
exactly as it consumes a static one.

## 1. Engine choice

**Decision: `rquickjs` (Rust bindings to the maintained `quickjs-ng` fork).**
Boa was the pure-Rust contender; rquickjs wins on every load-bearing criterion
(surveyed 2026-07; the spike, subtask 1, re-validates before code lands):

> **Spike result (2026-07-08, bl-b5df) — non-falsifying; rquickjs confirmed.**
> The seam landed at `src/js/engine.rs` (rquickjs 0.12, `default-features =
> false` so no `allocator` feature — the default C allocator, per the caveat
> below). All four §1 primitives proven by test: `eval`; the wall-clock
> interrupt handler stops `while(true){}` inside a 20 ms budget; the
> `set_memory_limit` cap throws on a 256 MiB allocation under an 8 MiB heap
> (the caveat holds — the limit **is** enforced on the default allocator); and
> the host-driven job queue drains a `Promise.then` microtask. A real
> `react.production.min.js` UMD bundle parses and runs (`React.createElement`/
> `useState` become functions), needing only a `self` → global alias (subtask
> 8). **Static musl build proven:** `x86_64-unknown-linux-musl` links a fully
> static, stripped binary and the engine test suite passes when run under it —
> vendored quickjs-ng C via `cc`, no cmake/bindgen/system dep (build host needs
> the `musl-tools` cross-cc `x86_64-linux-musl-gcc`; note for CI/subtask 10).
> **Binary delta (corrected):** the reachable-code delta is **+1.18 MiB → 4.59
> MiB** total (the ~+0.8 MB / 4.3 MiB estimate below undercounted `Context::full`
> intrinsics), still comfortably inside the 5–15 MB VISION envelope.

- **Bounding primitives exist — this is the disqualifier.** rquickjs's sync
  `Runtime` has `set_interrupt_handler` (periodic callback → wall-clock
  budget), `set_memory_limit`, `set_max_stack_size`, and a host-driven job
  queue (`execute_pending_job`) — exactly §5, at the engine level. Boa has
  **no interrupt hook and no memory limit at all** (only stack/recursion/
  loop-iteration `RuntimeLimits`); its maintainer confirms no timeout
  termination exists (boa-dev/boa discussion #3238). Untrusted page scripts
  cannot be bounded on Boa today.
- **Real-world robustness.** quickjs-ng passes near-100% of test262 for its
  ES2025 feature set including Annex B (legacy web compat — jQuery-era code);
  AWS LLRT is built on rquickjs and runs server-rendered React in production.
  Boa is at 94.12% test262 (v0.21) with no published evidence of running
  framework bundles. Interpreter-class speed (~6–7× Boa in the 2025 V8-suite
  benchmark, sub-ms runtime startup) is ample for page-init scripts.
- **Size.** Measured: ~+0.8 MB over baseline (vs ~+4.2 MB for Boa); frot goes
  ~3.5 → ~4.3 MB, comfortably inside the 5–15 MB VISION envelope.
- **The C precedent.** frot chose rustls to avoid C TLS; this is not that.
  The rustls choice avoided *system-library linkage and build fragility*
  (OpenSSL). quickjs-ng is vendored C compiled by the `cc` crate with
  pregenerated bindings — no cmake, no bindgen, no system dep, no dynamic
  linkage; `*-linux-musl` is a CI-tested target, so the static binary holds.
  The `~/AGENTS.md` escalation rule for C dependencies is discharged by this
  document plus the spike's static-build proof. Caveat carried into the
  spike: `set_memory_limit` is a no-op under rquickjs's custom-allocator
  features — stay on the default C allocator.

**Rejected:** Boa (pure-Rust purity play; unbounded execution is
disqualifying — the only credible fallback if the C dependency ever becomes
untenable, hence the engine seam below), `v8`/`mozjs` (~35–50 MB + C++
toolchain — size non-starters), quickjs-rusty (same engine, smaller
ecosystem than rquickjs), Nova/Kiesel/LibJS/Brimstone (immature or unbindable),
Duktape/mujs/JerryScript (ES5/ES2015-era — cannot parse modern bundles).

All engine types stay behind `src/js/engine.rs`; nothing outside `src/js/`
names an rquickjs type, mirroring how no `markup5ever` type leaks past
`dom.rs`. The engine is swappable without touching the shim.

## 2. The mutation exception

`ARCHITECTURE.md`: capabilities produce side tables and never mutate the DOM —
"`--js` (which genuinely mutates) will be the deliberate exception that has to
say so." This section says so, with rules that keep the damage contained:

- **The arena stays the one document** *(2026-11-29: the one page — a
  document a script makes is one more parentless node of the same arena,
  §17)*. JS never holds a copy of the DOM; it
  holds opaque integer handles (`NodeId`s). Every read and write goes through
  the syscall layer (§3) to the arena. Two representations of one fact would
  drift; there is one representation. The JS object a page holds for a node
  — its *wrapper* — carries only that id, and each node has exactly one
  (`bl-78cb`): ids are stable forever and a node's kind never changes, so the
  wrapper is made at the first read and found again, which is what makes
  `el === el` true and keeps a property a page sets on a node. Its prototype
  is the interface Firefox gives that kind of node (identity.md §3.21).
- **The document is node 0 of the arena** (`Document::ROOT`, `bl-196a`). Its
  children are the top-level nodes — `roots()` is that list, not a second one
  — and a top-level node's parent is it, so no read or write needs a
  "document" case: a syscall is handed its id. A node with no parent is a
  detached one. The views walk from `roots()` and never enter it.
- **Mutation is append + relink.** `Document` gains mutation ops:
  `create_element`, `create_text`, `set_attr` / `remove_attr`, `set_text`,
  `insert_child` (positioned by a *reference sibling*, as `insertBefore` is —
  never by an index, which the relink's own unlink would invalidate, bl-ae88;
  `None` appends), `detach`. `insert_child` refuses, before it moves anything,
  an insertion the tree cannot hold — a node under its own descendant, a
  second element under the document, a child under a text node — and returns
  the reason (`src/dom/hierarchy.rs`; the rules and messages are measured,
  identity.md §3.21). A **fragment** is an arena node too (`bl-de06`): a
  parentless holder that is never linked — inserting one moves its children —
  and `parse_fragment` returns one. The arena `Vec` is
  append-only; `detach` unlinks a node from its parent, the entry stays in the
  arena. **`NodeId`s are stable forever**, so `NodeId`-keyed side tables stay
  parallel and detached subtrees are simply never reached by `walk`.
- **A generation counter** on `Document` increments on every mutation. Styles
  and Layout computed mid-execution (§8) are cached per generation and
  invalidated by the next mutation. After settle, the pipeline computes them
  once more on the final generation, as today.
- **Mutation ends at settle.** Views still receive `&Document` — immutable.
  The mutable window is exactly the JS phase.

## 3. Binding architecture — narrow syscall table, JS prelude

Two layers, one narrow interface:

- **Rust "DOM syscalls"** — a small host-function table (~20 ops), each a
  function over `(&mut Document, ...)` or the side tables: node queries
  (kind/tag/attr/text/parent/children), the §2 mutations, fragment parsing
  (`innerHTML` runs the html5ever *fragment* parser through the same absorb
  path), selector matching (reusing `css::selector` — the CSS subset engine is
  the single source of selector semantics for both the cascade and
  `querySelector`), geometry (§8), subfetch (§6), the static environment facts
  §7 derives from (the UA string, the final URL, the viewport width, and the
  refused-navigation count), the executing `<script>` (§4.1
  `document.currentScript`), and console logging. This table is the **entire**
  Rust↔JS surface.
- **A bundled JS prelude** (`src/js/prelude/*.js`, concatenated by
  `src/js/prelude.rs`, compiled to QuickJS bytecode at build time and embedded
  as that bytecode, §27; run before any page script) implements the web-facing
  API on top of the syscalls: `Node`/`Element`/`Document` prototypes,
  `querySelector(All)`, `getElementById`, `innerHTML`/`textContent`,
  `addEventListener`/`dispatchEvent`, timers, `fetch`/`XMLHttpRequest`,
  storage, `navigator`/`location`/`matchMedia`. Shim breadth grows in JS
  without widening the Rust interface.

Consequences of the repo's hard rules:

- **≤300 lines applies to prelude files too** — hence a `prelude/` directory
  of concatenated modules, not one giant file. *Enforced* only since 2026-08-12
  (bl-6da7): the cap's callers both swept `git ls-files '*.rs'`, so this rule
  was a claim in this document and nothing else, and `elem2.js` was over it.
  The swept set now has one home, `scripts/source-files.sh`, and covers every
  language frot is written in.
- **Coverage:** `cargo llvm-cov` cannot see JS lines. The syscall layer gets
  100% Rust coverage as usual; the prelude is exercised by the golden fixture
  suite (subtask 9), which is the test regime VISION principle 7 demands
  anyway.
- `querySelector` accepts exactly the selector grammar `css::selparse`
  supports; an unsupported selector **throws** — Firefox's `SyntaxError`
  DOMException naming the member, §23 — (a counted error, §10) rather
  than silently matching nothing.
- **A reflected attribute IS an accessor over the attribute** (bl-d313, found
  live on `mdn.github.io/js-examples/module-examples/`: `divWrapper.id =
  'myCanvas'`, the plainest line in the basic-modules example, threw). Getter-
  only reflections are not a smaller shim, they are a *wrong* one: ES modules
  are strict, so the assignment is a TypeError that kills the module before it
  renders, and since bl-0679 a classic script instead loses the write in
  silence. So the whole DOM-string family — `id`, `className`, `rel`, `type` —
  comes from **one maker** (`reflectString` in `elem.js`, shared with `reflect.js`
  as the non-enumerable `__frot_reflect`, the seam `__frot_brand`/`__frot_iface`
  already use), and `href`/`src` from its resolving sibling `reflectUrl`. The
  getter reads the attribute (`''` when absent, as WebIDL requires); the setter
  writes it through the very syscall `setAttribute` uses, so `el.id = x` and
  `el.setAttribute('id', x)` are indistinguishable and there is still exactly
  one home for the fact: `getElementById`, the selector engine, the views'
  serialization and the generation counter that invalidates the §8 style/layout
  cache all see the write at once. Nothing is indexed by id — `getElementById`
  is a selector query over the one arena — so duplicate ids resolve in document
  order for free.
- **`HTMLElement.hidden` is the boolean reflection plus `until-found`**
  (`bl-ee63`, measured on Firefox 153.0esr, `js/tests/hidden/`). The getter
  answers `'until-found'` when the attribute is that in any case, else
  whether it is present. The setter takes WebIDL's
  `(boolean or unrestricted double or DOMString)?`: a boolean or number as
  it is, any other non-null value as its string (a symbol throws), then
  `until-found` in any case writes `until-found`, and the rest goes to
  `reflect.js`'s one boolean reflection, `reflectBool`: falsy (`false`, `0`,
  `NaN`, `''`, `null`, `undefined`, `[]`) removes, anything else writes the
  attribute empty (`hidden=""`), as Firefox does. `reflectBool` is the
  prelude's one boolean reflection (`__frot_reflect_bool`): `disabled`,
  `open`, `defaultChecked`, `defaultSelected`, `hidden`, a dialog's `open`, a
  template's and a script's flags all ride it (`bl-5e8c`; until then it wrote
  the attribute's name, `disabled="disabled"`; probe `js/tests/boolset/`). Layout reads the
  attribute, so a script-hidden element now leaves the views; `until-found`
  keeps the box and skips only its contents, as in Firefox (`bl-e2a5`; layout.md, the UA
  sheet's attribute rules).
- **`[PutForwards]` is delegation, not reflection** (bl-273b). `style` and
  `classList` are the same *bug* as `id` — getter-only, so the write was a
  silent no-op — but they are not the same *rule*: WebIDL
  `[PutForwards=cssText]` / `[PutForwards=value]` define `el.style = 'color:red'`
  as `el.style.cssText = 'color:red'` and `el.classList = 'a b'` as
  `el.classList.value = 'a b'`, with the object the getter returns unchanged
  (Chrome 139). So they come from a second maker beside `reflectString`, not
  from it: `putForwards(get, prop)` in `elem.js`, shared with `tokenlist.js`'s
  `classList`/`relList` over the `__frot_forwards` seam. The fact still has one
  home — the attribute the forwarded-to object is a live view over — and
  `relList`, honestly `undefined` off link/a/area/form, has nothing to forward
  to there, exactly as a browser has no accessor there at all.
- **`innerHTML`/`outerHTML` are two directions of one fact, over one
  serializer** (`markup.js`, bl-273b). The old `outerHTML` getter was
  `'<' + tag + '>' + inner + '</' + tag + '>'`: it serialized **no attributes**,
  so `<div id=x class=y>` read back as `<div>` and the commonest shape there is
  — `el.innerHTML = el.innerHTML + row` — silently deleted every attribute in
  the subtree while the page still looked rendered (VISION principle 5). One
  serializer now answers both, following WHATWG HTML §13.3 and verified against
  Chrome 139 byte for byte: attributes in arena order, `&`/`<`/`>`/U+00A0
  escaped (plus `"` inside a value), void elements with no end tag, raw-text
  elements (`script`/`style`/…) unescaped, comments as themselves. It reads the
  arena through the same syscalls everything else does and caches nothing.
  Writing `outerHTML` replaces the element in its parent — each parsed node
  inserted before it, a reference sibling and never an index (bl-ae88), then the
  element detached, so the empty string is not a special case. A parentless
  element throws `NoModificationAllowedError`: browsers reach the Document node
  and swap the documentElement, and the arena has no document node (§2), so the
  **one declared divergence** here is that `document.documentElement.outerHTML =
  …` throws instead of replacing the root — loudly, not silently. *(2026-11-24, `bl-538f`: the fragment parser now gets the
  context element HTML names — the element for `innerHTML` (a shadow root's
  host), the parent for `outerHTML`, a `<body>` for a fragment parent — so a
  `<title>`/`<textarea>` keeps markup as RCDATA text, `<style>`/`<script>`/
  `<xmp>`/`<iframe>`/`<noembed>`/`<noframes>`/`<noscript>`/`<plaintext>` as
  raw text, and a `<table>`/`<tbody>`/`<select>` parses its rows/options;
  `insertAdjacentHTML` is built on the same rule. 32 answers matched against
  Firefox 153.0esr in `src/js/tests/fragctx/`.)*
- **`document.body` is writable, and replacement is one primitive** (bl-273b).
  The setter is `replaceChild` under a type rule: a value that is not a `body`
  or `frameset` throws `HierarchyRequestError` (getter-only had swallowed both
  the swap and the type error), and the getter matches the same pair, since
  "the body element" is the first body *or frameset* (HTML §3.1.5).
  `Node.replaceChild` is that one primitive, taking the reference from the
  replaced child's **next sibling before the removal** — the spec's own rule,
  which makes `document.body = document.body` the general path rather than a
  guarded special case. It throws `NotFoundError` rather than silently
  relocating a node that was never a child.
- **A comment's `textContent` is its own data** (DOM §4.4, bl-273b): the one
  arm in `Document::text_content` that a comment asked about *itself* needs.
  Without it every JS door onto a comment (`textContent`, `nodeValue`, `data`)
  read `''` and the serializer wrote `<!---->`, deleting the one thing the node
  is. An element's `textContent` still skips the comments among its descendants.
- **DOM collections are the spec-named interfaces** (bl-e5c3, found live: a
  bundle ran `NodeList.prototype.forEach = Array.prototype.forEach` at init
  and died on an undefined `NodeList`). One invariant, one maker (`dom.js`):
  every collection a query returns is an instance of the interface the web
  spec names for it — `childNodes`/`querySelectorAll`/`getElementsByName` a
  `NodeList`; `children`/`getElementsByTagName`/`getElementsByClassName` and
  the document's `images`/`links`/`forms`/`scripts` an `HTMLCollection` —
  never a bare `Array`. Both prototypes are WebIDL-shaped
  the way Gecko exposes them (`new` throws Illegal constructor, `length` is a
  prototype accessor, the iteration methods ARE the `Array.prototype` ones),
  and instances are snapshots of wrapped nodes: like every wrapper, they cache
  no arena state. The env-contract fixture pins the whole surface.
- **Two ES iterator helpers are frot's, not the engine's** (bl-5249, found
  live on astro.build: `qsa('.integration-tab').values().find(…)`).
  quickjs-ng's C `Iterator.prototype.find` and `.filter` never release a value
  their predicate *rejects*, so every skipped object stays referenced and
  engine teardown aborts the whole process — `JS_FreeRuntime: Assertion
  list_empty(&rt->gc_obj_list) failed`, SIGABRT, no envelope, in violation of
  the one-envelope contract. A leaked reference cannot be freed from outside
  the engine and the assertion is not ours to silence (turning it off only
  trades the abort for a panic reclaiming the arena, `session.rs`). Upstream
  fixed `find` in quickjs-ng 0.16.0, but rquickjs ships 0.15.1 and a git pin
  does not survive `cargo publish` (the registry substitutes the released
  crate, restoring the crash in the *published* frot), so
  `prelude/iterator.js` composes those two out of the sibling helpers that are
  free of these leaks: `find` is a `some` that keeps the value it stopped on,
  `filter` a `flatMap` yielding one value or none. Laziness, `next` caching,
  iterator closing (including at suspended start and on a non-callable
  predicate, ES2026 §27.1.3.3.4–.5), and the `Iterator Helper` shape stay the
  engine's; the two are captured *before* the swap and applied reflectively, so
  a page overriding `some`/`flatMap` redirects only its own calls, and they are
  concise methods — non-constructible like the built-ins — branded native like
  the rest of the prelude. Every other helper is untouched, and the file goes
  away when rquickjs ships a quickjs-ng with the `filter` free too. The pin is
  a **process-boundary** test (`tests/binary.rs`), because in-process the run
  completes and only teardown fails.
- **Token lists are spec-named DOMTokenList instances** (bl-3a36, found live:
  the `vite:build-import-analysis` modulepreload polyfill that every Vite
  production build inlines at module top level runs
  `link.relList.supports("modulepreload")` and, absent `relList`, falls through
  to a then-absent `MutationObserver` (genuine since `bl-07ab`, §7) — the
  module rejects, a
  count-only §10 error, so `--js-errors` showed `errors: 1, messages: []`).
  Same maker discipline as the collections above, one file (`tokenlist.js`):
  `classList` and `relList` are both live views over their backing attribute
  (no cached state), WebIDL-shaped as Gecko exposes them (Illegal constructor,
  prototype `length`/`value` accessors, live indexed access, the iteration
  methods ARE the `Array.prototype` ones). `supports()` answers from the
  Firefox 140.12.0esr supported-token tables (measured on the then-pinned line;
  not re-read for the 153esr re-pin — `bl-b128`) (Gecko
  `HTMLLinkElement.cpp` `SUPPORTED_REL_VALUES_BASE` plus the default-on
  `manifest`/`modulepreload` prefs; `Element.cpp` `sAnchorAndFormRelValues`
  for a/area/form), and throws the coherent TypeError for `class`, which
  defines no supported tokens — Firefox 153.0esr's words, `DOMTokenList.supports:
  i attribute of <class> does not define any supported tokens` (element, then
  attribute, as it prints them). `relList` exists only where Firefox has it
  (link/a/area/form) — elsewhere it stays undefined so feature detection is
  honest. **A token list is an ordered set** (DOM §7.1, `bl-3e27`): the
  attribute split on ASCII whitespace with duplicates dropped, so
  `class="a a b"` has `length` 2 and `item(1)` `b`; `value` stays the raw
  attribute. `add`, `remove`, `toggle` and `replace` check every token
  argument first — empty throws `SyntaxError` (`DOMTokenList.add: The empty
  string is not a valid token.`), ASCII whitespace `InvalidCharacterError`
  (`… The token can not contain whitespace.`), by `__frot_domerror`, nothing
  written — then write the set back serialized (`remove('b')` on `a  a b`
  leaves `a`; even `remove('z')` normalizes to `a b`), except that an empty
  set never creates an absent attribute. `replace` turns the first instance
  of either token into the new one and drops the rest (`a b a c`,
  `replace('a','c')` → `c b`), and changes nothing when the old token is
  absent. `contains` checks nothing. Probe `js/tests/tokenset/`; until this
  landed the list kept duplicates and wrote any token unchecked.
- **Element/document breadth from the modern-bundle field trial** (bl-3a36 —
  each item below was absent and killed a deployed React app inside library
  code, so the fix is the general surface, not a per-page shim):
  `document.createElementNS` and the `*AttributeNS` trio (React/Vue create
  every SVG element through them; the arena stores local names — the parser
  already flattens foreign content the same way — so the namespace argument is
  honestly dropped, and attribute reads normalize to the arena's lowercase
  names so SVG camelCase round-trips); `closest`/`getRootNode` (no shadow DOM,
  §11: connected roots to the document, detached to the subtree top —
  *superseded 2026-11-24, §15: a node in a shadow tree roots at its shadow
  root, and `{composed: true}` continues through the host*);
  live `nextSibling`/`previousSibling`; the ParentNode/ChildNode mixin
  `append`/`prepend`/`remove`; the form-control interface prototypes
  (`HTMLInputElement`/`HTMLTextAreaElement`/`HTMLSelectElement`) carrying the
  same reflection descriptors as the nodes (Radix-style libraries call
  `getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set`); and a
  **constructible** `new DocumentFragment()` returning a real fragment
  (an arena node since `bl-de06`) with `ownerDocument`/`insertBefore`/`removeChild` (React portals
  into fresh fragments and reaches the document through the container) — an
  **EventTarget** like every node (bl-e81b, §7: React listens on every portal
  container, and a missing `addEventListener` mid-render corrupts React's
  unwind); and
  `rel`/`href` reflection (`bl-07ab`: MutationObserver's flagship consumer —
  the Vite modulepreload polyfill — reads `link.rel`/`link.href` off observed
  records; `href` reflects resolved against the document base URL — the
  first `<base href>`, else the document URL — as Firefox's getter does;
  `src`, `currentSrc` and the image request resolve the same way, `bl-b1f8`).
  The
  env-contract fixture pins all of it.
- **Comments are real arena nodes** (bl-79db, found live: the Vue 3.5 TodoMVC
  deployment mounted, settled with `errors: 0`, and rendered nothing). The
  invariant: every node a script can hold is a genuine arena node whose
  insertion rides the §2 syscalls — no host-side fakes, no silently dropped
  inserts. `createComment` was a fake `{nodeType: 8, _id: -1}` object that
  `appendChild`/`insertBefore` no-opped on, and frameworks use comments as
  **anchors**: Vue's RouterView at start-location mounts a comment
  placeholder, then the router-ready patch computes its container as
  `parentNode(placeholder)` — undefined on a fake, so the patch threw inside
  Vue's scheduler, whose production error path is `console.error` (recorded,
  never counted — see §10). One arena kind the parser already stored
  (`NodeKind::Comment`), one creation syscall (`__frot_create_comment`), and
  the whole anchor contract (parent/sibling navigation, positioned
  replacement) works for free; comment data never leaks into rendered text
  because `text_content` collects only text nodes.
- **One dispatch path, the standard's (`bl-810b`, 2026-11-24).** Every event
  — a page's `dispatchEvent`, the lifecycle (§4.4), an `<img>`'s load/error,
  a `FileReader`'s progress — goes through one function, `events.js`
  `dispatch`, which is DOM §2.9 as Firefox 153.0esr runs it (measured on the
  identity.md §3.19 rig; `src/js/tests/dispatch/`): the path is the target,
  its ancestors by the arena's parent links, the document, then the window —
  except for `load`, which never reaches the window from the tree; a capture
  pass down it, the target's capture listeners then its others, and a bubble
  pass back up when the event bubbles. `stopPropagation` ends the walk after
  the current object, `stopImmediatePropagation` at once; `eventPhase`,
  `currentTarget` and `composedPath()` are live during dispatch and reset
  after; listeners carry `capture`/`once`/`passive`/`signal`, deduplicate on
  (callback, capture), may be `handleEvent` objects, and are snapshotted per
  object so one added mid-dispatch waits. The lifecycle is fired as HTML fires
  it: `readystatechange` at the document (not bubbling), `DOMContentLoaded`
  at the document, bubbling to the window, and the window's `load` at the
  window with the document as `event.target` (the legacy target override) —
  so `document` no longer hears `load`, as in a browser. A listener that
  throws is **reported** (HTML "report the exception"): a trusted, cancelable
  `ErrorEvent` at the window (message `Error: boom`, or `uncaught exception:
  …` for a non-Error), then `window.onerror`; unhandled, it is a counted §10
  `report` with that message; the next listener runs regardless, and a throw
  inside that reporting is counted bare, never re-reported. Declared
  residual: the `ErrorEvent`'s `filename`/`lineno`/`colno` are `''`/0 (the
  engine's errors carry no script URL).
- **Event handlers are listeners in their place (`bl-93c8`, 2026-11-24).**
  `handlers.js`, measured on Firefox 153.0esr (`src/js/tests/handlers/`).
  The `on*` IDL attributes (GlobalEventHandlers on `HTMLElement`,
  `SVGElement`, `Document` and the window's own properties; the
  WindowEventHandlers on the window and, forwarding to it, on body/frameset)
  are one maker — the same `__frot_onevent` every other interface's
  `onmessage`/`onabort`/`onload` uses — over the one registry: a handler is a
  listener entry placed when first set non-null and removed when set to null
  or a primitive (an object is kept, and never called if not callable). The
  content attribute is the same handler with source text for a value: set or
  changed through `setAttribute` it takes (or keeps) its place; removed when
  present it gives it up — except a body/frameset's forwarded one, which
  Firefox leaves on the window. It compiles on first use into
  `function on<type>(event) {\n<text>\n}` (`(event, source, lineno, colno,
  error)` for the window's `onerror`) with the element, its form owner and
  its document on the scope chain and the element (the window, for a
  forwarded one) as `this`; a syntax error is reported and leaves `null`.
  Returning `false` cancels — `true`, for `window.onerror` handed a reported
  exception's five arguments. A **parsed** attribute (the document's, or
  `innerHTML`'s) was set before any script could listen, so it is found on
  first read or first dispatch of its type and takes the front of the list —
  no scan of the document at start. Every manual `on<type>.call` the host
  made (lifecycle, images, XHR, AbortSignal, `window.onerror` in the error
  accounting) is gone: the dispatch runs them, in registration order (an
  `onabort` set after a listener now runs after it, as measured). Only events
  frot fires run a handler (§11): `<img onerror>` and `<body onload>` do;
  `onclick` stays inert because nothing clicks.
- **Messaging (`bl-0af7`, 2026-11-24).** `message.js`, measured on Firefox
  153.0esr (`src/js/tests/message/`): `window.postMessage` (an own property
  of every window, `targetOrigin` `*`/`/`/an origin or the options form, an
  unparsable one a `SyntaxError`, a mismatched one silently dropped),
  `MessageEvent`, `MessageChannel`/`MessagePort` (a port queues until
  `start()` or an `onmessage` set; `close` disentangles; a transferred port
  is replaced in the receiver and goes dead in the sender) and
  `BroadcastChannel` (every other open channel of that name, in any window of
  the run). The data is structured-cloned at the post — a function or symbol
  is a synchronous `DataCloneError`. Every delivery is a task on the one agent
  loop (§5), FIFO with the zero-delay timers as the binary orders them, so a
  frame↔parent post needs no new state: the channel registry is the agent's
  loop state and dies with the run. Declared residual: `event.source` is the
  **entry** window — the window whose task, timer or script is running — where
  the binary uses the caller's realm; the two differ only for frame code a
  parent runs synchronously (`w.eval(…)` posting to `parent` reads the parent
  as its source). `MessageChannel` leaves the env-contract's absent list.

- **Forms and the document's address (`bl-09c8`, 2026-11-24).** `form.js`,
  measured on Firefox 153.0esr (`src/js/tests/form/`): `document.URL` and
  `documentURI` read the window's address; `HTMLElement.title` and the
  form-associated elements' `name` reflect; a listed element's `form` is its
  form owner, read on every access from the arena's one answer
  (`src/dom/form.rs`, shared with `--out forms` and `ElementInternals.form`),
  and a legend/option/label
  reports its fieldset's/select's/control's. `form.elements` is an
  `HTMLFormControlsCollection` of the listed elements the form owns, in tree
  order, image buttons excluded; a name several share reads as a
  `RadioNodeList` (whose `value` is the checked radio's). `form.action` is
  the resolved attribute, or the document's URL when absent or empty.
  The rest of a form's attributes reflect as measured (`bl-7202`, 2026-12-21,
  `src/js/tests/formattr/`): `acceptCharset`, `name`, `target` and `rel` are
  the attribute as written; `noValidate` is the `novalidate` flag; `method`
  (`get`/`post`/`dialog`, else `get`), `enctype` and its alias `encoding`
  (`application/x-www-form-urlencoded`/`multipart/form-data`/`text/plain`,
  else the first) and `autocomplete` (`on`/`off`, else `on`) read their
  keyword lowercased and anything else, absent included, as the default —
  one maker, `__frot_reflect_enum` (`reflect.js`), shared with the template's
  shadow-root attributes; every setter writes the string it is given, so the
  attribute keeps the page's spelling. `HTMLFormElement.prototype` lists its
  members in Firefox's order.
  `document.forms` and `form.elements` carry their ids and names as
  unenumerable named properties — only those two: every other
  `HTMLCollection` would pay two attribute reads per element on every read.
  Declared residuals: both are snapshots like every collection here (a new
  object per read, not live); `elements` leaves out form-associated custom
  elements; the parser's form pointer for a control
  foster-parented out of its form is not kept; a form is not iterable
  (`bl-3166`); a token list (`relList`, `classList`) is a new object at every
  read (`bl-2147`). Named access on a form, the document and the window is §25.

- **The Window interface (`bl-226d`, 2026-11-24).** `window.js`, measured on
  Firefox 153.0esr (`src/js/tests/window/`): the window's chain is
  `Window.prototype` (`constructor`, @@toStringTag) → the named properties
  object (`[object WindowProperties]`) → `EventTarget.prototype`, so
  `window instanceof Window`/`EventTarget` hold and the window inherits the
  listener trio instead of owning copies; `new Window()` is an Illegal
  constructor. The named properties object answers `window.someId` (§25).
- **Every interface checks its receiver (`bl-a1a1`, 2026-11-24; all
  interfaces `bl-9df0`, 2026-12-18).** One check, in one place — §20.

- **The window's everyday members (`bl-d8f7`, 2026-11-24).** `window.js`,
  measured on Firefox 153.0esr (`src/js/tests/winmembers/`), the top of
  `bl-b47e`'s ranking: `name`/`status` (strings kept per window),
  `origin`/`opener`/`event` ([Replaceable]; `event` is the event a listener
  is running for, set by `events.js`'s inner invoke), `structuredClone`
  (message.js's algorithm), and the methods a person-less, unscrolled,
  single-window browser answers at once — `alert` undefined, `confirm`
  false, `prompt` null (a dismissed dialog), `open` null (a blocked popup),
  `close`/`focus`/`blur`/`stop`/`print`/`scroll`/`scrollTo`/`scrollBy`
  nothing. `getSelection()` (and `document.getSelection()`) is one
  `Selection` that is always empty: only the members an empty selection
  answers are built (its ranges are not; `Range` itself is, §19).

## 4. What runs, and when

Parsing already happened (html5ever ran to completion); frot never executes
during parse. So:

1. **Script discovery:** all `<script>` elements in document order. Classic
   scripts (no `type`, or a JS MIME) and `type="module"` run; `nomodule` and
   non-JS types are skipped. External `src` is fetched under the §6 policy and
   executed — a classic script as a classic script, a `type="module"` script as
   a real ES module. **Module `import` resolution is built (bl-1b98)**: rquickjs's
   module loader (`Runtime::set_loader`/`Resolver`/`Loader`, gated behind the
   crate's `loader` feature — the sole reason the `relative-path` dep rides in,
   approved 2026-07-10; §1 decision log) resolves specifiers and loads source
   through the *same* §6 subfetch cache. A `type="module"` script — inline (its
   body is the module source, imports resolving against the document base URL,
   `bl-409e`) or external (imports resolving against its own fetched URL) — is
   evaluated as a module, its `import.meta.url` that same URL (`bl-0eaf`):
   relative/absolute-URL specifiers resolve and load through subfetch; a **bare**
   specifier has no import map, so it is unresolvable exactly as in a browser
   without one — Firefox's own `TypeError` ("The specifier “foo” was a bare
   specifier, but was not remapped to anything. …"), reported to the window
   and counted as a §10 error, sibling scripts continuing. A
   failed/refused/non-2xx module fetch is likewise one counted error, but no
   exception: the `<script>` element hears `error` (§10, `bl-f92e`). Module
   evaluation is async by spec — top-level `await` and dynamic `import()` settle
   through the §5 microtask drain / settle loop under the one wall-clock deadline.
   - **`import()` from classic-script code resolves against that script's base
     URL (`bl-675a`, 2026-12-21).** In the order it happens: an external classic
     script is evaluated under its own fetched URL as its file name, so every
     function it defines carries that URL (a stack frame shows it, as a
     browser's does); an inline script, an event-handler attribute and the
     prelude keep the engine's default name, which is not a URL. When `import()`
     runs, the engine hands the resolver the file name of the calling function.
     The resolver joins the specifier against that name if it parses as a URL,
     else against the document base URL (`script::document_base`, the same
     fact an inline module is named by) — code with no script URL has the
     document's. A bare specifier is refused as before. Before this, the
     non-URL name failed even an absolute specifier ("Error resolving module …
     from 'eval_script'"), and no request was sent. Measured on Firefox
     153.0esr over a loopback site (page `/p/index.html`, external script
     `/p/js/ext.js`, every case importing `./m.js`; with `<base href="/b/">`
     the script's `src` resolves to `/b/js/ext.js`):

     | `import('./m.js')` called from | no `<base>` | `<base href="/b/">` | frot |
     |---|---|---|---|
     | inline script: top level, timer callback, listener, handler property, microtask | `/p/m.js` | `/b/m.js` | same |
     | inline script's function, called by the external script | `/p/m.js` | `/b/m.js` | same |
     | external script: top level, timer callback, listener, handler property, microtask | `/p/js/m.js` | `/b/js/m.js` | same |
     | external script's function, called by an inline script | `/p/js/m.js` | `/b/js/m.js` | same |
     | handler attribute (`onclick="…"`), in markup or set by either script | `/p/m.js` | `/b/m.js` | same |
     | `eval`, `new Function`, string timer — made by the inline script | `/p/m.js` | `/b/m.js` | same (string timers do not run) |
     | `eval`, `new Function`, string timer — made by the external script | `/p/js/m.js` | `/b/js/m.js` | **`/p/m.js`, `/b/m.js`** |
     | `import('/abs/m.js')`, either script | `/abs/m.js` | `/abs/m.js` | same |
     | `import('bare')`, either script | rejects, `TypeError` | rejects | rejects |
     | inline script that inserts `<base href="/b/">` (page `/d/`), importing afterwards, also from a later timer | `/d/m.js` | — | **`/b/m.js`** |
     | the next inline script on that page | `/b/m.js` | — | same |

     So Firefox fixes a script's base URL when the script is prepared, and a
     function keeps its script's, whoever calls it. Two declared residuals,
     both in bold above: QuickJS names `eval`/`new Function` code `<input>`
     rather than after its caller, so from an external script it gets the
     document's base; and an inline script's base is read when the import
     runs, not when the script started, so a `<base>` it inserts itself moves
     its own later imports. The rule is executable:
     `js::loader::tests::classic`.
   - **Language mode is the script kind's, never the host's (`bl-0679`).** A
     classic script runs **sloppy** unless its own source opts in with a `'use
     strict'` directive, which the parser honours as always; an ES module is
     strict by definition. rquickjs's `EvalOptions::default` forces `strict`, and
     inheriting that default silently changed the language every page script was
     written in: found live on svelte.dev and hn.svelte.dev, whose untyped inline
     bootstrap assigns a generated `__sveltekit_*` global with no `var` and so
     threw `ReferenceError` under forced strictness — one throw, nothing
     rendered, in a page Chrome renders. Sloppy is not a laxity setting: implicit
     globals, a plain call's `this` being the global, silent writes to read-only
     properties, `delete` of an identifier, legacy octal literals, and Annex B
     block-function hoisting are all *load-bearing* in real bundles. So frot's
     own JS (the §5 event-loop drivers) evaluates through `Engine::eval_armed`
     — strict, the mode the prelude is written in; the prelude itself is
     compiled strict at build time, §27 — and page
     input through `eval_script` (sloppy) or `eval_module` (strict); every flag
     is stated at the call, none inherited. The rule is executable:
     `tests/fixtures/js/script-mode.html` + `js::tests::scriptmode`.
   - **`document.currentScript` is a host query, not a JS field (`bl-a19d`).**
     While a classic script runs — inline or external — it is that `<script>`
     element; between scripts, and throughout module evaluation, it is `null`.
     Found live across at least six Next/Turbopack sites (nextjs.org 36 errors,
     tailwindcss.com 12, nodejs.org, shadcn, Mantine, Vercel): a fetched chunk
     derives its own URL from `document.currentScript` to register itself, so
     with the property absent every chunk threw and the page stayed a shell.
     The executing script is a fact the *host* has — `run_script_queue` is
     holding the `NodeId` — so it lives in one host cell the syscall reads back,
     rather than being mirrored into JS: the host sets it around one evaluation
     and restores the prior value after, which makes staleness impossible by
     construction. A throw, a budget trip, and a nested evaluation all restore,
     because the restore is not something the script could skip. `script.src`
     (like `href`) reflects **resolved**, as Firefox's getter does, since the
     chunk's next move is `new URL(currentScript.src)`.
2. **Order:** source order, one queue. `defer` semantics *are* "after parse,
   in source order", and `async`'s any-order license makes source order a
   legal schedule — so one rule covers all three script modes, no scheduler.
   *(Superseded 2026-12-18, `bl-39a7`: not when a classic script follows a
   deferred one — deferred and module scripts run after parsing ends; see the
   `bl-39a7` note under rule 4.)*
   A fetch failure for a `src` skips that script (counted), like a failed
   stylesheet.
3. Scripts inserted by other scripts (`appendChild` of a `<script>`) join the
   end of the queue — that is how bundlers chain-load. *(Superseded 2026-11-24,
   `bl-a86b`: an inserted script runs when it arrives, as in Firefox — see
   §4.7.)*
4. After the queue drains: `DOMContentLoaded`, then `load`, then the settle
   loop (§5). `document.readyState` tracks this: `'loading'` while the queue
   runs (deferred scripts included), `'interactive'` immediately before
   `DOMContentLoaded`, `'complete'` before `load` — each transition dispatching
   `readystatechange` on `document`, so readyState-polling init unblocks. Re-entry (rule 3) is a *script-phase* affordance: once the queue
   drains the phase is over, so a `<script>` inserted later by a lifecycle
   handler or a timer callback is not executed — one linear pass, no feedback
   from the event loop into the script queue. *(Superseded 2026-11-24,
   `bl-a86b`, decided by Mark: "yes" — the last sentence is reversed. A script
   inserted at any time runs, inside the unchanged §5 budgets; §4.7.)*
   *(2026-11-24, `bl-9f4c`: the end of parsing is a turn of the loop. When
   the parser's scripts are done, `readyState` becomes `'interactive'` (its
   `readystatechange` fires), then every timer already due on the clock — a
   0 ms timer, Firefox's un-nested one being due at once, always is — runs,
   oldest due first, each followed by the inserted scripts it queued; then
   `DOMContentLoaded`, the image tasks, `load` and the rest of §5. What those
   timers set, and an interval's next turn, waits for `load`. Measured on
   Firefox 153.0esr, three runs each, identical: a head script's `setTimeout(f,
   0)` reads `'interactive'` and runs before `DOMContentLoaded`, a 5 ms one
   after `load` (`js::tests::evparse`). It fits the instant-fetch model: the
   turn is the loop's, not the network's. What it does not reach, declared: a
   timer that Firefox runs *during* a blocking script's fetch (readyState
   `'loading'`), since frot's fetch takes no time.)*
   *(2026-12-18, `bl-39a7`: rule 2's one queue is two passes. A module script
   and an external `defer` classic script, neither `async`, are prepared where
   the parser meets them but run after the last classic script: `readyState`
   turns `'interactive'`, they run in source order (then what they inserted),
   and only then are the due timers marked and run, so a 0 ms timer a deferred
   script sets also runs before `DOMContentLoaded`. Firefox 153.0esr on the rig
   logs `s1 s2 rs:interactive mod`; frot logged `s1 mod s2`, which a module
   reading a global a later classic script defines, or reading `readyState`,
   could tell (`js::tests::evparse`). `async` scripts still run where the
   parser meets them — any order is theirs to take.)*

5. **`document.write` throws** (counted). Post-parse `write` implies reopening
   the document — semantics frot will not fake. Ad-tech long-tail is a
   non-goal.
6. **`<noscript>` flips.** Under `--js` its content must not render: the
   cascade treats `noscript` as UA-implicit `display:none` (author-overridable)
   when the js capability ran — the single-source-of-truth home for display
   semantics, and browser-accurate (scripting hides `<noscript>`).
   **Resolved (4.10): the flip is the semantic home and stays; the views'
   structural suppression is an equivalent fast path, not collapsed into it.**
   The flip is *not* observationally inert: it is exactly what a page script
   reading `getComputedStyle(noscriptEl).display` observes — `"none"` when
   `--js` ran, versus `"inline"` (noscript is not a block tag) without it. Its
   live consumer is the geometry path (`src/js/geometry.rs` computes styles with
   `js = true`, since geometry only exists inside a JS session, §8). Separately,
   the structural views suppress `<noscript>` **unconditionally, regardless of
   `--js`** — `text`/`ax` via `SKIP_TAGS`, `layout`/`bboxes` via
   `NON_RENDERED_TAGS` — which is frot's denoising policy (noscript fallback is
   "enable JS" boilerplate, noise in a structural impression). That policy
   *agrees with* the cascade flip when JS ran, so it is an equivalent fast path
   there. It was considered and deliberately **not** replaced by having the views
   consult the cascade: that would make `<noscript>` render *without* `--js` (a
   regression from the denoising default a real no-JS browser wouldn't share) and
   force `text`/`ax` to consult a `Styles` table they don't build without
   `--css` — added mechanism and behavior risk for zero gain. Views that surface
   `<noscript>` structurally today (`links`, `forms`, raw `dom`) list its
   contents regardless of the cascade, by the same policy-vs-semantics split.

7. **An inserted script runs whenever it arrives (`bl-a86b`, 2026-11-24).**
   Cloudflare's managed challenge appends its next stage, a `<script src>`,
   from a timer; with rule 4 it was never fetched and the challenge stalled
   (§14.5). Firefox runs a script inserted at any time, so frot does, through
   one gate for every script — HTML's "prepare the script element"
   (`script::prepare`) — in the order it happens:
   1. **The parser's scripts.** When the run starts, every `<script>` in the
      parsed document is the parser's: each is marked *already started* at
      once (so nothing an earlier script does to a later one — moving it,
      giving it text — runs it early; in a browser it does not exist yet), then
      they run in document order as before (rules 1–2). A parser script whose
      body is empty, or whose `type` is not JavaScript, does not run.
   2. **The three moments a script may become runnable**, all in
      `src/js/syscall/insert.rs`, on the mutation syscalls themselves, so every
      DOM API is covered without a hook per API: it is **inserted** (with its
      subtree, or into a fragment that is inserted — its scripts in tree
      order), it **gains children** (`textContent`, `text`, `appendChild` of a
      text node), or it **gains a `src`**. Each calls the gate, which declines a
      script that is already started, disconnected, empty with no `src`, or of
      a non-JS `type` — and leaves the last two *unstarted*, so they can still
      run later (measured: Firefox runs an empty inserted script once it is
      given text, and a `type=text/x-foo` script re-inserted after its type
      was cleared). Otherwise the script is marked started and:
      - **inline classic** — runs **synchronously, inside the inserting call**,
        as its own `document.currentScript`; the inserting script sees its
        effects on its next line. A throw is the inserted script's: counted
        and captured (§10), and the insertion returns normally. No microtask
        checkpoint runs in between (the inserting script is still on the stack).
      - **external `src`, or a module** (inline or external) — waits in the
        document's pending queue for a task.
   3. **Pending scripts run after every task**, oldest first, one task each:
      after the parser's scripts (so before `DOMContentLoaded`, as rule 3 had
      it), and after every lifecycle event, image task and timer callback. A
      script a timer inserts therefore runs before the next timer. In Firefox
      a 0 ms timer queued after it usually wins, because the fetch takes time;
      frot's fetch completes at once, which is a schedule a browser may also
      take (a cached script). `async` and `async=false` scripts both run in
      insertion order — the one order that satisfies both when every fetch is
      instant. *(2026-11-24, `bl-f9f2`: the `async` property is reflected as
      HTML's "force async" flag or the attribute — an arena flag beside
      *already started* (`dom::live`), set from creation, unset for the
      parser's own scripts and whenever `async` is set or the attribute added;
      so `document.createElement('script').async` is `true`, a parsed script's
      `false`, and a clone or an `innerHTML` script's `true`, as measured. The
      rest of HTMLScriptElement — `noModule`, `charset`, `defer`,
      `crossOrigin`, `referrerPolicy`, `fetchPriority`, `event`, `htmlFor`,
      `integrity` — reflects its attribute as Firefox normalises it, and
      `HTMLScriptElement.supports` answers `classic` and `module`. Declared:
      `supports('importmap')` is `false` (Firefox: `true`) because frot
      resolves no import map; `innerText`/`textContent` are not redefined on
      the script interface; a script parsed into an `<iframe srcdoc>` keeps
      "force async". Pinned: `js::tests::scriptprops` against
      `tests/fixtures/js/script-firefox153.json`.)*
   4. **An external script fires `load` after it runs** (even if it threw) or
      **`error` when its fetch failed** (still counted, §4.2) — every external
      script, parsed or inserted, as in Firefox (`prelude/scriptload.js`).
   5. **Never twice, never from markup.** *Already started* is a flag of the
      element, kept in the arena beside focus (`dom::live`). A moved script
      does not re-run; a clone of a started script is started (HTML's cloning
      steps); the fragment parser starts every script it makes, so an
      `innerHTML`/`outerHTML`/`insertAdjacentHTML` script never runs — which
      also corrects frot's earlier behaviour, where the script-phase rescan
      ran them.
   6. **Frames.** The gate is per document, so an inline script a page inserts
      into an iframe's document runs in that frame's window (§14). An
      external or module script inserted into a frame document waits in the
      frame's queue, which nothing drains yet (`bl-b34e`). *(Built
      2026-11-24, `bl-b34e`: there is one queue for the agent's every
      window, each entry tagged with the window it was inserted into; the
      driver runs it there — evaluated in the frame's realm, as the frame's
      `currentScript`, its `load`/`error` fired in the frame — so an
      external, an adopted external, an external module and an inline module
      inserted into a frame all run in the frame's window, as measured on
      Firefox 153.0esr (`js::tests::inserted`). Same turn as at the top:
      after the inserting task, before a 0 ms timer queued with it, where
      Firefox — fetching — ran the timer first.)*

   **Bounds are unchanged.** Every inserted script runs inside the run's one
   compute window and network budget (§5); a budget trip inside an inserted
   inline script surfaces there as a throw and the interrupt fires again in
   the inserting script, which stops the run. Measured on Firefox 153.0esr (the
   identity.md §3.19 rig, a page served over `http:`): inline inserted runs
   synchronously with itself as `currentScript`; externals run in insertion
   order after the inserting task, each followed by its `load`; a failed one
   fires `error`; a moved or cloned started script does not run; an
   `innerHTML` script does not run; a fragment's two scripts run in order on
   insertion; an inserted inline module runs as a later task. frot matches
   every one; where Firefox's order depended on network time (externals after
   `DOMContentLoaded`, a 0 ms timer before a late external) frot takes the
   instant-fetch schedule. Pinned: `src/js/tests/inserted.rs`, and against
   Chrome by the fidelity fixture `inserted.html`.

## 5. Bounded execution — the event loop

Statelessness and the sub-second target make the loop's *termination* the
design center. Two clocks, four limits:

- **One coherent *observable* clock, with a virtual offset (`bl-e707`; scope
  narrowed by `bl-8dc0`).** There is exactly one monotonic **wall** clock per
  invocation — the injectable `js::engine::Clock` — and it is what the *page*
  observes and what §6 network dispatch is deadlined on. It is no longer what
  the compute budget is spent in; that is CPU time, accounted separately below,
  because wall time prices frot's own work in the host's scheduling luck. The
  observable browser clock is the wall clock's *real elapsed* (host/CPU/network time,
  read in JS through the `__frot_now` syscall) **plus** a virtual offset the
  timer loop adds. `performance.timeOrigin` (wall-clock ms at session start),
  `performance.now()`, and `Date.now()` all derive from that **one origin**:
  `Date.now() - timeOrigin == performance.now()`. So observable time advances
  with actual work — a busy script or a blocking subfetch moves it (real elapsed
  time, whether or not it was frot's CPU that spent it — which is precisely why
  it is the wrong meter for the compute budget and the right one for a page
  probing its host), and a synchronous/subfetch probe never sees
  perpetual zero — while a virtual timer *jump* only bumps the offset so the
  reading reaches **at least** the timer's due time. Values never go backward
  (a monotone ratchet) and are floored to the profile's timer precision —
  `BrowserProfile::timer_precision_us` (identity.md §9: Firefox's 1 ms
  `reduceTimerPrecision` clamp), the single literal, never a second hardcode.
  Timers still fire immediately in host wall time, in due order; only the
  *reading* jumps, so no artificial wait and no jitter is ever introduced.
  One horizon rule terminates every timer pattern:
  **`VIRTUAL_HORIZON_MS = 10_000`** — a task due past the horizon is dropped.
  `setTimeout(f, 30_000)` never fires ("no timers past load"); `setInterval`
  pollers and `requestAnimationFrame` chains (rAF = 16 ms virtual timer)
  self-terminate at the horizon instead of needing per-API caps. Sub-millisecond
  timer delays clamp to 1 ms so every fire advances the observable clock — a
  `0`-delay poller (`setInterval(f, 0)`, or a self-rescheduling `setTimeout`)
  therefore self-terminates at the horizon rather than spinning out the compute
  budget.
  - **Resource timing (`bl-e707`).** `performance.getEntries*` exposes a
    `PerformanceResourceTiming` for **real measured requests only** — each §6
    subfetch, bracketed on the one clock for its true `startTime`/`duration`.
    Phases frot does not measure (DNS/TCP/TLS) stay spec-legal `0`, never
    fabricated; no navigation entry is synthesised for the pre-JS document fetch
    (unmeasured here) — omission over invented phases.
    *(2026-11-24, `bl-c378`: entries were plain objects; they are now real
    `PerformanceEntry`/`PerformanceResourceTiming` instances — member order,
    `toJSON` and brand-check errors read off Firefox 153.0esr, one object per
    measurement returned at every read. What an entry says, in full:
    `startTime`/`duration` and their two ends `fetchStart`/`responseEnd`,
    measured; `initiatorType` from who asked — `script` (classic, module and
    imports alike), `img`, `link`, `fetch` (a POST too), `xmlhttprequest`, as
    Firefox names them; and, for a resource of the document's own origin, its
    `responseStatus` and MIME `contentType` (a cross-origin one reads `0` and
    `''`, as in Firefox). Every other attribute is the `0`, `''` or frozen `[]`
    Firefox reports when a resource's timing details are withheld from the
    page: frot measures no DNS, connection, TLS or transfer phase, no
    protocol and no sizes, and invents none. `getEntriesByName` takes its
    `type`; both lookups require their argument. Pinned against a Firefox
    capture: `js::tests::perf`, `tests/fixtures/js/perf-firefox153.json`.)*
- **Compute budget: `EXEC_CPU_MS = 1_000` of *CPU* time** (`bl-8dc0`, superseding
  the wall-clock `EXEC_BUDGET_MS = 1_000`), enforced by the engine's interrupt
  handler and re-read between macrotasks. It prices frot's own work — script
  compile, interpretation, DOM syscalls, GC — in the unit frot actually spends.
  Exhausting it stops the loop and reports `settled: false, stopped: "budget"`
  (§10): *the page wants more compute than frot gives*, and that is the same
  verdict on an idle laptop and on a saturated CI box.
- **Network budget: `NET_BUDGET_MS = 1_000` of *wire* time** (`bl-79dc`,
  superseding the wall *deadline* armed once per run), metered at the §6 seam:
  every dispatch is bracketed on the observable clock and its elapsed charged to
  the budget, and the seam refuses the next dispatch once the budget is spent.
  Network wait is elapsed time and is *not* frot's work: charging it to CPU would
  make it free (a blocked socket burns no cycles). But a wall *window* over the
  whole run charged the reverse mistake back again — it was spent by frot's own
  compute and by the host's scheduling, so a page heavy enough to burn a second
  of compute had its next subfetch refused and reported `stopped: "network"` with
  no network having been slow at all. A budget only real dispatch can spend
  cannot be spent by anything else, so the §10 name is true whenever it is
  emitted, and `VISION.md`'s arithmetic is literal: **~1 s of CPU plus ~1 s of
  network wall, not one shared second**. A refused dispatch reports
  `settled: false, stopped: "network"` (§10).
- **Memory cap: `JS_MEM_LIMIT = 64 MiB`** engine heap, engine-enforced.

> **Scope of the two budgets, stated 2026-11-17 (`bl-15ff`).** Both are **per
> invocation**. Until the challenge round trip an invocation ran one document,
> so "per run" and "per invocation" were the same thing. Now a passed challenge
> means two documents run — the challenge, then the page behind it — and they
> spend **one** `Bounds`: the network meter is shared, and `Deadline::bank()`
> closes the first run's compute window keeping only its remainder for the
> second (`challenge.md` §7 note). Neither constant changed.

All three bound *page scripts and the event loop*; the one-time API install is
exempt from every one of them (`Engine::setup`: it disarms the compute window —
the network budget needs no exemption, since install dispatches nothing to charge
it — and lifts the heap cap for the duration, restoring the constructed cap after — so a
dialed-down budget cannot turn setup into a spurious failure, `bl-5ac3`, and the
prelude is never *parsed* on a starved heap). **The heap half of that is not a
convenience (`bl-c385`): quickjs's parser is not allocation-failure-safe.**
`js_parse_block` ignores a failed `push_scope` and calls `pop_scope` anyway,
which reads `fd->scopes[garbage]` — a **segfault**, not a catchable OOM —
whenever a failing allocation lands on a function's *fifth* scope (the first one
past the inline `def_scope_array[4]`, i.e. a nested block inside a function).
The prelude is frot's own fixed-size program, not page input: starving it buys
nothing and risks crashing the process with no envelope. Before the exemption
the starve sweep passed only by the byte-layout luck of where the OOM fell, so
any prelude edit could re-trip it. What is still starved, and must be, is the
*binding* fold (`js::syscall::bind`, swept in `syscall::starve_tests`): it
allocates but parses nothing, and its failure is a clean `Err` the install turns
into one loud panic rather than a half-bound table. **Residual, upstream:** a
*page* script that exhausts the 64 MiB cap mid-parse can still hit the same
quickjs defect; the fix belongs in quickjs-ng, and nothing frot does from the
host side can catch it.

> **The unit was the bug, not the size (`bl-8dc0`, 2026-07-22).** One wall-clock
> deadline meant a *correct* run on a busy host emitted a *different envelope*:
> Adduce measured `vue_app_renders_and_clears_needs_js` and
> `react_shell_needs_js_without_and_renders_with` flipping to `settled: false`,
> and `react19_createroot_app_renders_from_empty_root` flipping `status` from
> `ok` to `needs`, with zero errors and every script run — the page simply did
> not finish in 1 s of *host* time. An envelope kind that depends on how busy the
> machine is contradicts VISION ("fast, deterministic") and the whole reason
> `persona_gold` exists.
>
> Two candidate host-independent units were measured on this repo's golden
> bundles (16 cores; "loaded" = 48 spinners, 4× oversubscription):
>
> - **Interpreter steps** (counting quickjs's `JS_INTERRUPT_COUNTER_INIT = 10000`
>   interrupt ticks) — **rejected.** Perfectly load-independent, but blind: the
>   fixtures burn only **2–4 ticks** for **18–23 ms** of work, because quickjs
>   polls interrupts at JS back-edges and calls *only* — never during compile
>   and never inside a host syscall, which is where nearly all of frot's JS-phase
>   time goes. A step budget would leave `for(…){ el.innerHTML += big }` unbounded.
> - **CPU time** (`CLOCK_THREAD_CPUTIME_ID`) — **adopted.** It covers every class
>   of frot's own work, including the two steps miss, and it is what contention
>   does not inflate. Measured (release, per fixture idle → loaded):
>   react17 **23.1 → 97.7 ms wall** but **22.6 → 22.9 ms CPU**; vue3 23.6 → 179.1
>   wall / 23.4 → 57.9 CPU; jquery 18.6 → 192.6 wall / 18.1 → 43.6 CPU; react19
>   22.0 → 251.9 wall / 21.5 → 58.8 CPU. Under `llvm-cov` — the actual `make cov`
>   gate — idle 48–78 ms CPU, loaded 50–85 ms CPU against 76–292 ms wall.
>   **Contention inflates wall time 4–11×; it inflates CPU time 1.0–2.7×.** The
>   worst-case margin under the gate goes from **3.4×** (wall) to **12×** (CPU),
>   and the residual is cache/memory-bandwidth contention, not scheduling.
>
> What this trades away, stated plainly: **frot's *runtime* is no longer bounded
> in wall time — its *output* is bounded in host-independent work.** Worst case is
> now ≈1 s CPU + 1 s network wall, and under starvation the wall clock stretches
> with the host. That is the right trade for a tool whose product is a
> deterministic impression: a slow answer is recoverable, a different one is not.
> A residual host-*speed* dependence remains (a 4×-slower core gets 4× less work
> done per CPU-second) and is accepted — no unit removes it without the blindness
> that disqualified steps.

Constants, not flags — same severability posture as the 1280px viewport
(`docs/design/layout.md` §4). Microtasks (the engine job queue) drain after
every task, host-driven. An unhandled exception aborts *that script/task* and
is counted; the loop continues — browser semantics, and a page that throws
after rendering is still a good impression. **Settled** = queue empty and
nothing due before the horizon, with neither bound tripped.

The second half of that — "the §6 seam emptied the remaining work by refusing
network, so the loop concluded falsely quiescent" — was detected (bl-c7e9) by
re-reading the deadline once at conclusion, because the interrupt fires only
between JS instructions and may never have tripped. **`bl-8dc0` replaces that
time comparison with the fact it was proxying for:** the driver asks the §6
cache whether it *refused* a dispatch. Same guarantee, one less clock read, and
it fixes the case the proxy got wrong — a run that drained every task and merely
happened to cross the deadline on its way out reported `settled: false` while
being genuinely quiescent.

**Testability is half-inherited; the network half needed the seam after all
(`bl-c81a`, superseding this section's earlier "no new seam is owed").** With
the compute budget in CPU time, a golden asserting `settled: true` asserts that
the fixture's **~20 ms of CPU** fits in 1000 ms of CPU, which no amount of host
*load* changes (measured above: 1.0–2.7× inflation, and 12× margin under
`llvm-cov` at 4× oversubscription). This section originally called the residual
`NET_BUDGET_MS` coupling "a bound the suite *should* be honest about rather
than mock away", and predicted that a mock server made it harmless. **That was
wrong, and four independent agents hit it:** the wall window is armed once and
spans the *whole* run, so on the heaviest golden (`vite-react-tailwind`, 578 KB
of StrictMode React 19 + router + framer) it is the fixture's own **compute**,
stretched by parallel build load, that spends the *network* budget — the run
reports `stopped: "network"` with no network involved. Over an in-process
`mockito` server there is no real wait to be honest about; the only thing the
wall clock was metering was the machine's business, which is exactly the input
`bl-8dc0` removed from the compute side.

So the two §5 budgets are now one `js::Bounds` value taken **through the call
signature** from `run::deliver::run_bounded` down to `js::run`. That is not the
hidden test-only state `AGENTS.md` forbids — it is the opposite, and the same
posture `run::deliver` already takes with the SIGPIPE disposition (`SIG_DFL` in
production, `SIG_IGN` from the test). Production passes `Bounds::shipping()`
(both host clocks) at one call site; the golden suite passes the shipping
*compute* window on a real `Clock::cpu` and the shipping *network* window on a
frozen `Clock::manual`. The bound is handed to the test, not disabled:
`run/golden_bounds_tests.rs` spends that same budget and still gets
`settled: false, stopped: "network"`, and a spinning script under a dialled-down
CPU window still gets `stopped: "budget"` — the negative controls that make
every golden's `settled: true` mean something.

**And the root cause was the bound, not the fixture (`bl-79dc`).** The paragraph
above diagnosed it correctly and then fixed only the symptom: if the *only* thing
the wall clock was metering was the machine's business, then a wall window is the
wrong instrument for a network bound in production too, not merely in the golden
suite. A page heavy enough to spend that window computing had its next subfetch
refused and reported `stopped: "network"` on an origin that was never slow — the
same misdescription, one layer up, with no test watching it once the goldens
froze their clock. `NET_BUDGET_MS` is therefore metered on **dispatch elapsed**
alone (above, and §6): compute cannot spend it, host load cannot spend it, and
`stopped: "network"` means the wire really did take a second. The injected
`Bounds` seam stays, because it is still what lets the golden suite meter its
in-process fixtures on a clock it owns and what lets `golden_bounds_tests` and
`js/tests/netbudget.rs` drive both bounds by hand — including a "slow origin"
that is a `mockito` handler advancing the run's own clock, so the proof of a
timing bug neither sleeps nor spins.

The golden suite's *compute* bound is one generous CPU deadline for every
golden, `GOLDEN_CPU_MS = 10 × EXEC_CPU_MS` (`bl-e684`), and no golden asserts
a cost margin. A test's compute bound is there to end a spin — a spinning
regression still trips it, reports `stopped: "budget"` and fails `settled` —
and a CPU-time threshold on a shared builder fails on load at **any** ratio to
the real cost. That was learned twice: the `EXEC_CPU_MS / 2` margin guard
(`bl-18df`, written as "cannot fail on load" at a measured ≥3.8× margin) was
tripped by the cheap React 19 golden at 541 ms under `llvm-cov` in a busy
`bl close` gate, after the shipping 1 s bound had already been tripped by the
Vite/React-Router app and replaced, for two fixtures only, by `4 × EXEC_CPU_MS`
(`bl-6c4f`). One bound sized off the heaviest fixture replaces both: that app
costs 0.16 s release and 0.63 s debug on an idle host (2026-12-18), 0.5–1 s
under `llvm-cov` with several gates at once.

So the shipping cost margin is a **measurement, not a gate**: the four vendored
bundles and the field-trial pages cost 43–66 ms of CPU release (the Vite app
156 ms) and 148–219 ms debug (the Vite app 635 ms), measured 2026-12-18 with
`cargo test [--release] golden -- --test-threads=1`. A deterministic meter was
measured and rejected: QuickJS's interrupt fires only 12–17 times on a vendored
golden (119 on the Vite app), because most of a run is parse, compile and Rust
syscalls the interrupt never sees — too coarse to catch prelude bloat, blind to
an O(n²) syscall.

## 6. Network policy — once-then-frozen

JS-visible network is `fetch` + `XMLHttpRequest` (both wrap one syscall; XHR
is trivially "sync" since the whole loop is single-threaded and blocking).
*(2026-11-22, `bl-99b7`: a finished XHR raises `readystatechange`, then
`load` or `error`, then `loadend` — each to its `on<type>` handler **and** to
`addEventListener` listeners, as a browser does. Before, only the three
handlers were called and no listener heard anything; Akamai's interstitial
reads its verdict on a `loadend` listener, so its script never acted.)*

- **GET only.** Anything else rejects (fetch — a rejected promise) / throws
  (XHR `send`). frot reads the web; it does not submit to it (the frottage
  rule — no mutating requests back to the origin). Refusals and transport
  failures surface through the *same unified channel as every other §5 error*:
  a `fetch` rejection counts when unhandled (§10 rejection tracking), an XHR
  `send` throw counts when uncaught — a page that gracefully `.catch()`es is
  not penalised. (As built: the once-frozen cache is `src/js/subfetch.rs`; the
  `__frot_subfetch` syscall and the `fetch`/`XMLHttpRequest` prelude ride it,
  and so does the external-`<script src>` runner.)
  > **Superseded in part 2026-07-22 (`bl-017a`), proposal awaiting sign-off.**
  > The bullet above is the shipped behaviour and stays accurate until the
  > challenge design lands. Under `docs/design/challenge.md` §3 the rule becomes:
  > **GET only, except a POST the page's own script initiated through
  > `fetch`/XHR** — capped at a new `REQ_BODY_BYTES` request-body constant,
  > excluded from the once-then-frozen cache (a POST is not idempotent and the
  > invocation cache is keyed by URL alone), and available on `Intent::FetchXhr`
  > only. The **navigation stays GET permanently** — that is the frottage rule,
  > and it is unmoved. What "frot does not submit to it" now means precisely:
  > frot *originates* nothing; a page script that POSTs is the browser acting,
  > and frot cannot construct such a request from the host side by
  > construction (`challenge.md` §2).
  >
  > **Landed 2026-11-17 (`bl-15ff`).** As superseded, with the as-built detail:
  > `fetch`/XHR `POST` goes through a second syscall, `__frot_subpost(url,
  > body, contentType)`, to `Subfetch::post` (`src/js/subfetch/post.rs`), which
  > rides the same network-budget and byte-pool seam as a GET and is never
  > frozen. The body must be text (a string or `URLSearchParams`), at most
  > `REQ_BODY_BYTES` = 64 KiB; it carries the script's `Content-Type` (else the
  > browser default for the body type) and `Origin`, and no other script-set
  > header. Every method but GET and POST still rejects/throws. `net.js` is the
  > only place frot names a verb.
- **Once-then-frozen.** Each absolute URL is fetched at most once per call and
  its response cached for the call's lifetime. Deterministic within the call,
  nothing persists past it.
- **Same rules as stylesheet subfetches:** resolved against the final page
  URL (*`fetch`/XHR/`Request` since `bl-640d`: against the document base URL —
  the first `<base href>`, else the document URL — as Firefox's API base URL;
  `net.js` resolves before the syscall, and an unparsable URL is Firefox's
  `TypeError` from `fetch`/`new Request`, `SyntaxError` from `xhr.open`*), `-H` headers ride only same-origin (scheme+host+port), redirects
  followed, 16 MiB cap, remote→local blocked (`file:` targets from an http(s)
  page are refused). `file://` pages may fetch remote resources, as with CSS.
- **A body is its bytes (`bl-2932`).** A frozen response holds the wire bytes
  (content-encoding undone), never decoded text, and the syscall hands them to
  the page as they are: `arrayBuffer()`, `bytes()`, `blob()` and XHR's
  `arraybuffer`/`blob` are byte-exact. Text is decoded from them where it is
  read, as Firefox 153.0esr does (measured): `Response.text()`/`json()` as
  UTF-8 whatever the charset; XHR `responseText` by the `Content-Type` charset,
  else UTF-8, no `<meta>` sniff (the syscall's `text`, `decode_declared`); a
  script, module, stylesheet or document by the declared charset, a `<meta>`
  sniff, else UTF-8 (`FetchResult::text`). Residual: XHR's `responseXML`
  parses `responseText`, so an HTML body naming its charset only in a `<meta>`
  (or XML only in its declaration) is decoded as UTF-8, where Firefox sniffs.
- **Bounds — one per resource, none per request count (bl-c7e9; unit corrected
  `bl-8dc0`, scope corrected `bl-79dc`).** Network is bounded by *elapsed* time,
  and by elapsed time **on the wire only**: each dispatch — a serial `get`, and
  the concurrent warm wave alike, served or failed, since a timeout is the
  slowest origin there is — is bracketed on the observable clock and charged to
  the §5 `NET_BUDGET_MS` budget, which is this seam's **own** bound rather than a
  share of the compute budget (§5: a blocked socket burns no CPU, so the two
  resources cannot be priced in one unit). It is enforced **at this seam**: the
  cache consults what is left of the budget before dispatching, and refuses once
  it is spent — and that refusal, as a recorded fact, is what clears `settled`
  and sets `stopped: "network"` (§5/§10), replacing the old re-read of a deadline
  at conclusion. Metering the wire rather than the run is what makes that name
  honest: the earlier armed-once wall window spanned frot's compute too, so a
  heavy page's own execution spent the *network* budget. The seam check exists
  because the interrupt can only fire between JS instructions: a module graph
  loading through the §4.1 loader is a chain of blocking host fetches with no
  JS in between, which would otherwise outrun the budget unchecked. Overshoot
  is bounded to the one in-flight request. Memory is bounded by *bytes*:
  **`SUBFETCH_BYTES = 64 MiB`** of response body pooled across the call — the
  frozen cache is the network-side analogue of the engine heap and takes the
  same allowance as `JS_MEM_LIMIT` — on top of transport's per-response
  16 MiB cap (`fetch::MAX_BODY_BYTES`, shared with stylesheets and the
  document fetch). Both refusals surface through the unified §5/§10 channel
  (counted; named under `--js-errors`).

  There is deliberately **no request-count cap**. `SUBFETCH_MAX = 16` was
  deleted (bl-c7e9, field trial 2026-07-19): a count is a proxy for no real
  resource — it prices a 200-byte chunk and a 16 MiB bundle identically — and
  modern bundlers code-split into 30–100 chunks, so the proxy tripped on
  essentially every modern app (linear.app, vercel.com, figma.com,
  angular.dev) while time and memory stood idle (golden fixtures settle in
  ~9–16 ms of the 1 s budget). Worse, it corrupted the settle signal: a run
  whose chunk loads were *refused* reported `settled: true` — false
  quiescence. With the cap gone, `settled` has exactly one meaning (§5
  quiescence within the run's bounds) and each resource has exactly one bound
  **in its own unit** (`bl-8dc0` split the first): compute — `EXEC_CPU_MS`
  (CPU time); network — `NET_BUDGET_MS` (wire time); engine heap —
  `JS_MEM_LIMIT`; fetched bytes — `SUBFETCH_BYTES`. A page that genuinely needs
  more than a budget allows now dies honestly of the resource it actually
  exhausted (`settled: false`, plus the `stopped` name, §10), not of an
  arbitrary count masquerading as completion.
- **Concurrent initial-script warm (landed, `bl-08f6`).** *(Supersedes the
  "fetches sequentially… deliberately not built" note below — the principled
  lever it named is now built.)* Before the source-ordered script queue drains,
  the run **preload-scans** the parsed document for its initial external
  `<script src>` (classic + module) and warms the frozen cache for all of them
  **concurrently** — `Subfetch::warm` → the one `fetch::fetch_many` primitive the
  CSS gather also rides, at most `POOL_PER_HOST` in flight, folded into the cache
  in one single-threaded pass. It is *parallel dispatch under the same deadline
  and byte pool*: each request is timed out at the §5 deadline's remainder and
  the wave is capped at the `SUBFETCH_BYTES` remainder, so neither bound is
  weakened — only the *latency* is, N serial round trips collapsing toward one
  h2-multiplexed wave. Execution order is untouched: the queue still runs each
  script in document order (a warmed URL is a plain cache hit, served even past
  the deadline since no network is left), so a slow first script and a fast
  second still evaluate first-then-second. Only *statically present* scripts are
  warmed — a script a running script inserts is discovered and fetched when it
  appears, never speculatively prefetched. Transitive module imports stay a
  serial loader chain (they are unknown until their importer is parsed); the
  preload-scanner set is the top-level externals, exactly as in a browser.
  *(2026-11-24, `bl-946c`: the wave's host-time socket deadline is
  `NetBudget::wave_deadline` — the network allowance's remainder, capped at
  `TIMEOUT_SECS`. The remainder is read on the budget's own clock and becomes a
  host duration only when that clock is host-paced; on a test's manual clock a
  live allowance waits the ceiling and a spent one waits nothing, so a loaded
  host cannot time a wave out that the meter would have let finish.)*
- **Per-destination request metadata (landed, `bl-20ec`).** *(Supersedes the
  earlier "subfetches stay honest-minimal" deferral: full per-`Dest` subresource
  fidelity is now cheap because it derives from one place.)* One derivation —
  `fetch::request::derive_headers` — builds the protocol-correct ordered header
  set for **every** request from `(Intent, target, initiator, caller -H)` against
  the pinned Firefox ESR persona (`identity.md` §4), replacing the old
  `DOCUMENT_HEADERS` const and the ad-hoc `fetch::fetch` subfetch policy. A
  navigation carries `Accept: text/html,…`, `Upgrade-Insecure-Requests`,
  `Sec-Fetch-Dest: document` / `Mode: navigate` / `Site: none` / `User: ?1`,
  `Priority: u=0, i`; each subresource carries its own honest set instead — a
  stylesheet `Sec-Fetch-Dest: style` / `Mode: no-cors`, a classic script
  `script` / `no-cors`, a module `script` / `cors`, a `fetch`/XHR `empty` /
  `cors`, each with its own `Accept` and `Priority`, and a `Referer` /
  `Sec-Fetch-Site` computed from URL facts (`none` / `same-origin` / `same-site`
  / `cross-site`) under Firefox's `strict-origin-when-cross-origin` policy. The
  rule the old bullet stated still holds — a subresource is *not* a navigation,
  so it never carries navigate-mode `Sec-Fetch` — but the fix is now to send the
  *right* per-destination metadata, not the minimal one. Credentials and custom
  `-H` never leak cross-origin; the caller `-H` is the final same-origin
  override. The exact ordered wire set is pinned for all five intents on both h1
  and h2 by `fetch::request::recorder`.
- **`data:` URLs are decoded, not fetched (landed, `bl-91bf`).** A `data:` URL
  *is* its own response, so it never reaches the transport: `src/js/subfetch/
  data.rs` decodes it (percent-decode, then forgiving-base64 when the media type
  ends `;base64`) and returns a frozen 200 whose `Content-Type` is the
  declared media type, so a reader decodes its bytes on the shared
  `decode_body` charset path — a `;charset=` parameter means exactly what a
  `Content-Type` header means. Every §6 consumer
  gets it from the one seam: an external `<script src="data:…">` runs in its
  queue position, and `fetch`/XHR/`import` read the same bytes. **The network
  deadline does not apply** — there is no dispatch to bound, and a decode is not
  a refusal, so an inline script never makes a run `stopped: "network"` and never
  appears in resource timings. **The byte pool does** — the decoded body charges
  `SUBFETCH_BYTES` exactly as a fetched body would, so a page cannot inline its
  way past the bound. It is deliberately *not* cached: the cache key would be the
  payload itself, so freezing would store the bytes twice to make a pure decode
  repeatable, and `warm` skips data URLs because they have no round trip to hide.
  An undecodable payload is one counted §10 error, as a failed fetch is.
- Absent-by-design channels: `WebSocket`/`EventSource` are undefined (feature
  detection falls through); `navigator.sendBeacon` returns `false` — where the
  platform spec offers a legal denial, prefer it over an exception.

## 7. Environment shims — no persistence

Every object in this section is a **WebIDL interface**, not an object literal:
its members live on a prototype in Gecko's own member order, and the instance
owns nothing (the one measured exception is `location`, which is
`[LegacyUnforgeable]` and really does own its whole surface). Read off Firefox
153.0esr and recorded in `identity.md` §3.17, 2026-08-12 (`bl-643d`) — before
that, a page walking any of them read frot's implementation instead.

- `localStorage` / `sessionStorage`: real `Storage` semantics, in-memory,
  born empty, discarded at exit. Pages that gate on its *existence* work;
  nothing survives the process (VISION: no persistence).
- `document.cookie`: reads/writes the one per-invocation cookie jar the transport
  owns (`bl-6dad`, `identity.md` §9), born empty, discarded at exit — not a
  separate string. HttpOnly cookies never enter JS; a JS write feeds a later
  same-origin GET (OQ-3, resolved).
- `indexedDB`: **present, but stateless (`bl-8dde`, LANDED).** The §10 coherence
  bar makes absence a louder tell than a costume (Firefox has it), so `indexedDB`
  is a Firefox-shaped `IDBFactory` (branded native, the `IDB*` interface zoo with
  `[object …]` tags and "Illegal constructor" throws; `IDBVersionChangeEvent` an
  `Event` subtype) and feature detection passes. frot persists nothing (§7), so
  there is no backing store: `open()`/`deleteDatabase()` return a real,
  permanently-`pending` `IDBOpenDBRequest` whose `onsuccess`/`onupgradeneeded`/
  `onerror` **never fire** — the declared residual (`identity.md` §11). That
  silence is *less* detectable than an error, because a real fresh `open()`
  succeeds, so an error callback would contradict the persona. `databases()`
  honestly resolves to `[]`; `cmp()` is a real synchronous key comparison, and
  `IDBKeyRange` — a pure value object, so it needs no store — is REAL, statics and
  all (`bl-6438`: `only`/`lowerBound`/`upperBound`/`bound`, and `includes` over the
  same comparison, in Firefox's measured enumeration order). Apps
  that gate on *existence* work; apps that *await* an open fail into the §10
  outcome story.
- `navigator.permissions` / `Notification`: **present, but no grant (`bl-1548`,
  LANDED).** Firefox exposes both; the §10 coherence bar makes absence a louder
  tell than a costume, so `navigator.permissions` is a branded `Permissions`
  whose `query({name})` returns a `Promise<PermissionStatus>` (branded, `[object
  PermissionStatus]`, `state`/`name`/`onchange`, EventTarget), and
  `window.Notification` is a branded, constructable interface (static
  `permission`/`maxActions`/`requestPermission`). Every value is fixed / never
  random: on a FRESH profile nothing is granted or denied, so `query()` resolves
  the state a real Firefox resolves on a fresh profile — `'prompt'` for eight
  names and `'granted'` for `screen-wake-lock`, measured on 153esr (`bl-1ab7`,
  identity.md §3.12), which also re-verified the `PermissionName` enum itself; an
  unrecognised name **rejects** with the coherent `TypeError`),
  `Notification.permission` is `'default'`, and `requestPermission()` resolves an
  honest `'default'`. frot raises no prompt and shows no notification — a
  constructed `Notification` fires no event; `onchange`/`onclick` **never fire** —
  the declared residual (`identity.md` §11). This is exactly what a real,
  un-prompted page sees, so it is coherent, not a wrong value: asking for a grant
  frot cannot make would be the louder tell. Pure JS over `brand.js`, no syscall.
- `navigator` / `location`: `location` *assignment* is navigation — a counted
  no-op; frot takes an impression of one document, it does not browse.
  *(2026-11-22, `bl-99b7`: still counted, still never followed — but a
  request to reload **this** document (`location.reload()`, or
  `assign`/`replace`/`href=`/`location=` with its own URL by HTML's navigate
  rule) is reported to the host, which may re-issue the caller's URL once:
  `challenge.md` §12.)*
  **The `navigator` identity surface derives from the profile (`bl-3972` LANDED,
  `docs/design/identity.md` §4/§8).** Every fact — `userAgent`/`appVersion`/
  `appName`/`appCodeName`/`product`/`productSub`/`vendor`/`vendorSub`/`platform`/
  `oscpu`/`language`/`languages`/`doNotTrack`/`buildID`/`hardwareConcurrency`/
  `maxTouchPoints`/`cookieEnabled`/`onLine`/`pdfViewerEnabled` and the
  `plugins`/`mimeTypes` PDF-viewer arrays — flows through **one** syscall,
  `__frot_env_profile()`, which returns a JSON payload the prelude parses once
  (`src/js/prelude/navigator.js`). No identity literal lives in the prelude (I1).
  `userAgent` and `language`/`languages` come from the *effective*
  UA and `Accept-Language` (the `-H`-overridable strings on `Env`), the **same
  source** as the HTTP headers, so wire and JS cannot disagree. `appVersion` does
  not: Gecko freezes it at `5.0 (<window system>)` regardless of the UA, so it
  comes off the pinned profile (`bl-6491`, identity.md §4.2). This closes the
  measured incoherences (`languages: ['en-US']` vs Firefox's `['en-US','en']`,
  `doNotTrack: null` vs `'unspecified'`, the old UA/JS-UA gap, missing
  `oscpu`/`vendorSub`/`buildID`/`pdfViewerEnabled`). `webdriver: false` stays —
  *truthful*, not a costume. The shim is **Firefox-shaped**: `navigator` is a
  branded `Navigator` instance (`[object Navigator]`, `instanceof Navigator`) with
  every fact an enumerable accessor on `Navigator.prototype` (not an own data
  prop), matching Firefox's descriptor shape — so brand/prototype/descriptor
  probes pass, not just values.
- **`document.title` and `document.referrer` (`bl-dc63`, 2026-11-24; found
  tracing Cloudflare's post-challenge script, which reads both).** Measured
  on Firefox 153.0esr (`src/js/tests/title/`). `title` is "the title
  element" — the first `<title>` not inside SVG/MathML — read as its child
  text with ASCII whitespace stripped and collapsed (`''` with none); a write
  replaces that element's text, or appends a new `<title>` to the head, or
  with no head does nothing. `referrer` is the `Referer` the document's
  navigation put on the wire (`FetchResult.referrer` → `Env.referrer` →
  `__frot_referrer`): `''` for the typed navigation, the refreshing document
  after a followed meta refresh, and `''` in an iframe's initial
  `about:blank`. One fact, one home — the wire — so whatever frot sends,
  the page reads.
- **Focus** (`bl-3a36`, found live: TodoMVC's deployed React shell dies in the
  commit phase on `autoFocus && stateNode.focus()` — React catches the throw
  via `captureCommitPhaseError` and, with no error boundary, unmounts the whole
  root: a settled run, one `report` message "not a function", an empty shell
  still reading needs-js. The vendored react19 golden carries the identical
  commit code but its app never sets `autoFocus`, which is exactly why the
  golden passed while every deployed bundle that autofocuses died). One
  document-level fact — `document.activeElement`, initially the body — that
  `focus()`/`blur()` move, firing `blur` on the loser then `focus` on the
  gainer through the ordinary listener registry. Focusability follows Firefox
  (form controls except `input[type=hidden]`, unless disabled; a/area with
  `href`; anything with `tabindex`/`contenteditable`; all else a silent
  no-op). **Page-driven only**: §11's "the lifecycle events are the only events
  the host ever dispatches" holds — frot never focuses anything by itself
  (native `autofocus` processing at load is deliberately not performed), so a
  focus event exists only because a page script called `focus()`, exactly like
  `dispatchEvent`.

  > **Superseded 2026-11-22 (`bl-bc6d`).** Focus is no longer a fact kept in
  > the prelude: it lives in the arena (`dom/live.rs`) beside the open
  > popovers and modal dialogs, written by `focus()` / `blur()` /
  > `showModal()` / `close()` / `showPopover()` / `hidePopover()` through the
  > `syscall/live.rs` group and read by both `document.activeElement` and the
  > selector engine (`css/focus.rs` `focused_element`), so `:focus` follows a
  > script and the two cannot disagree. An untouched page's `activeElement` is
  > its `autofocus` element, as in a browser after load — frot reports that
  > state but still dispatches no event for it. *(2026-11-24, `bl-4248`: from
  > the autofocus flush after `DOMContentLoaded` on; before it, `<body>`.)* What may take focus is one
  > rule, the one `autofocus` obeys, measured in Chrome 158 (`css.md`, state
  > pseudo-classes): `area` and a non-integer `tabindex` no longer qualify.
  > Opening a dialog focuses its first `autofocus` descendant that can take
  > focus, else its first that can, else the dialog; showing a popover
  > focuses its first `autofocus` descendant. Not modelled: a modal dialog
  > making the rest of the page inert, light dismiss between popovers, and
  > the focus a closed dialog hands back.
  > *(2026-11-24, `bl-ed2e`: the toggle events are modelled —
  > `prelude/toggle.js`, measured on Firefox 153.0esr and Chrome 158,
  > `tests/fixtures/fidelity/toggleevents.html`. Showing a popover or dialog
  > fires a cancelable `beforetoggle` (ToggleEvent, closed→open) first, and a
  > cancelled one is not shown; hiding — by `hidePopover()`, `close()` or an
  > auto popover's light dismiss — fires it open→closed, not cancelable. A
  > `toggle` follows on a later task, coalesced per element (the first
  > change's `oldState`, the last's `newState`, re-queued at the back), and a
  > `<details>` whose `open` attribute comes or goes, the parser's included,
  > fires `toggle` alone. `dialog.requestClose(v)` fires a cancelable `cancel`
  > and, uncancelled, closes with `v`. `close` and `toggle` tasks run in queue
  > order, as Firefox runs them; Chrome runs every `toggle` first.)*
  > *(2026-12-18, `bl-e5fa`: the focus a closed dialog — and a hidden
  > popover — hands back is modelled, measured on Firefox 153.0esr
  > (`js/tests/focusmove.rs`). Each records what was focused when it opened;
  > closing or hiding it, if focus is still inside, moves focus back there
  > with `blur`/`focusout`/`focus`/`focusin`. With nothing to go back to —
  > nothing was focused, or that element can no longer take focus — nothing
  > moves and nothing fires, though the focused element is now hidden.
  > Chrome blurs in that case; frot did too until this ball.)*
  > *(2026-12-18, `bl-3cd1`: a shown popover whose `popover` attribute
  > changes state — removed, or auto/hint/manual to another (an unknown
  > value is manual; `''` and `AUTO` are auto) — is hidden, measured
  > (`js/tests/popattr/`): hidden first (a `beforetoggle` listener already
  > sees it closed), then `beforetoggle` open→closed, then focus back through
  > the same routine (`focus.js` `giveBack`), and a `toggle` queued only if
  > it is still a popover. toggle.js's attribute seam, which already watched
  > `<details open>`, does it.)*
  > *(2026-12-18, `bl-7f29`: only an auto or hint popover records where focus
  > was when it is shown; a manual one records nothing, so hiding it — or
  > changing its state — gives nothing back (popattr keys `manualHide`,
  > `manualToHint`, `hintHide`). Not built: Firefox then blurs the hidden
  > focused element on a later task, the focus fixup (`bl-0567`); frot
  > leaves it focused, declared in `popattr.rs`.)*
  > *(2026-12-18, `bl-52e4`: `HTMLElement.popover` reads the same state
  > (toggle.js `kind`: null, `auto`, `hint` or `manual`) and writes the
  > attribute — `null` or `undefined` removes it, anything else is set as
  > its string — so `p.popover = null` on a shown popover hides it through
  > that seam, measured (`popattr` keys `reflect`, `idlNull`, `idlManual`).)*
- **EventTarget is one interface, not a per-object stamp (`bl-6438`).** Its three
  methods live on `EventTarget.prototype` over the one listener registry
  (`events.js`, split out of `loop.js`, which keeps only WHEN the host fires), and
  every event-bearing masquerade inherits it — `Worker`, `SharedWorker`,
  `MessagePort`, `PermissionStatus`, `Notification`, `IDBRequest`, `AbortSignal`.
  Measured: `Object.getPrototypeOf(Worker.prototype).constructor.name` is
  `EventTarget` on Firefox, and `Worker.prototype` owns six properties, none of
  them a listener method (identity.md §3.14). frot flattened three no-op copies
  onto each prototype, which also swallowed the listeners a page registered and
  dispatched itself.
- **EventTarget + abort surface (`bl-e81b`, found live: the Vite/React-Router
  template died "You cannot render a `<Router>` inside another `<Router>`" —
  an error about frot, not the app; the deployed bundle renders exactly one
  Router).** The measured chain: Radix-style libraries park closed popover
  content in `createPortal(children, new DocumentFragment())`, React listens
  on every portal container (`listenToAllSupportedEvents`), and the staging
  fragment's missing `addEventListener` threw mid-render; React's unwind then
  misaligned its shared context cursor stack, and the retried render read
  another provider's value out of react-router's LocationContext — the
  nested-Router invariant was the corruption's symptom, three causes
  downstream of the divergence. The surface, Firefox 140esr's base contract:
  a fragment and every node inherit `EventTarget.prototype`'s trio
  (one listener registry in `events.js`, keyed by the target object);
  **`EventTarget`** is a global, constructable interface whose own
  `instanceof` also matches by the trio's shape, so `window` and `document`
  answer true without inheriting it; and
  **`AbortController`/`AbortSignal`** (`prelude/abort.js`:
  `abort`/`reason`/`onabort`/`throwIfAborted`, statics
  `abort`/`timeout`/`any`, timeout on the §5 virtual clock) exist with real
  state-and-event semantics. Deliberate residual: no subfetch integration —
  §6's once-then-frozen network has nothing cancellable, so aborting only
  marks the signal, which is exactly the fact these libraries read back. The
  env-contract fixture pins the surface; the `vite-react-tailwind` field
  fixture replays the whole page end-to-end.
- `screen` / `devicePixelRatio` / visibility (`bl-1cb7`, LANDED): a branded
  `Screen` (`screen.width`/`height`/`availWidth`/`availHeight` = the persona's
  1920×1080 screen pin — the 1280×720 layout viewport until `bl-ca20`, identity.md §8), `colorDepth`/
  `pixelDepth` = 24 and `devicePixelRatio` = 1 from the profile, `screenX`/`Y` and
  the scroll offsets 0, `document.visibilityState: 'visible'` / `hidden: false` /
  `hasFocus(): true` (one foreground impression). Coherent by construction: screen
  == avail == window viewport.
- `Intl` (`bl-ac8d`, LANDED): quickjs-ng ships without `Intl`, whose absence is a
  loud tell, so the prelude provides the low-entropy subset a page reads to detect
  locale/timezone — `Intl.DateTimeFormat().resolvedOptions()` returns `{locale,
  calendar:'gregory', numberingSystem:'latn', timeZone, …}` with `locale` the
  profile locale and `timeZone` pinned `UTC` (§9 determinism; a declared residual,
  §11). Full `NumberFormat`/`Collator`/relative-time formatting is a residual.
- `crypto` (`bl-cf3a`, LANDED): `crypto.getRandomValues`/`randomUUID` from **real
  OS randomness** (`/dev/urandom` via `__frot_random_bytes`), with the browser
  argument/quota/error contract (integer-typed view or `TypeMismatchError`, >65536
  bytes → `QuotaExceededError`) enforced in JS. Not deterministic and not pinned;
  separate calls share no state (OQ-2). `crypto.subtle` is a real, partial `SubtleCrypto` since 2026-11-17
  (`bl-0647`, widened by `bl-db8f`: SHA digests, HMAC, PBKDF2, HKDF and AES in
  CBC/CTR/GCM/KW over eight `__frot_subtle_*` syscalls; `subtlekey.js` +
  `subtlealg.js` + `subtle.js`; and by `bl-0cae`, 2026-11-23: ECDSA, ECDH, Ed25519 and
  X25519 in `subtlepk.js` over seven more; and by `bl-2763`, 2026-11-24: RSA in
  `subtlersa.js` over five more, the part the provider computes) — what it does and does not
  implement is **identity.md §3.19 and §11**, not this document's §11
  (Non-goals). `isSecureContext` (`bl-b0f8`) gates it and `randomUUID`.
- **Native-code branding** (`bl-3926`, LANDED): frot's web APIs are JS over
  `__frot_*` syscalls, so an un-branded `fetch.toString()` would leak prelude
  source and the name `frot`. **One** `Function.prototype.toString` wrapper backed
  by **one** WeakMap registry (`src/js/prelude/brand.js`) makes every registered
  web API read `function name() { [native code] }`; a non-enumerable
  `__frot_brand`/`__frot_iface` pair is the registry the persona surface and the
  six later capability balls extend — no second wrapper, no per-call-site patch.
  `nativebrand.js` sweeps the whole existing surface last. *(Residual: the raw
  `__frot_*` syscall **names** remain enumerable on `globalThis`; hiding them is a
  separate concern, tracked apart from this branding of `toString`.)*
- `history`: in-memory, born fresh (`state: null`, `length: 1`,
  `scrollRestoration: 'auto'`), discarded at exit. SPA routers read
  `history.state` on first render; absent, they throw. `pushState`/
  `replaceState` set `.state` (the only fact read back) — `pushState` also
  bumps `length`; `go`/`back`/`forward` are no-ops. They do **not** mutate
  `location`: it stays the honest fetched URL (location is a static fact),
  because frot takes one impression and routers pick their initial route from
  that location. A page that genuinely needs `location` to reflect `pushState`
  is a separate concern.
- `URL` / `URLSearchParams`: WHATWG subset routers reach for
  (`new URL(location.href)`, `url.searchParams`). Parsing is delegated to the
  Rust `url` crate through the `__frot_url_parse(spec, base)` syscall — the
  **single source of URL semantics**, shared with `location` via one `decompose`
  helper; there is no second URL parser in JS. `new URL` **throws** a
  `TypeError` on an invalid URL (unlike `location`, a fact that empties);
  base resolution rides `Url::join`. `URLSearchParams` is built in JS over the
  parsed `search` string; editing a URL's `searchParams` re-serializes back into
  its `search`/`href` (string surgery on the authoritative href, not a re-parse).
- Viewport size is a fixed **1280×720** (`layout.rs`
  `VIEWPORT_WIDTH`/`VIEWPORT_HEIGHT`; a constant, not a flag). `window.inner*`
  and `window.outerWidth` report it; `outerHeight` is it plus the persona's
  86px of browser chrome (`bl-9663`, 2026-11-23 — was inner == outer, a window
  no browser has; identity.md §8); pages that
  gate desktop chrome on `window.innerWidth` (mdbook does) get the honest width
  instead of `undefined`/NaN → the mobile branch.
- `matchMedia`: delegates to the CSS engine's media-query evaluator
  (`src/css/media.rs`, via the `__frot_media_matches` syscall) — the same
  authority `@media` blocks cascade through, so CSS and JS can never disagree.
  Width/height queries in `px`/`em`/`rem` (`em`/`rem` at a **16px** root
  font-size, so `80em == 1280px`) evaluate against the fixed viewport;
  `screen`/`all` match, `print` does not; `and`/comma/`not`/`only` are
  understood; anything unknown matches never. `getContext('2d')` on canvas is a
  **coherent, deterministic fingerprint masquerade** (`bl-05e6`, identity.md §11):
  a branded `CanvasRenderingContext2D` whose draws fold into a profile-seeded
  digest, so `toDataURL`/`getImageData` are stable across invocations and vary with
  content — its property surface, `getContextAttributes()` and the twelve
  `TextMetrics` fields were read off the binary (`bl-d22f`, identity.md §3.13),
  which also DELETED `imageSmoothingQuality`, a property Gecko does not implement; `getContext('webgl')`/`'webgl2'` are the **same masquerade** (`bl-f624`,
  §11): branded `WebGL`/`WebGL2RenderingContext` contexts with masked
  masked `VENDOR` (`"Mozilla"`) with the generalized renderer `"llvmpipe, or
  similar"` in both the `RENDERER` and `UNMASKED_RENDERER_WEBGL` slots, via
  `WEBGL_debug_renderer_info`, and deterministic `readPixels`/`toDataURL`.
  `Worker`/`SharedWorker`
  are **present as coherent,
  non-executing constructors** (`bl-342a`, §11): feature detection sees a
  Firefox-shaped surface, but no thread is spawned. `serviceWorker`: absent.
  `WebAssembly`: **built** (ruled 2026-12-21, `bl-2b33`) — a real interpreter
  behind Firefox 153's JavaScript API, bounded by the same CPU deadline and
  memory cap as scripts; the design is §26. It was absent until then.
- **Observers (`bl-07ab`) — the decision lives HERE; the env-contract fixture
  derives from it.** All three were previously pinned absent only in a fixture
  comment — a loud persona tell (Firefox 140esr has all three) and a crash
  class: bundles construct them unguarded at module top level (the Vite
  modulepreload polyfill every Vite production build inlines reaches
  `new MutationObserver` whenever its relList early-return misses), and the
  whole module dies as a count-only §10 error `--js-errors` cannot even name.
  - **`MutationObserver` is GENUINE**, implemented at the mutation-syscall
    seam. Every tree/attribute/text mutation reaches the arena through exactly
    five prelude-visible syscalls (§2/§3: `__frot_insert_child`,
    `__frot_detach`, `__frot_set_attr`, `__frot_remove_attr`,
    `__frot_set_text`), so ONE wrapper set over those five
    (`src/js/prelude/observer.js` captures the raw functions and republishes
    the names wrapped) yields real `MutationRecord`s with **no new Rust
    surface** and no per-API hooks: childList (added/removed NodeLists with
    true siblings; the arena auto-unlinks on insert, so re-parenting is
    honestly a *move* — a removal record then an addition record), attributes
    (`attributeName`, `oldValue` captured before the write), characterData
    (`oldValue`). Subtree matching is a parent-chain walk — O(depth) per
    mutation, never a subtree scan — with observations keyed by `NodeId` and a
    `document` sentinel matched only for connected nodes. Delivery is a
    microtask on the engine job queue (§5), the spec's own timing; a callback
    that itself mutates schedules a fresh round (re-entrancy = a new batch,
    terminated by the page going quiet or the §5 CPU budget); a *throwing*
    callback routes through the §10 `reportError` channel (counted, message
    captured). A page that never constructs an observer pays one guard per
    mutation — measured inside the §5 CPU-guard margin. Granularity residual:
    `innerHTML`/`textContent` replacement emits one record per detach/insert
    the seam actually sees, where a browser coalesces a "replace all" into one
    record — the same mutations, finer sliced.
  - **`IntersectionObserver`/`ResizeObserver` do NOT ride MutationObserver's
    coattails** — presence-but-never-firing (the Worker/indexedDB costume) was
    argued and **rejected** for both. The costume defends where real Firefox
    is also silent (an un-messaged Worker, a pending IDB open on a fresh
    profile); here it is not: a real browser **always delivers an initial
    batch** — IO's first update-intersection pass queues an entry per target
    (the previous-threshold index starts at −1), RO always reports the initial
    size — so a never-firing observer contradicts every real Firefox on the
    API's *first* use. And the blast radius inverts versus absence: absent IO
    makes lazy-load libraries fall back to eager loading (a good impression);
    a present-but-dead IO makes them wait forever — content silently never
    renders, a degraded result that looks complete, exactly what VISION
    principle 5 forbids. So both are implemented with a **genuine initial
    delivery** (`src/js/prelude/viewobserver.js`), computed from the same
    per-generation §8 geometry `getBoundingClientRect` serves (structural
    estimates, layout.md §6): IO entries carry the real target box, `rootBounds`
    = the 1280×720 viewport (or the given `root`'s box, `rootMargin` in px/%),
    and `intersectionRect`/`intersectionRatio`/`isIntersecting` computed from
    them at scroll offset 0 — truthful, because frot genuinely never scrolls
    (§11); RO entries where `contentBoxSize == borderBoxSize` is the §8
    borderless model's own contract, and `devicePixelContentBoxSize` matches at
    the profile's devicePixelRatio 1. Delivery is a task on the existing §5
    timer queue (browsers deliver observer batches from the rendering steps —
    a task, not a microtask; frot's one task source is its timer queue, no
    second scheduler). **The declared residual (identity.md §11): after the
    initial delivery, later DOM-mutation-driven geometry changes produce no
    further entries.** That is the one behavioral gap against an idle real
    browser — whose own post-initial deliveries are driven by scroll, resize,
    and animation, none of which frot ever produces — and closing it would
    mean re-diffing layout per observed target per generation: real §5 CPU
    cost for a trigger frot structurally never fires. `unobserve()` then
    re-`observe()` honestly re-delivers the then-current state; an emptied
    delivery wave never invokes the callback with zero entries.

- **Images (`bl-91a4`, Mark's ruling 2026-11-22: "stop hanging").** *Supersedes
  `bl-1404`'s "an image never arrives" (2026-11-21), under which no `<img>`
  ever fired `load` or `error` and a page awaiting one stalled for the whole
  run.* frot fetches no image. Every `<img>` — parsed, created, cloned,
  inserted by `innerHTML`, or `new Image()` — follows one rule, the rule a
  Firefox 153.0esr with images blocked (`permissions.default.image = 2`)
  follows, measured on that binary:
  1. Setting `src` starts a request (the one before it is abandoned and its
     task goes stale): `complete` turns `false`, except for `src=""`, which is
     `complete` at once. Removing `src` abandons the request and fires nothing;
     an `<img>` with no `src` is `complete` and never fires.
  2. On a later task the request ends. A `data:` URL that holds a **whole**
     image frot can size **loads**: `naturalWidth`/`naturalHeight` are read off
     its header (PNG, GIF, JPEG, WebP, BMP, ICO by signature whatever the
     declared type — Firefox sniffs; SVG only when declared `image/svg+xml`,
     sized from the root's `width`/`height`/`viewBox` as Firefox sizes it),
     `currentSrc` is the URL, `load` fires. Anything else — every network URL,
     a non-image or truncated `data:` URL, `src=""` — **fails**: size 0, `error`
     fires. Both events are trusted, do not bubble, and run listeners and then
     the element's `onload`/`onerror` property. *(2026-11-24, `bl-810b`/
     `bl-93c8`: they take the one dispatch path — captured by document and,
     for `error`, window — and the property, or an `onerror=` attribute, is a
     listener in its registration place, §3.)* `decode()` settles with the
     request (`EncodingError` "Invalid image request." with no `src` or when a
     new `src` abandons it, "Invalid encoded image data." when it fails).
  3. The document's `load` waits for its images, as a browser's does: the host
     runs every queued image task (`__frot_next_image`, one macrotask each)
     between `DOMContentLoaded` and `load`; afterwards image tasks run ahead of
     the timers.
  "Whole" is judged by the container (PNG `IEND`, GIF `;` trailer, JPEG `EOI`
  after the frame header, RIFF length), because Firefox fails a header-only
  file. **Residuals:** a whole-but-corrupt `data:` image loads in frot and
  fails in Firefox; AVIF and other formats frot cannot size fail where Firefox
  loads them; EXIF orientation does not swap a JPEG's size; an SVG length in a
  unit other than `px` counts as missing; `loading=lazy` images fail like any
  other (a Firefox would not request an off-screen one at all). The size reader
  is `src/js/syscall/image.rs`, the rule `prelude/imageload.js`, the interface
  (Firefox's 27 `HTMLImageElement.prototype` members) `prelude/image.js`.
  **Measured effect on output (2026-11-22):** the `images` fidelity fixture
  (an `error` handler hiding a broken image, a page awaiting five images) now
  matches Chrome; twelve live script-heavy pages under `--css --js` produced
  the same `text` and `ax` before and after, except Amazon, whose home page
  varies between runs by more than any difference seen. Firefox itself, images
  on vs blocked, showed no text change on the same pages. Sending the GET is a
  separate, open decision: `bl-49f1`.

  *Amended 2026-11-24 (`bl-0e4a`): which URL.* *(Supersedes "frot requests
  `src`", the `--images` residual below.)* The request is for the candidate
  the HTML source selection picks, as Firefox 153.0esr picks it at the
  persona's device pixel ratio 1 and 1280×720 viewport — `currentSrc` names
  it, with or without `--images`. Measured on the rig, page by page; the rule
  is `src/js/syscall/image/source.rs` (`__frot_image_source`), in the order it
  happens:
  1. *The set.* In a `<picture>`, each `<source>` before the `<img>` in order
     is taken when its `srcset` yields a candidate, its `media` matches, and
     its `type` (essence, case-insensitive; empty restricts nothing) is one
     Firefox decodes: png, x-png, apng, jpeg, jpg, pjpeg, gif, webp, avif,
     bmp, x-ms-bmp, svg+xml, x-icon, vnd.microsoft.icon, icon — not jxl, tiff,
     heic, jp2, avif-sequence. Else the `<img>`'s `srcset`, plus `src` as a
     `1x` candidate when the set has neither a `1x` nor any `w` candidate.
  2. *Parsing.* The HTML srcset tokenizer; a candidate repeating an earlier
     one's descriptor is skipped (first wins). `x`: `-`? digits with optional
     fraction, or a bare fraction, optional exponent, not negative (`.5x`,
     `0x`, `1e-1x` valid; `+1x`, `1.x`, `-1x`, `1X` not). `w`/`h`: digits with
     no leading zero, positive (`0400w`, `+400w`, `400.0w` invalid); `h` only
     beside `w`; no descriptor is `1x`.
  3. *Sizes.* The first entry whose media condition (no media type: `screen
     150px` is invalid) holds and whose length is valid, else `100vw`.
     Lengths: px, em/rem (16), vw/vh/vmin/vmax, in/cm/mm/q/pt/pc, unitless 0,
     `calc`/`min`/`max`/`clamp`; negative, percentage and unitless non-zero
     are invalid. `auto` is the `width` attribute (else 300) on a
     `loading=lazy` image and invalid on an eager one.
  4. *Pick.* A `w` candidate's density is its width over the size. Firefox's
     rule: the lowest density not below 1, else the highest; the first on a
     tie.
  5. *Size.* `naturalWidth`/`naturalHeight` (and the `width`/`height` they
     stand in for) are the image's over the density, rounded half up (101×51
     at 2x is 51×26); density 0 leaves it as is.
  6. *Mutations.* Setting or removing `src`/`srcset`/`sizes` on the `<img>`
     starts a new request; the `<img>` entering or leaving a `<picture>`, or a
     `<source>` entering, leaving or changing `srcset`/`sizes`/`media`/`type`
     in one, starts one only when the pick moves. `HTMLSourceElement` now
     reflects `srcset`, `sizes`, `media`, `width`, `height` (Firefox's order).
  **Residuals:** `ex`/`ch` in `sizes` are invalid (Firefox resolves them from
  font metrics); `sizes=auto` reads the `width` attribute, not the laid-out
  width (a CSS or percentage width differs); a media condition takes only
  what `css/media.rs` evaluates (`orientation` and range syntax since
  `bl-455a`; `prefers-*` and boolean forms never match); the pick is made
  once and never re-made on a viewport change (frot's viewport does not
  change). `currentSrc` names the pick from the next microtask, as Firefox's
  does: read in the same task as the set, it is still the previous one
  (`bl-fe54`).

  *Amended 2026-11-24 (`bl-49f1`; Mark's ruling: real image fetching behind a
  flag, default off).* **`--images`** lets an image request leave frot. It
  requires `--js` — bare, it is a usage error, as `--js-errors` is: without
  `--js` nothing observes an image, so the flag would do nothing. Without it,
  everything above holds byte for byte: no image request is ever sent. With
  it, the rule above changes in one place — where step 2 gets the bytes — plus
  the one deferral Firefox applies. In the order it happens:
  1. *Which images.* Every `<img>` whose request step 1 starts — parsed,
     created, cloned, `innerHTML`, `new Image()` — one rule, so **a beacon
     (`new Image().src = url`) is sent.** The one exception is
     `loading=lazy`, which Firefox defers: its request starts only once its box
     intersects the 1280×720 viewport grown by 600 px on every side (measured
     on 153.0esr: requested with its top at 1300 px and at −599 px, not at
     1318 px or −601 px; `visibility:hidden` and zero-size images count,
     `display:none` and detached ones never do). frot asks the prelude's own
     `IntersectionObserver` with `rootMargin: 600px`, so the release is an
     observer task like any other. A lazy image that never intersects stays
     pending — `complete` `false`, nothing fires — as in Firefox (measured).
  2. *The request* is a new fetch Intent, `Image`, with the headers Firefox
     153.0esr sends (identity.md §4.1 `accept_image`, §3.20 image block):
     `Accept: image/avif,image/webp,image/png,image/svg+xml,image/*;q=0.8,*/*;q=0.5`,
     `Sec-Fetch-Dest: image`, `Sec-Fetch-Mode: no-cors`, `Sec-Fetch-Site` and
     `Referer` by the subresource rules, the jar's cookies, `-H` same-origin
     only, and `Priority: u=4, i` when the `<img>` is in the document and not
     lazy as its request starts, else `u=5, i` (detached, `new Image()`, or a
     lazy image the observer released — all measured). Never a `Range` header:
     Firefox sends none.
  3. *When.* An image is fetched on its task, not when `src` is set. Before
     ending an image task the host fetches every queued image URL it has not
     fetched yet in **one concurrent wave** — the preload-warm primitive
     (`fetch_many`, ≤6 per host, h2 multiplexed) — so a page's N images cost
     about one round trip, not N. Each URL is fetched once per run and its
     outcome (a size, or a failure) is remembered; another `<img>` with that
     URL reuses it.
  4. *Outcome.* The whole response is read (the per-response and pooled byte
     limits apply) and sized by the same reader as a `data:` image — raster by
     signature, SVG only when the response declares `image/svg+xml` — plus
     **AVIF**, which the `Accept` above advertises (never advertise what you
     cannot speak): a hand-written ISOBMFF walk, `ftyp` brand `avif`/`avis`,
     whole when the top-level boxes tile the file and include its `mdat` (a
     file cut where `mdat` starts fails in Firefox too, measured), size the
     largest `ispe` under `meta`/`iprp`/`ipco` (the primary image's in the single, alpha,
     grid and thumbnail layouts). The HTTP status is not consulted: Firefox
     loads a 404 that carries a whole image (measured). A size is `load` with
     the real `naturalWidth`/`naturalHeight`; anything else — a transport
     failure, a non-image, a truncated body — is `error`.
  5. *Budget.* Images never compete with the script phase: image tasks first
     run after `DOMContentLoaded`, when every parser-inserted and
     script-inserted script has already been fetched. From then on they spend
     the one `NET_BUDGET_MS` in task order alongside timer-driven
     `fetch`/XHR, a wave's elapsed charged once. When the budget is spent, an
     image not yet fetched fails (`error`) and the run reports the existing
     `stopped: "network"` (settled `false`) — the same fact a refused fetch
     records. No new field, and no separate image budget.
  **Residuals (`--images`):** an in-viewport
  lazy image is released after the document's `load` (by an observer task),
  where Firefox may release it before; the lazy margin is measured from the
  full 1280×720 viewport, where Firefox's root excludes a classic scrollbar,
  against the box frot's layout estimates (no CSS margins or heights,
  `layout.md` §6), and a zero-size box at the viewport origin reads as no box
  (the `IntersectionObserver` sentinel), so such a lazy image never loads;
  AVIF `irot`/`imir` and JPEG EXIF orientation do not swap the size; image
  fetches add no `PerformanceResourceTiming` entry; image tasks still run
  ahead of zero-delay timers, where a browser's network image usually ends
  after them. Only `<img>` is fetched: CSS `background-image`, favicons,
  `<link rel=preload as=image>`, SVG `<image>`, `<input type=image>` and
  `<video poster>` are not requested — none has a load outcome frot models, so
  the difference is on the wire, not in the impression. The size reader is
  `src/js/syscall/image.rs` (AVIF: `image/avif.rs`), the wave `src/js/subfetch/image.rs`, the rule
  `prelude/imageload.js`.

## 8. Geometry reads — the third layout trigger

VISION names JS as the third layout trigger. `offsetWidth`/`offsetHeight`/
`offsetTop`/`offsetLeft`/`offsetParent`/`getBoundingClientRect`/`getComputedStyle`
route through three narrow geometry syscalls — a box read (`__frot_rect`, one
`[x,y,w,h]` the prelude shapes into every `DOMRect`/`offset*`), the offset
parent (`__frot_offset_parent`, a node or `null`) and a computed-style read
(`__frot_computed_style`) — all served from the per-generation cache:

- On demand it computes `Styles` + `Layout` for the **current generation** —
  authored CSS under `--css`, `css::compute_bare` without it (the same rule
  `bboxes` already established) — and caches until the next mutation (§2).
- `getComputedStyle` exposes only what the cascade actually computes
  (`display`, `visibility`, `position`, the flex reorder keys); unknown
  properties return `""`. No pretense of a full computed-style set.
- `offsetParent` (`bl-a111`) is Firefox 153's answer, a query held nowhere —
  the rule, the measured table of what makes a containing block, and what
  stays different are `layout.md` §6.1. `offsetTop`/`offsetLeft` are measured
  from it: the box's origin minus the offset parent's, the viewport's when it
  is `null`. It is an `HTMLElement` accessor (getter only, enumerable,
  configurable, between `style` and `offsetTop`), so an SVG or MathML element
  has none, as measured.
- `clientWidth`/`clientHeight` equal `offsetWidth`/`offsetHeight`: frot's model
  is borderless and scrollbar-less (`layout.md` §6 parses no border/padding), so
  content box == border box. The one exception is the `documentElement`, which
  reports the **viewport** (1280×720) as browsers do — the primary way a page
  reads viewport size.
- Geometry answers inherit the layout approximation contract wholesale
  (`docs/design/layout.md` §6): structural estimates, not pixel truth.

## 9. Pipeline ordering

```
fetch ─► parse ─► JS (mutates, §2–§8) ─► needs::detect ─► css ─► layout ─► view
```

Two moves against today's `run.rs`:

- **JS runs before the cascade** — the cascade and layout must see the final
  DOM, and JS-inserted `<style>`/`<link>` sheets get collected naturally
  because sheet collection reads the post-JS document. Mid-execution style
  reads are served per-generation (§8), so ordering stays coherent.
- **`needs::detect` moves after JS when `--js` is on.** The detector's
  question is "is the impression *under this recipe* empty" — the recipe now
  includes JS. Same detector, same invariant, run at the right time.

## 10. Honest signals

- **`needs: ["js"]` survives `--js`, unchanged.** VISION: "Sites that exceed
  the shim get needs-js, same as before. The boundary moves; it doesn't
  disappear." The SPA-shell heuristic re-runs on the post-JS document: if the
  app rendered, body text is non-empty and no signal fires; if the shim was
  insufficient, the impression is still a shell and `needs-js` now means
  "needs more JS than frot can give — use a real browser." **Outcome-based,
  not exception-based:** scripts throwing is normal web weather; an empty
  impression is the honest trigger. Zero new detector mechanism.
- **Additive envelope block** (fields only added, never renamed):

  ```json
  "js": { "scripts": 14, "errors": 2, "settled": true }
  ```

  `scripts` = scripts executed, `errors` = counted failures (§4–§7 throws,
  unhandled promise rejections, refused/failed subfetches — which surface as
  those same rejections/throws, §6 — and unhandled errors surfaced via
  `reportError`/`window.onerror`/a dispatched window `'error'` event that nothing
  suppresses, the channel frameworks like React ≥16 use to *catch* a render
  crash rather than throw, so a dead app does not read `errors: 0`), `settled`
  = the §5 loop reached quiescence within its bounds. Unhandled-rejection counting is wired at the engine
  seam via quickjs's host rejection tracker, which hands each rejection to the
  realm's prelude (`rejection.js`, `bl-293b`, below). This is the honesty channel for
  *partial*
  execution that outcome detection can't see — a budget-killed run that still
  rendered something must not look complete. Emitted only when `--js` is on.
- **`stopped` names *which* bound ended a run (`bl-8dc0`).** Additive, and present
  **only** when `settled` is `false` — a settled run has no bound to name, so the
  field's absence is its own record (the §5/`bl-c7e9` posture: don't store what
  the other field already says):

  ```json
  "js": { "scripts": 9, "errors": 0, "settled": false, "stopped": "budget" }
  ```

  Two values, because §5 now bounds two different resources and they are two
  different facts about the world:
  - `"budget"` — the `EXEC_CPU_MS` compute budget was exhausted. **The page is
    heavier than frot underwrites.** Host-independent: a retry on a quieter box
    returns the same verdict, so the actionable answer is a real browser, not a
    retry.
  - `"network"` — the run spent its whole `NET_BUDGET_MS` of wire time and the §6
    seam refused a further dispatch. **The transport was slow, not the page.**
    A retry may legitimately differ. True by construction since `bl-79dc`: only
    real dispatch can spend that budget, so this name can no longer be reached by
    a page that merely computed for a second.

  This is the answer to "a page that needs JS frot cannot run is not the same
  fact as a page frot ran out of time on." `status: "needs"` stays outcome-based
  (§10 first bullet) and is unchanged; `settled` says whether the impression is
  complete; `stopped` says what truncated it. Three fields, three questions, no
  overlap — and no new flag: the block is already emitted under `--js`.
- **Opt-in error messages behind `--js-errors`** (bl-3356). `errors` answers
  *how many*; `--js-errors` adds *what they said*, a bounded array on the `js`
  block — present only with the flag, `errors` always present and unchanged:

  ```json
  "js": { "scripts": 14, "errors": 2, "settled": true,
          "messages": [ { "kind": "throw",  "text": "TypeError: x is not a function" },
                        { "kind": "report", "text": "Minified React error #418" } ] }
  ```

  The flag **requires `--js`** — bare, it is a usage error (exit 2, no envelope),
  mirroring the `-H`/`file://` gating. Capture is unconditional but bounded to
  `MESSAGES_MAX` (**32**, a constant, not a flag — like `SUBFETCH_BYTES`): a noisier
  page keeps climbing `errors` while the detail array stops at the first 32. Each
  message's *text* is bounded too, at `TEXT_MAX` (**200** characters, ellipsis
  marking the cut, `bl-91bf`): a diagnostic names a failure, and a message whose
  text is itself a payload — a `data:` script source, a thrown megastring — must
  not copy the page into the report. Two bounds, one per dimension: how many, and
  how big each. Three
  `kind`s **carry a message** (message in hand at the seam, cheap):
  - `throw` — a script/module top-level exception (`EvalError::Exception`, `js.rs`
    `tally`), the message quickjs surfaced; a module's rejected evaluation
    carries the same text, through `__frot_report_error(text, 'throw')`
    (`bl-f92e`, below).
  - `report` — `reportError` / `window.onerror` / a dispatched window `'error'`
    the shim reported (the bl-249c channel: a React ≥16 render crash is *caught*
    and reported, never thrown, so this is what makes a dead app's messages
    visible, not just counted). Carried through `__frot_report_error(text)`.
  - `subfetch` — a failed/non-2xx external `<script src>`, captured by its spec so
    the operator learns *which* bundle went dark.

  Three classes stay **count-only** (still in `errors`, no message): unhandled
  **rejections** (the engine net-counts via quickjs's tracker; a late `.catch`
  un-counts, so attaching a stable message is invasive), refused **navigations**
  (a `Denials` no-op carries no per-event detail beyond a constant), and
  **timer / lifecycle-listener** throws (`loop.js` `fire`/`__frot_next_timer`
  catch and return counts only; reaching their messages is invasive). This keeps
  the capture set to the seams where a meaningful message is already in hand.
  > *Superseded in part 2026-11-24 (`bl-810b`):* a **listener** throw — any
  > event, host-fired or page-dispatched — is now reported on the one dispatch
  > path (§3), so it is a `report` carrying its message (`Error: boom`), and
  > is not counted when a window `error` listener or `window.onerror` handles
  > it. Before, a lifecycle listener's throw was counted bare and a
  > page-dispatched event's was lost entirely. Timer callback throws stay
  > count-only. `reportError(e)`'s text is likewise the ErrorEvent's message,
  > `Error: boom-report` rather than `boom-report` (Firefox 153.0esr).

  > *Superseded in part 2026-12-24 (`bl-f92e`):* **every uncaught exception
  > is reported**, as HTML's "report the exception" does. Before, only a
  > listener's throw and `reportError` reached the window: a classic
  > script's top-level throw was counted and captured but `window.onerror`
  > never ran; a module's top-level throw, a dependency's, a rejected
  > top-level await were counted with **no message** and no event; a timer
  > callback's throw was counted bare. In the order it happens now: the
  > engine seam that catches the exception — a classic script's eval, an
  > inserted script's, a module graph that fails to link, a module's
  > evaluation promise rejecting (whenever it settles) — hands the value to
  > `engine::report`, which dispatches a trusted, cancelable `ErrorEvent` at
  > that realm's window through the one dispatch path (`events.js` `report`,
  > quiet: it counts nothing). If a handler canceled it (`onerror` returning
  > `true`, `preventDefault`), nothing is counted. Otherwise a script's is a
  > `throw` with the text it always had (`Error: <message>` and the stack);
  > a module's rejected evaluation the same text, through the report syscall
  > because it may settle after its script's turn. A timer callback's throw
  > goes through `report` itself, so it is now a `report` with its message.
  > The budget's interrupt is uncatchable and is never reported — the run's
  > stop is its record. A module graph that failed to **fetch** is not an
  > exception at all: the loader counts the failure (`Engine::fetch_failures`),
  > so `eval_module` returns `EvalError::Fetch`, the `<script>` — inline or
  > external — hears `error`, and the window hears nothing; it is still one
  > counted `throw` with the loader's text. Measured on Firefox 153.0esr over
  > a loopback site (`src/js/loader/tests/report.rs` pins the log each page
  > kept): classic, inserted, timer, module top level, top-level await,
  > dependency, module syntax error and bare specifier — one `ErrorEvent` at
  > the window whose `message` is `String(error)`, then `onerror` with that
  > message and the error; a missing import, inline or from an external
  > module — `error` (a plain `Event`) at the script element only.
  > Declared residuals: the `ErrorEvent`'s `filename`/`lineno`/`colno` stay
  > `''`/0 (quickjs's errors carry no location properties); engine wording
  > differs (`cannot read property 'x' of null` against Firefox's `can't
  > access property "x" of null`). **Not built:** `unhandledrejection` and
  > `rejectionhandled` (Firefox fires both at the window; frot fires neither,
  > and rejections stay count-only), and a module evaluated by `import()`
  > that throws is over-counted — 2 when unhandled (Firefox: one
  > `unhandledrejection`), 1 when the page catches it (Firefox: nothing) —
  > a quickjs rejection-tracker quirk outside this path.

  > *Superseded in part 2026-12-24 (`bl-293b`):* **unhandled promise
  > rejections are HTML's**, not a count. Before, quickjs's tracker kept a
  > running net (a late `.catch` un-counted) read once after the run; no
  > event reached the page, no message was captured, and `import()` of a
  > module that throws counted 2 (1 when caught). In the order it happens
  > now: quickjs reports a promise rejected with no handler, or a handler
  > attached to such a promise; the engine's tracker (`engine.rs`) hands
  > both to the prelude of the realm it happened in
  > (`__frot_track_rejection`, `src/js/prelude/rejection.js`), and holds
  > nothing itself. A rejection joins that realm's *about-to-be-notified*
  > list and, the first since the last notification, queues a microtask
  > that queues the notification task on the loop (`__frot_task`) — so it
  > runs after every task the current one queued, as Firefox's does. A
  > handler attached before that task runs marks the entry handled. The
  > task fires a trusted, cancelable `PromiseRejectionEvent`
  > `unhandledrejection` at the window for each entry still unhandled; one
  > nothing canceled (`preventDefault`, an event handler returning `false`)
  > is counted through the report syscall as a `report` reading `Uncaught
  > (in promise) <String(reason)>`; one still unhandled after the event
  > joins the *outstanding* WeakSet. A handler attached later to an
  > outstanding promise queues a task firing `rejectionhandled` (not
  > cancelable) and un-counts nothing — the report stands, so a late
  > `.catch` is now counted once. **State and bounds:** both lists live in
  > the realm's own heap, created with its prelude and freed with it; the
  > list is emptied by every notification task (let go even when the heap
  > cap throws out of it), the outstanding set holds nothing alive, and
  > Rust holds no promise. A budget stop before the task runs drops what
  > was pending, uncounted: the stop is the run's record. **The module
  > artifact:** quickjs-ng runs a module body as an async function; when
  > the body throws, that function's own promise — never visible to a
  > script — is reported rejected and dropped, immediately followed by the
  > module's evaluation promise with the same reason, which the engine
  > handles at once (frot's watcher for a static module, quickjs's own
  > `then` for `import()`). A handle of the newest entry also marks the one
  > before it handled when it carries the identical reason, so the pair is
  > one error: the module's exception (a static module, reported as
  > before) or the `import()` promise's rejection (one
  > `unhandledrejection`, none when caught). This replaces `eval_module`'s
  > reset of the old net. Measured on Firefox 153.0esr over a loopback
  > site (`src/js/loader/tests/rejection.rs` pins the log each page kept):
  > no handler; handler in the same task or a microtask later (no event);
  > handler 50 ms later (`unhandledrejection`, the handler, then
  > `rejectionhandled`); `preventDefault`, also later handled
  > (`rejectionhandled` still fires); handler attached inside the
  > listener; rejection in a timer, a `then` callback, an async function, a
  > module; two rejections in order; `import()` of a throwing module,
  > uncaught and caught; `onunhandledrejection` set by script and
  > returning `false`; `null` and string reasons; a frame's promise,
  > whoever rejects it, at the frame's window; ordering — after a 0 ms
  > timer set in the same task (even after the rejection), after the next
  > parser-inserted script, before `DOMContentLoaded`. The event's
  > interface is pinned too (`rejection/shape.rs`). **Remaining
  > differences:** a `<body onunhandledrejection>` attribute handler runs
  > before listeners a `<head>` script added (frot places a parsed
  > attribute's handler first — a handlers.js ordering, every event,
  > `bl-fee0`);
  > a page rejecting one reason twice in a row with the second handled at
  > once looks like the module artifact, so the first goes unnotified;
  > `import()` of a module that failed to fetch rejects with rquickjs's
  > `ReferenceError: Error loading module …`, not Firefox's `TypeError:
  > error loading dynamically imported module: <URL>`; the console's own
  > words for a rejection were not read (the message text is frot's).

  One channel is invisible by the framework's own choice, not frot's (bl-79db,
  measured live): **Vue 3 production builds route caught render/scheduler
  errors to `console.error`** — where React ≥16 uses the counted
  `reportError`/window channel above — so a dead Vue app reads `errors: 0`,
  `messages: []` even under `--js-errors`. frot's console capture records the
  line; it is not counted, because promoting console text to an app failure
  would be a string heuristic over log noise. The honest signal for such a
  page stays the outcome detector: the impression is still a shell, so
  `needs: ["js"]` survives (first bullet).
- Envelope `status` is unaffected by script errors; only the needs detector
  and the existing error taxonomy set non-`ok` status.
- **A host-side coercion failure is not a script error (as built, 4.9).** The
  run driver reads each task's completion value as a string for its protocol,
  but a page script's completion is not its output, and some values won't
  `ToString` (a bare `Object.create(null)`; a framework's public proxy — Vue 3's
  `mount()` returns one). Such a coercion throw is the host's, not the page's, so
  the engine seam degrades it to the empty string rather than counting it — the
  script ran clean. (Only the page's own throws and unhandled rejections count.)

## 11. Non-goals

- **No interaction.** No synthetic clicks, no form submission, no input
  events, no scrolling. The lifecycle events (`DOMContentLoaded`, `load`) are
  the only events the host ever dispatches. *(2026-11-22, `bl-91a4`: and an
  `<img>`'s `load`/`error` (§7 "Images") — the end of a request the page
  made, not an interaction.)* "Click X if Y" is a different
  tool (VISION non-goals).
  > **Load-bearing as of 2026-07-22 (`bl-017a`).** This bullet is **unchanged**
  > by the challenge design: `form.submit()`/`requestSubmit()` remain no-ops
  > even once the transport can carry a verb (`challenge.md` §2, §6).
  > *(Landed 2026-11-17, `bl-15ff`: the transport now carries a script's POST,
  > and a form is still never submitted — pinned in
  > `run/roundtrip_guard_tests.rs`. Precisely: `<form>` has no `submit`/
  > `requestSubmit` method in frot, so a call throws rather than no-ops.)*
- **No navigation.** `location` writes, `history` pushes, meta-refresh:
  no-ops (counted where a page could observe the lie). One URL, one document,
  one impression.
  > **Clarified 2026-07-22 (`bl-017a`).** Still true as written: frot never
  > follows a page to a *different* URL. The proposed challenge round trip
  > re-issues **the caller's own URL** after a server-posed challenge minted new
  > state — not a script-chosen navigation. "One URL, one impression" holds; "one
  > request" does not, and never governed redirects either (`challenge.md` §4).
  > *(Landed 2026-11-17, `bl-15ff`: built as described — `Navigation::load()`
  > a second time, at most once, only when the challenge script changed the
  > request.)*

  > **Superseded in part 2026-11-17 (`bl-c262`, decided by Mark: "follow the
  > refreshes like a redirect"; built in `bl-08d8`).** "meta-refresh: no-op" and
  > "frot never follows a page to a *different* URL" are no longer true of one
  > case: a **zero-delay `<meta http-equiv=refresh>` in the document as
  > fetched** is the markup spelling of a 3xx, and frot follows it as part of
  > the initial navigation — same `FetchSession`, same cookie jar, the document
  > as referrer, and the one hop budget HTTP redirects spend (`MAX_REDIRECTS`;
  > exhausting it is the existing `fetch.redirect`). `url.final` is the landed
  > URL, exactly as after a redirect; the envelope gains nothing. The rule and
  > its edge cases live in `src/refresh.rs` (HTML's "shared declarative refresh
  > steps": first valid pragma wins, `<body>` counts, `<noscript>` content is
  > not an element, no URL means reload, a fragment-only target is a scroll).
  > Refusing it returned an empty `ok` for a page a browser reaches unattended —
  > the false-`ok` VISION principle 5 forbids.
  >
  > **What still stands, verbatim:** `location` writes and `history` pushes are
  > counted no-ops *(2026-11-22: a script's reload of its own document can earn
  > a re-issue of the caller's URL — `challenge.md` §12)*, a delay above zero is not followed (the browser shows this
  > page first, so this page is the impression), and a refresh a *script*
  > inserts is script-chosen navigation — a no-op. **The `--js` ordering rule:**
  > the refresh is read from the parsed document *before* any script runs, and
  > the refreshing document's scripts are never executed — it is an interim
  > response like a 3xx body, never the impression. (A browser lets that
  > document reach `load` before it navigates, so a script there could write a
  > cookie first; frot does not model that, and says so here.) "One URL, one
  > document, one impression" holds: one impression, of the resource the caller
  > asked for.
  >
  > **Extended 2026-11-17 (`bl-e52a`).** The HTTP **`Refresh:` response header**
  > is the same rule in a second spelling and is followed the same way, through
  > the same parser and the same `Navigation::follow` hop. Precedence is the
  > HTML spec's: the header is processed when the document is created, before
  > any markup, so it is the first candidate — an immediate header wins over
  > any `<meta>`, a delayed header claims the document and nothing is followed,
  > and a header that does not parse or resolve claims nothing (a `<meta>` then
  > may). The header's relative target resolves against the document URL, not a
  > `<base>`; repeated header lines are one value joined with `, `.
- **No persistence** across calls, of any kind (§7).
- **No shadow DOM, no custom elements** — the unstated non-goal §3 pointed
  at. *Superseded 2026-11-24 (`bl-aff4`, §15; Mark: "Do it."): both are
  built, and the views read the flat tree.*
- **No iframes.** Frame documents are not fetched or executed;
  `contentWindow`/`contentDocument` are `null`.
  > **Superseded in part 2026-11-22 (`bl-54ac`, §14).** A connected iframe now
  > has a window: a second realm on the one runtime with its own `about:blank`
  > document, the full prelude, and the top window's event loop. What stands:
  > no framed document is ever fetched (a `src` frame stays on its initial
  > `about:blank`), `srcdoc` is not run, and the views show no frame content.
- **No canvas *rasterisation*** (`bl-05e6`, §7). `getContext('2d')` is a coherent
  masquerade: a branded `CanvasRenderingContext2D` accepts the drawing API and
  folds each call into a fixed-`canvas_seed`-seeded digest, so `toDataURL()`
  (a well-formed `image/png`) and `getImageData()` are DETERMINISTIC across
  invocations and vary with content — never random per call (the privacy-tool
  tell). **The residual is pixel realism:** the bitmap is a digest expansion, not
  a glyph raster (identity.md §11). No syscall.
- **No WebGL *rendering*** (`bl-f624`, §7). `getContext('webgl')`/`'webgl2')` (and
  `'experimental-webgl'`) return branded `WebGL`/`WebGL2RenderingContext` contexts:
  `getParameter(VENDOR)` is Firefox's masked `"Mozilla"`; the renderer is generalized
  by Gecko to **"llvmpipe, or similar"**, identical in the `RENDERER` and
  `WEBGL_debug_renderer_info` slots and carrying no driver version (measured on both
  ESR lines, `bl-b128`) — software, coherent for Linux Firefox, never over-claiming
  hardware. The limit/extension/precision set is one real llvmpipe build's (the `webgl`
  SSOT, `src/fetch/webgl.rs`, via `__frot_env_profile`). `readPixels`/`toDataURL`
  are the same deterministic digest expansion as 2D (`webglpix.js`), stable across
  invocations and content-varying. **The residual is pixel realism** (no GL runs);
  a canvas binds one context type for life, so a cross-type `getContext` is null. No
  syscall.
- **No worker *execution*, no media** (§7). *("No WASM" stood here until
  2026-12-21, when Mark ruled it built — `bl-2b33`: "It's a requirement, and
  the goal of frot is to fully emulate a web-browser." §24 is the measurement,
  §26 the design.)* The
  `Worker`/`SharedWorker` *constructors* are present as a coherent masquerade
  (`bl-342a`, §7): `typeof Worker === 'function'`, `new Worker(url)` returns a
  Firefox-shaped instance with native `postMessage`/`terminate`/`onmessage`, but
  no thread runs — a page that constructs a worker and awaits a reply **gets
  none**. That non-delivery is the one declared residual (identity.md §11), not a
  bug: presence is the coherence requirement (§10), execution stays out of scope
  (GET-only, bounded, stateless all hold — the shim spawns nothing).
- **No permission grant, no notification prompt** (`bl-1548`, §7). The
  `navigator.permissions` / `Notification` *surfaces* are present as a coherent
  masquerade: `navigator.permissions.query({name})` resolves a Firefox-shaped
  `PermissionStatus`, `typeof Notification === 'function'`. But frot raises no
  prompt and shows no notification, so every `query()` resolves `'prompt'`,
  `Notification.permission` is `'default'`, `requestPermission()` resolves
  `'default'`, and a constructed notification fires no event. That no-grant /
  no-fire is a declared residual (identity.md §11), not a bug: a real un-prompted
  page sees exactly this, so it is coherent — inventing a `'granted'` frot cannot
  back would be the louder tell (§10).
- **Coherent identity** (`docs/design/identity.md` §10): matching what the
  server requires is in scope, including by masquerading a capability frot does
  not physically have. A signal frot cannot yet produce is a filed gap, not a
  permanent non-goal.
  - **In:** the JS-visible facts — `navigator` branding, `language`/`languages`,
    `platform`/`oscpu`, `buildID`, the plugin/mimeType shims — derived from the
    one `BrowserProfile` (identity.md §4, §8), consistent with the UA and TLS
    the transport actually sent. `webdriver: false` stays: it is *truthful*, not
    a costume.
  - **In scope, unbuilt — a filed gap:** masquerading high-entropy rendering
    signals — canvas, WebGL, audio, font metrics, media-device enumeration — to
    match what a fingerprinter requires. `getContext()` keeps returning `null`
    **today** because the simulation is unbuilt (§7); the gap is owned by
    `bl-bd4e` and follow-ups (identity.md §10).
    The bar is **coherence**: a masqueraded value must be a deterministic,
    profile-derived simulation, because an incoherent one is a louder tell than
    absence — an engineering requirement, not an honesty one. The **VISION
    principle-5 question is resolved** (Mark, 2026-07-20 — no conflict: principle
    5 governs honesty of the delivered impression, not the wire persona; see
    identity.md §10 and VISION.md principle 5).
  - **Unchanged — the honest outcome.** If a challenge script defeats the shim,
    the outcome is an honest `needs-js` or `error.kind: http.403`.
    > **Amended 2026-07-22 (`bl-017a`).** Today a *declared* challenge
    > (`needs.md` §3, e.g. `Retry-After` on a 200) is reported as
    > `needs:["human"]` before its scripts run. Under `challenge.md` (proposal
    > awaiting sign-off) a declared challenge with `--js` **off** is
    > `needs:["js"]`; with `--js` on its script runs, and `needs:["human"]` is
    > reported only **after** that route was tried (`needs.md` §1/§3,
    > `challenge.md` §5.2).
    > *(Landed 2026-11-17, `bl-15ff`.)*

## 12. Decomposition (proposed subtasks for bl-b3c5)

Proposals only — the dispatcher files these; this doc does not run `bl
create`. Each inherits bl-b3c5's ordering. The spike is first because it is
the falsifiable check on §1.

1. **Engine spike** — embed rquickjs behind `src/js/engine.rs` (eval,
   interrupt hook, memory cap, host-driven job queue); prove the static/musl
   build; measure the binary delta; smoke-run a minified React bundle. A
   falsifying result reopens §1 toward Boa. *Dep: none.*
2. **DOM mutability** — §2 arena mutation ops + generation counter + fragment
   absorb path. Pure `dom.rs` work, no JS. *Dep: none.*
3. **Syscall layer + prelude core** — handle-based Node/Element/Document,
   `innerHTML`, `querySelector` via `css::selector`, console. *Dep: 1, 2.*
4. **Script execution + wiring** — script discovery/order (§4), `--js` flag
   accepted (drop the Phase-2.5 usage error), pipeline reorder (§9), envelope
   `js` block + post-JS needs detection (§10), `noscript` flip. *Dep: 3.*
5. **Event loop** — virtual clock, horizon, timers/rAF, microtask drain,
   lifecycle events, wall-clock interrupt + settled flag (§5). *Dep: 4.*
6. **Subfetch: fetch/XHR + modules** — once-then-frozen cache, GET-only,
   same-origin header rules, the count cap as first shipped (`SUBFETCH_MAX`,
   later deleted for the §6 deadline/byte bounds — bl-c7e9); external
   `<script src>` execution.
   *As built (bl-00ba):* classic-script pages landed; unhandled-rejection
   counting wired (§10). **ES module `import` resolution landed as its follow-up
   (bl-1b98)** — rquickjs's `loader` feature (the approved `relative-path` dep)
   drives a `Resolver`/`Loader` over the same §6 cache; `type="module"` scripts
   evaluate as real modules (§4.1). *Dep: 5.*
7. **Geometry syscalls** — per-generation Styles/Layout cache,
   `getBoundingClientRect`/`offset*`/`getComputedStyle` subset (§8). *Dep: 3;
   layout exists since Phase 3.*
8. **Environment breadth** — storage, cookie string, `navigator`/`location`,
   `matchMedia`, spec-legal denials (§7). *Dep: 3.*
9. **Golden fixture suite** — pinned real-world pages (a React SPA shell, a
   Vue app, a jQuery page, a beyond-the-shim page that must yield `needs-js`)
   driven end-to-end; this is where prelude coverage lives (§3). *Dep: 4–8.*
10. **Docs fidelity pass** — README "Where it stands", ARCHITECTURE pipeline/
    module map/decision log, VISION Phase-4 reconciliation. *Dep: 9.*

## 13. Open questions (with recommended defaults)

- **OQ-1 — budget constants** (`EXEC_BUDGET_MS = 1000`, `VIRTUAL_HORIZON_MS =
  10_000`, `JS_MEM_LIMIT = 64 MiB`, `SUBFETCH_MAX = 16`): recommended as
  written; the spike and fixture suite tune them. Constants stay constants —
  no flags without a filed need. **Resolved (4.9, bl-6358): unchanged, measured
  with wide margin.** The golden fixtures settle end-to-end (React 17 UMD +
  ReactDOM.render, Vue 3 global build, jQuery 3.7.1) with `errors: 0,
  settled: true`; measured whole-run wall time is **~9–16 ms release / ~26–31 ms
  debug** — a >30× margin under `EXEC_BUDGET_MS`. None trips `VIRTUAL_HORIZON_MS`,
  `JS_MEM_LIMIT`, or `SUBFETCH_MAX` (the shells load 2–3 classic bundles, well
  under 16). No constant needed changing.
  **Amended (bl-c7e9, field trial 2026-07-19): the fixture margin didn't
  survive contact with the field.** Live code-split apps (30–100 chunks)
  tripped `SUBFETCH_MAX` on essentially every run while the other budgets
  stood idle. The resolution is not a bigger number — no count is principled,
  because a request count measures no resource — but deleting the count cap
  and bounding each real resource once — see the further amendment below.
  **Amended again (bl-8dc0, 2026-07-22): the margin was measured in the wrong
  unit.** The ">30× margin" above is *wall* time, which contention inflates
  4–11×, so it was never a 30× margin on a busy host — Adduce watched three
  golden tests flip their envelope with zero errors. `EXEC_BUDGET_MS` is
  therefore split by unit, not resized: `EXEC_CPU_MS = 1_000` (CPU) for compute
  and `NET_BUDGET_MS = 1_000` (wall) for network, keeping both numbers. Re-measured
  in CPU time the fixtures cost **18–23 ms release / 48–78 ms under `llvm-cov`**,
  inflating only 1.0–2.7× under 4× CPU oversubscription — a 12× worst-case margin
  under the gate. §5 carries the full measurement and the rejected alternative
  (interpreter-step counting). The original resolution — no constant grew — still
  holds; the constants are the same numbers in honest units.
  **Amended once more (bl-18df, 2026-07-24): the margin is now an enforced
  invariant, not a remembered measurement.** The failure mode of this entry was
  never a wrong number — it was that a *recorded* margin stops being true and
  nothing notices. Each golden bundle is therefore driven through
  `run_guarded` (`src/run/golden_tests.rs`), which measures the run on a
  `Clock::cpu` and fails, naming the fixture, if it costs **half of
  `EXEC_CPU_MS` or more**. The fraction is computed from the constant, so the
  guard tracks any resize of the budget and no second number exists to drift.
  Half is deliberately loose: re-measured 2026-07-24 on 16 cores the whole-run
  cost is 32–59 ms CPU release and 41–61 ms under `llvm-cov`, rising only to
  74–130 ms under `llvm-cov` at 4× CPU oversubscription — so the gate keeps a
  ≥3.8× worst-case margin while still catching prelude bloat or an accidental
  O(n²) syscall. A wall-clock reading here would reintroduce exactly the
  host-load dependence bl-8dc0 removed.
  **Retracted (bl-e684, 2026-12-18): the guard is gone.** A CPU-time threshold
  on a shared builder is load-sensitive at any margin — react19 burned 541 ms
  under `llvm-cov` in a busy close gate. Every golden now runs under one
  generous bound (`GOLDEN_CPU_MS = 10 × EXEC_CPU_MS`) that only ends spins, and
  the margin is a recorded measurement again (§5).
  The bl-c7e9 mechanics: the §5 deadline is enforced at the
  subfetch seam (work), and a pooled `SUBFETCH_BYTES = 64 MiB` (memory,
  sized to `JS_MEM_LIMIT` — the cache is the network-side heap). See §6.
- **OQ-2 — deterministic `Math.random` / frozen clock for reproducibility?**
  Recommended: **no.** Network content already varies across calls;
  reproducibility-within-a-call is what the virtual clock and frozen fetches
  give. Seeding `Math.random` is speculative hardening.
- **OQ-3 — seed `document.cookie` from the response's `Set-Cookie`?**
  **Resolved: yes, and superseded by `identity.md` §9 (`bl-6dad`, landed).** The
  "born-empty, frot is not a cookie jar" recommendation was reversed once the
  transport gained one per-invocation jar: an *isolated* `document.cookie` string
  is a browser contradiction (a server that `Set-Cookie`s on the document GET
  never sees it back on subresources). `document.cookie` now reads/writes the same
  jar the transport owns (`src/js/syscall/cookie.rs` → `src/fetch/cookie.rs`) at
  the final document URL — reads omit HttpOnly/non-applicable cookies, writes can
  never mint HttpOnly, and the jar is still born-empty and dies with the process
  (state within a call, not a session model).
- **OQ-4 — ES modules in the first cut?** Recommended: **yes** (subtask 6) —
  the 2026 web is module-first; skipping them guts coverage. If the spike
  shows module loading is disproportionately heavy, demote to a follow-up and
  let classic-script pages land first. **Resolved: demoted in 4.6 (bl-00ba),
  then landed in bl-1b98.** The implementation surfaced the cost: rquickjs's
  `Runtime::set_loader`/`Resolver`/`Loader` (the only way `import` resolution
  rides the subfetch path) live behind the crate's `loader` feature, which adds
  the `relative-path` dependency — tripping the escape hatch's "new deps" clause
  and `~/AGENTS.md`'s no-new-deps rule. So classic-script pages (inline +
  external `<script src>` + `fetch`/XHR) landed first (bl-00ba), and module
  `import` resolution was filed as bl-1b98. **The `relative-path` dep was
  approved (Mark, 2026-07-10) and bl-1b98 landed it:** the `loader` feature adds
  exactly `relative-path` and nothing else; a `Resolver`/`Loader` pair over the
  §6 subfetch cache now resolves and links module graphs, so `type="module"`
  scripts evaluate as real modules (§4.1) with bare specifiers spec-legally
  unresolvable (no import map) and failed fetches counted (§10).
- **OQ-5 — raise `EXEC_BUDGET_MS` for the heaviest apps?** (bl-f859, field
  trial 2026-07-19: excalidraw.com, open.spotify.com, discord.com hit the 1 s
  deadline before quiescence; post-bl-c7e9, chunk-heavy sites like linear.app
  additionally convert their refused-chunk errors into `settled: false`, as
  that ball predicted.) **Resolved: no — the ceiling is accepted; the budget
  stands at 1 s.** *Amended 2026-12-21 (`bl-cd37`, §26.7): this answer still
  stands for every ordinary page — option b2, raising it, was not taken. One
  thing changed: a document a header or a redirect **declared a challenge**
  no longer runs on this budget but on its own (5 s CPU, 3 s network),
  because the measured proof of work costs about 2.6 s of CPU and so could
  never be answered inside 1 s. That is an assumption drawn from the
  WebAssembly ruling, not a ruling of its own; reverting `bl-cd37` undoes
  it.* Four reasons, in force order:
  1. With the count cap gone (bl-c7e9), the deadline is the *single* work
     limiter by design. Its value is the product promise — VISION's success
     criterion is "sub-second once JS is in play" — so it is a contract, not a
     fidelity tunable; raising it trades the promise away for the long tail
     VISION explicitly refuses to optimize for.
  2. The virtual clock (§5) never waits on timers, so 1 s of budget is 1 s of
     *genuine* compute and network. A page that cannot settle in that is doing
     more real work than a fast structural-impression tool should underwrite —
     exactly Phase 5+'s "accept the ceiling and defer to a real browser."
     **(`bl-8dc0` made this reason literally true rather than aspirational: the
     compute second is now a CPU second, so "1 s of genuine work" no longer
     silently means "1 s of a host that may have been giving frot a tenth of a
     core." The resolution is unchanged and strengthened — the reason OQ-5 gives
     for refusing a bigger number is exactly the reason the unit had to change.)**
  3. The trial's unsettled sites are canvas/WebGL/audio apps that exceed the
     *shim*, not the clock — no budget renders them, and two of three already
     emit `needs-js` correctly. `settled: false` is the honesty contract
     working, not a defect.
  4. The chunk-heavy conversion (refused-chunks → `settled: false`) is a
     *latency* shape, not a budget-size shape. **Update (`bl-08f6`, landed):**
     the principled lever this reason named — subfetch concurrency (parallel
     dispatch under the same deadline and byte pool) — is now built: the
     initial external scripts are warmed concurrently through `fetch_many`
     (§6), so a wave of chunks costs roughly one h2-multiplexed round trip
     instead of N serial ones. The budget still stands at 1 s; concurrency,
     not more time, is what buys the chunk-heavy case its latency back. (A
     transitive module-import *chain* remains serial — unknown until parsed —
     so a deep import graph can still exhaust the budget honestly.)

## 14. Iframe windows (`bl-54ac`, 2026-11-22)

*Supersedes, in part, the §11 bullet "No iframes" (Mark approved the design
pass, 2026-11-22: "yes, definitely").* Cloudflare's managed challenge creates an
`<iframe>`, takes its `contentWindow`, and calls that window's `eval`: it wants
a second, pristine global. frot had none, so the challenge stopped there
(`challenge.md` §11.5 step 4).

### 14.1 What Firefox does (measured)

Firefox 153.0esr, the identity.md §3.19 rig (tarball, headless, fresh profile,
Marionette), the probe running as a page script in the page's own realm — not
in Marionette's sandbox, whose X-ray wrappers would distort every cross-realm
comparison. Page served over `http:` from a local server.

| fact | value |
|---|---|
| `createElement('iframe')`, not inserted: `contentWindow`, `contentDocument` | `null`, `null` |
| after `appendChild`, no `src` | a `[object Window]`; `f.contentWindow === f.contentWindow`; `f.contentDocument === w.document`; `w.document.defaultView === w` |
| its realm | `w.Array !== Array`, `w.Object.prototype !== Object.prototype`, `[] instanceof w.Array` false, `w instanceof Window` false, `w instanceof w.Window` true, `new w.Function('return Array')() === w.Array` |
| `w.eval` | runs in the frame: `w.eval('this') === w`; `w.eval('var zz=7')` sets `w.zz`, not the parent's |
| links | `w.parent === window`, `w.top === window`, `w.frameElement === f`; the top's `parent === window`, `frameElement === null`, `frames === window`, `length` = its iframes, `window[i]` = the i-th one's window |
| the initial document | `location.href` and `document.URL` `about:blank`, `readyState` `complete`, `<html><head></head><body></body></html>`, `compatMode` `BackCompat`, `characterSet` `UTF-8` |
| shared with the parent | `navigator.userAgent`, `Date.now()` (equal), `document.cookie` (equal); `performance.timeOrigin` differs (the frame's is its creation, +24 ms here) |
| `load` | an iframe with no `src` fires `load` **synchronously inside `appendChild`** |
| an iframe with `src` (same-origin or cross-origin), read right after `appendChild` | **the initial `about:blank`**, accessible — the navigation is asynchronous; `load` fires later |
| `srcdoc`, read right after `appendChild` | also the initial `about:blank`; later `about:srcdoc` with the srcdoc document, its scripts run, `load` fires, and `contentWindow` is still the same object (a WindowProxy) |
| removed | `contentWindow` `null`; the old window's `parent` `null`, `closed` true, its `eval` still works; re-inserted, a **new** window |
| a node created in the frame, appended to the parent | adopted (`ownerDocument` becomes the parent's document) |
| a frame's `setTimeout` | its own function (`!== setTimeout`); the callback runs with `this === w` |
| frame document under `innerHTML`, `open`/`write`/`close` | both work |

### 14.2 The design, in the order it happens

1. A script reads `contentWindow` (or `contentDocument`) of an `<iframe>`.
   Disconnected: `null`. Connected and already opened: the same window.
2. Otherwise the prelude (`frame.js`) asks the host to open one
   (`__frot_open_frame`, `src/js/syscall/frame.rs`). The host opens a **second
   context on the engine's one runtime** (`src/js/engine/realm.rs`). quickjs-ng
   has exactly a browser agent's shape: many realms (`JSContext`) on one heap
   and one job queue (`JSRuntime`). rquickjs's safe constructor locks the
   runtime, which a syscall already holds, so this is the one place frot calls
   `JS_NewContext` directly; the engine owns every context it opens and closes
   them before the runtime is freed — a context reachable only from a closure
   inside the runtime would be a cycle quickjs aborts on at teardown.
3. The new realm gets **the same syscall table and the same prelude** as the
   top window, bound to a document of its own: html5ever's empty-input
   skeleton, which is byte-for-byte Firefox's initial frame document. A
   pristine-but-bare global would fail exactly the scripts that want a frame:
   fingerprinters take `navigator`, `Function.prototype.toString` and friends
   from a fresh window to compare against the page's.
4. What the frame inherits, it inherits by sharing, not copying — what a
   same-origin `about:blank` shares in a browser: the origin and cookie jar
   (`env`), the §6 network and its byte pool, the console and §10 error sinks,
   the observable clock. Its own: document, geometry cache, current-script
   cell, and `location` (`about:blank`).
5. **One agent, one event loop.** The parent hands the new window its loop
   state (`loop.js`'s `__frot_loop`). A frame's timers go into the one queue,
   due on the one clock, and run with their own window as `this`; `Date.now`
   is the agent's, `performance.now` counts from the window's own origin. So
   the host still drives exactly one loop (§5) and nothing new needs driving.
6. The parent sets the window's `parent`, `top` and `frameElement`, and caches
   it on the element. `frames` is the window; `length` counts the document's
   iframes — a query, never a tally.

**Opened on first read, not at insertion.** A browser builds the window when
the iframe is inserted; frot builds it when a script first asks. The two differ
only in cost — a page with forty ad iframes nobody scripts pays for none of
them — and in the synchronous `load` event, which frot does not fire (14.4).

**A frame never navigates.** frot fetches no framed document (§6 and the
escalation rule in `AGENTS.md`: it would widen what frot requests). An iframe
with a `src` therefore stays on its initial `about:blank` forever — which is
precisely what Firefox shows a script that reads it before the navigation
completes (14.1). That is the smallest true thing; it is a browser state, not
an invention.

### 14.3 Bounds, statelessness, views

- **Budgets.** Heap cap, compute interrupt and microtask queue are per
  runtime, so a frame spends the run's one budget by construction. Opening a
  frame is page work and is **charged**: its prelude evaluates inside the
  armed compute window (~20 ms of CPU, release, measured 2026-11-22 — the
  whole session's setup cost; the top window's install stays exempt, §5). A
  budget trip mid-open stops the run like any other. The heap cap is lifted
  only around the two pieces of quickjs that are not allocation-failure-safe
  and are frot's fixed program, never page input: running the prelude
  (bl-c385; parsing it, before §27 made it bytecode) and building the realm's intrinsics (`JS_NewContext` frees a
  half-built context with a garbage GC header and the next collection aborts
  the process — found by this ball's starvation sweep). Binding the table
  stays capped and fails cleanly.
- **Statelessness.** Every frame dies with the engine; nothing is global.
- **Views.** Frame documents live in their own arenas and never enter the page
  document, so `dom`/`text`/`ax`/`links`/`forms`/`bboxes` show nothing of
  them — unchanged from before. A browser's AX tree does include same-origin
  frame content; frot has none to include, since no framed document is
  fetched, and a script-written frame body is a rendering of something the
  user would see only inside a 300×150 box. Kept out until a page needs it.

### 14.4 What this does not solve (declared residuals)

- **No `load` event** for a frame — Firefox fires it synchronously on
  insertion. A script that waits for an `about:blank` frame's `load` waits
  forever.
- **No navigation:** `src` is never fetched; `location` writes in a frame are
  the usual counted no-op. *(2026-11-29, `bl-3169`: whether to fetch a `src`
  was measured and argued in `frames.md` — a decision document, nothing
  built. Its recommendation: keep this residual; a frame is loaded, if ever,
  only behind a flag.)* *(2026-11-24, `bl-7b86`: `srcdoc` is parsed and
  run — `srcdoc.js`, measured in `src/js/tests/srcdoc/`. A task after
  insertion, behind the zero-delay timers queued with it, the frame navigates
  in place to `about:srcdoc`: its document's nodes are replaced by the parsed
  srcdoc (`__frot_parse_document`) — inserting them runs their scripts in
  order in the frame's global, through §4.7's one gate — DOMContentLoaded and load fire in the frame, then `load`
  at the iframe; setting `srcdoc` again navigates again, removing it from a
  frame with no `src` navigates back to `about:blank`. The window stays the
  same object — Firefox keeps it too, for a same-origin navigation away from
  the initial about:blank. **Declared:** the document object stays as well
  (Firefox's is new).)*
- ~~**Removal keeps the window.**~~ *Built 2026-11-24 (`bl-2aaa`, measured in
  `src/js/tests/framelife/`):* removing an iframe — or moving it, which is a
  removal and an insertion — closes its window (`closed` true; `parent`,
  `top`, `frameElement` null; `length` 0; its document and `eval` still
  usable) and the next read opens a new one. `parent`/`top`/`frameElement`/
  `closed` are accessors shaped as the binary's (`top` unforgeable).
- ~~**No adoption across documents.**~~ *Built 2026-11-24 (`bl-2aaa`):* a
  node of another window's document inserted here (or `adoptNode`d) is
  adopted — the same object, out of its old tree, `ownerDocument` this one,
  its subtree and listeners with it (`adopt.js`: the subtree is copied into
  this arena through the other window's syscalls and every wrapper rebound to
  its copy); `importNode` copies. **Declared:** the adopted wrapper takes the
  adopting window's prototype, where Firefox keeps the frame's — a frame's
  methods can only reach the frame's arena.
- ~~**`window[i]`** is not indexed.~~ *Built 2026-11-24 (`bl-2aaa`):* the
  indices are getters over the live iframe list (opening a window on read),
  re-laid whenever a mutation inserts or removes an iframe. **Declared:** a
  getter where the binary has a value, and `defineProperty` on one succeeds
  where the binary refuses.
- A frame's `location.ancestorOrigins` is empty (Firefox: the parent's
  origin), its `compatMode` reads `CSS1Compat` (Firefox: `BackCompat`), its
  geometry is laid out at the top viewport's width, and a `PerformanceObserver`
  inside a frame is never notified.
- The measure instrument (`bl-bd4e`) watches the top window only.

### 14.5 Measured on the target (2026-11-22)

`frot https://stackoverflow.com/questions/1732348 --js --js-errors`: the
Cloudflare script no longer throws (`js:{scripts:2, errors:0, settled:true}`).
It now creates its iframes, evaluates code in them, POSTs its first answer
(`/cdn-cgi/challenge-platform/…/fo/…`, 200, ~200 kB back), evaluates the reply,
and inserts `<script src=…/scripts/precursor/…/main.js>` — **from a timer
callback, after the script phase**, which §4.4 does not execute. Its UI then
polls every 550 ms until the horizon. `needs:["human"]`, `rounds:1`,
`passed:false`. In a throwaway build that runs scripts inserted during the
event loop, main.js runs, POSTs once more, and the re-issued navigation
returned the question page: `status:"ok"`, `http.status 200`,
`challenge:{rounds:1, passed:true}` — 2 runs of 3, the third answered 429
(rate-limited by the runs themselves). That wall is `bl-a86b`. The same trace
found `window.postMessage` absent in every window (`bl-0af7`). *(Built
2026-11-24, `bl-0af7`: postMessage, MessageChannel and BroadcastChannel, §3
"Messaging".)*

**Update 2026-11-24 (`bl-a86b`).** Built as §4.7: the inserted `main.js`
runs, and the challenge passed 6 runs of 6 (`challenge.md` §11.7).

## 15. Custom elements and shadow DOM (`bl-aff4`, 2026-11-24)

*Supersedes the §3 note "no shadow DOM, §11" and adds the §11 bullet it
pointed at. Mark, 2026-11-24, on `bl-aff4`: "I think this is actually going to
be necessary. Do it."* A page built from web components (Lit, Stencil,
Salesforce LWC, YouTube's Polymer) keeps its content in **shadow trees** that
its scripts build from **custom element** classes. frot had neither, so such a
page rendered its light DOM only — usually nothing — and its component bundle
threw once at load (Amazon's home page: `customElements is not defined`, its
`hp-*` strip missing).

### 15.1 What the browsers do (measured)

Firefox 153.0esr (identity.md §3.19 rig) and Chrome 158, the same probe on
both. Where they differ, frot follows Firefox (the persona) unless the row
says otherwise.

| fact | value |
|---|---|
| a parsed `<template>` | no children; `content` is a `DocumentFragment` holding what the markup put inside, the same object at every read, `parentNode` null; `textContent` `''`; `innerHTML`/`outerHTML` serialize the contents; its `ownerDocument` is **not** the page's (an inert document) |
| `createElement('template')` | has an empty `content`; `appendChild` adds a real child (not to `content`), which `innerHTML` does not show; `innerHTML = s` fills `content` |
| `cloneNode(true)` of a template | copies the contents into the clone's `content`; `cloneNode(false)` copies none. `importNode(node, deep)` is the clone, owned by the page; `importNode(document)` → `NotSupportedError` |
| `<template shadowrootmode=open\|closed>` (declarative shadow DOM) | not a child: its contents become the parent's shadow root. A second one on the same host, or `mode=bogus`, stays an ordinary `<template>`. `innerHTML` (fragment parsing) never makes one |
| shadow root | `ShadowRoot` (extends `DocumentFragment`; `new` → Illegal constructor), `host`, `mode`, `delegatesFocus`/`clonable`/`serializable` false and `slotAssignment` `named` unless asked; its children's `parentNode` is the root, the root's is `null`; `getRootNode()` is the root, `{composed:true}` the document; `isConnected` true under a connected host |
| `attachShadow` | hosts: `article aside blockquote body div footer h1–h6 header main nav p section span` and valid custom element names; else `NotSupportedError` "Unable to attach ShadowDOM"; twice → "Unable to re-attach to existing ShadowDOM", except onto a declarative root of the same mode, which is emptied and returned; `shadowRoot` is `null` for a closed root |
| the host from outside | `childNodes`, `innerHTML`, `textContent` read the light children only; `querySelectorAll` from the document does not enter a shadow root; a shadow root's `innerHTML` reads its own tree |
| slots | a light child goes to the first `<slot>` (tree order) whose `name` equals its `slot` attribute (text: `''`); a slot with nothing assigned renders its own children (fallback); an unassigned light child renders nowhere. `assignedNodes()`, `assignedElements()`, `assignedSlot` (on elements and text) |
| **`innerText`, and `getSelection().toString()`** | **do not include shadow content, in either browser** — `<div><template shadowrootmode=open><b>shadow</b><slot></slot></template>light</div>` reads `light`. The accessibility tree does include it |
| `customElements` | a `CustomElementRegistry`: `define`, `get`, `getName`, `whenDefined`, `upgrade`; error names and conditions as below |
| `define(name, C)` | reads `observedAttributes` once; then upgrades every **connected** element of that name in tree order: constructor, `attributeChangedCallback` per observed attribute present, `connectedCallback`. Template contents are not upgraded |
| `createElement(name)` of a defined name | runs the constructor synchronously, before the element has attributes or a parent |
| `innerHTML`, `cloneNode`, `importNode` | create elements of a defined name and upgrade them **after** the operation (so a cloned element's constructor sees its children and attributes); `innerHTML` into a connected element: first every removed element's `disconnectedCallback` (Firefox; Chrome orders it last), then per new element in tree order constructor, observed-attribute callbacks, `connectedCallback` |
| insertion / removal | `connectedCallback` / `disconnectedCallback` for each custom element in the moved subtree, shadow trees included; a move is a removal then an insertion |
| attribute writes | `attributeChangedCallback(name, old, new)` for observed names only, even when the value is unchanged |
| `new C()` | an element with C's name, `isConnected` false; `new HTMLElement()` or a class never defined throws (Firefox: an `NS_ERROR_UNEXPECTED` exception; Chrome `TypeError: Illegal constructor`) |
| a throwing constructor | `createElement` returns an `HTMLUnknownElement` that is not `:defined`; the error is reported |
| customized built-ins | `define('x-btn', class extends HTMLButtonElement {}, {extends:'button'})` upgrades `<button is=x-btn>`; `createElement('button', {is:'x-btn'})` and `new XBtn()` make a `<button>` that serializes `is="x-btn"` with no `is` attribute (`getAttribute('is')` null) |
| `:defined` | true for every element except an HTML one with a custom name or an `is` value that is not yet upgraded |
| `CSSStyleSheet` / `adoptedStyleSheets` | constructable; `replaceSync`, `replace`, `cssRules`; `document.adoptedStyleSheets` and a shadow root's are plain arrays a page assigns |

### 15.2 The design, in the order it happens

1. **One fragment an element owns outside its child list.** `NodeEntry`
   gains `content: Option<NodeId>`: a `<template>`'s contents (a `Fragment`)
   or a host's shadow root (a new kind, `NodeKind::Shadow` — host, mode, and
   the flags `attachShadow` takes, all fixed at attach). An element never has
   both: no template can host a shadow root. Neither is a child, so every
   reader of the node tree today — `walk`, `querySelector`, `textContent`,
   the serializers, the MutationObserver seam — is unchanged by construction
   and never enters one; a shadow root's own children have it as their
   parent, exactly as `parentNode` reports. Ids stay append-only (§2).
2. **The parser fills it.** `absorb` reads html5ever's template contents into
   the template's fragment, for the main document and for `innerHTML` alike.
   For the main document only, a `<template shadowrootmode=open|closed>`
   whose parent is a valid host without a shadow root becomes that host's
   shadow root instead of a child — the parser's own rule (html5ever leaves
   the attach to the tree sink, and rcdom declines it). This is parse, not
   script: it holds **without `--js`**, as it does in a browser with
   scripting off. `createElement('template')` gets an empty fragment, so
   "every template has contents" is an invariant, not a lazy case.
3. **The registry is prelude state, per realm.** `customElements` is one
   `CustomElementRegistry` per window (an iframe realm gets its own, §14),
   built in JS over the definitions map; nothing global in Rust. Its one
   arena write is the **custom** state of an upgraded element
   (`dom::live`, beside focus), because `:defined` is answered by the selector
   engine and must not be a second copy of a JS fact.
4. **HTML element interfaces construct.** `HTMLElement` and every
   `HTML…Element` become WebIDL `[HTMLConstructor]`s: `new.target` is looked
   up in the registry; during an upgrade the constructor returns the element
   being upgraded (its existing wrapper, re-prototyped, so `el === el`
   survives), otherwise it makes a new arena element of the definition's name.
5. **Reactions ride the mutation seam.** Element creation, insertion,
   removal and attribute writes all reach the arena through a handful of
   syscalls (§7, MutationObserver), so one wrapper set over them queues the
   custom element reactions — upgrade, connected, disconnected,
   attributeChanged — and runs them when the outermost DOM operation returns.
   Compound prelude operations (`cloneNode`, `importNode`, `innerHTML` and
   its siblings) are one scope each, which is what makes a clone's
   constructor see its children. A page that defines nothing pays one check
   per mutation.
6. **Shadow roots are arena nodes the prelude wraps.** `attachShadow` is one
   syscall that answers the new root or Firefox's refusal; `ShadowRoot`'s
   members are JS over the existing syscalls (its `innerHTML` is the one
   serializer and fragment parser, §3).
7. **Slot assignment is a query, never stored.** Named assignment is a pure
   function of the tree (the slottable's `slot` attribute, the first slot of
   that name in the host's shadow tree), so `assignedNodes`, `assignedSlot`
   and the views all ask `dom` the same question and nothing can go stale
   when a page renames a slot.
8. **The views read the flat tree through one seam.** `Document::flat_children`
   and `Document::flat_parent` answer the composed tree: a host's children
   are its shadow root's, a slot's are its assigned nodes (else its own),
   an unassigned light child has no flat parent. Every *rendering* reader —
   the cascade's walk and inheritance, layout, `text`, `ax`, `bboxes`,
   `links`, `forms`, the needs detector — descends through them (the
   `painted_children`/`ax_children` accessors are built on them); every
   *node-tree* reader — selectors, `querySelector`, `textContent`, JS — keeps
   `children`/`parent`. A page with no shadow root pays one `content` check
   per node and gets byte-identical output.
9. **Styles are scoped by tree.** Sheets are gathered per tree: the
   document's, and for each shadow root its own `<style>`s plus its adopted
   sheets. An element is matched against its own tree's rules; a host also
   against its shadow tree's `:host`/`:host()` rules, a slotted element
   against its slot's tree's `::slotted()` rules; for normal declarations the
   outer tree wins over the inner, as the cascade's context step says.
   Inheritance follows the flat tree. Constructed sheets are JS objects; the
   text a root adopts is written to the arena, where the cascade reads it.
10. **`--out dom` serializes a shadow root as Chrome's `getHTML` does**: the
    host's first child is `{"type":"element","name":"template","attrs":
    {"shadowrootmode":"open"…}, "children":[…]}`, so the output reparses into
    the same tree. A page with no shadow root serializes exactly as before;
    an ordinary `<template>`'s contents stay out of `--out dom` as they always
    were (`decide:` ball filed rather than changing it here).
    *(2026-11-24, bl-2a85, Mark's ruling: superseded. An ordinary
    `<template>`'s `children` in `--out dom` are its contents, as HTML
    serialization writes them, with and without `--js`; nested templates
    recurse the same way, and a child appended to the template itself (not
    its `content`) is not written, as `innerHTML` does not write it. A
    shadow root is still the host's `template` first child. Every other view
    stays out of a template's contents: they are inert.)*

### 15.3 What this does not solve (declared residuals)

Attacked before building, per the house rule. Each is filed, none is built:

- **Events do not cross shadow boundaries.** frot's dispatch has no
  propagation at all yet (`bl-810b`); `composed`, retargeting and
  `composedPath()` wait for it. *(2026-11-24: `bl-810b` has landed; an event
  in a shadow tree propagates to its shadow root and stops there, composed
  or not, and nothing is retargeted — filed as its own ball.)* *(2026-11-25:
  built, §15.7.)*
- **Focus delegation** (`delegatesFocus`; *built 2026-11-25, §15.11*), **form-associated custom
  elements** and **`ElementInternals`** (`attachInternals` stays absent —
  *built 2026-11-25, §15.6*), **scoped
  registries**, **manual slot assignment** (`slot.assign()`; *built 2026-11-25, §15.9*), the
  **`slotchange`** event (*built 2026-11-25, §15.8*), **`::part`/`exportparts`**, **`:host-context()`**,
  and `setHTMLUnsafe`/`parseHTMLUnsafe` (which admit declarative shadow roots
  from script; *`setHTMLUnsafe` built 2026-11-25, §15.10*).
- **Parse order.** frot parses the whole document before any script (§4), so
  a parsed custom element is upgraded when its definition runs, not when the
  parser reaches it after that definition: its `connectedCallback` runs at
  `define`, with its children already present.
- ~~**Template contents have the page as `ownerDocument`**~~ (a browser's are
  owned by an inert document), and are never upgraded — the second half is
  faithful, the first is not. *(2026-11-29, `bl-f7f0`: built, §17 — they are
  owned by the document's template contents owner document.)*
- **Firefox does not upgrade an element made by `innerHTML` before its
  definition existed**, even after `customElements.upgrade` (measured); Chrome
  and the specification do, and so does frot.
- ~~**No `adoptedCallback`**: frot has one document per realm, so nothing is
  ever adopted into another.~~ *(2026-11-29, `bl-f7f0`: second documents
  exist, §17, and `adoptedCallback` runs when a custom element's document
  changes.)*
- **An `is` value given to `createElement` is not seen by `:defined`** while
  the element is not upgraded: it lives in the realm (it is serialized, as
  Firefox does), not in the arena.
- **`Attr` is a partial node.** `attributes` is a live `NamedNodeMap` of
  `Attr` handles answering their own members and `nodeType`/`nodeName`/
  `nodeValue`/`textContent`; the tree members of `Node` do not apply to one,
  and `NamedNodeMap`'s write half (`setNamedItem`…) is not built.
- **The CSSOM is the constructable sheet and no more.** `cssRules` lists a
  constructed sheet's top-level rules as written, each a plain `CSSRule`
  with `cssText` (Firefox re-serializes them as `CSSStyleRule`s); there is
  no `document.styleSheets`, no sheet object for a `<style>` or `<link>`, and
  `adoptedStyleSheets` takes constructed sheets only (as Firefox does).
- **Chrome's `innerText` does not see shadow content** (15.1), so the
  fidelity recorder's text ruler is blind to it, as it was to generated
  content (fidelity.md §15.1): the ruler is repaired, not the view.

### 15.4 As built

- **Stage 1 (`bl-52bf`), template contents.** `NodeEntry::content` holds a
  template's contents; `absorb` fills it from html5ever's template contents
  for the document and for `innerHTML`, and `create_element("template")`
  gives an empty one. `__frot_content` (`syscall/tree.rs`) is the one new
  syscall; `prelude/template.js` builds `HTMLTemplateElement`'s six members,
  `doc.js` `importNode`/`adoptNode` (one document: importing is cloning,
  adopting is removing), `markup.js` serializes and parses a template's
  markup through its contents, and `cloneNode` copies them. Pinned by a
  34-answer Firefox 153.0esr capture (`js/tests/template/`); the one answer
  frot gives differently is the 15.3 `ownerDocument` residual, which the
  probe does not ask. The TreeWalker capture's `litlike` walk (lit-html's
  own) is no longer a declared difference.

- **Stage 2 (`bl-688d`), custom elements.** `prelude/cereact.js` holds the
  element queues, the upgrade algorithm and the mutation seam (the six
  creation, insertion, removal and attribute syscalls, wrapped once), and
  `prelude/ce.js` the registry, the `[HTMLConstructor]` every HTML element
  interface now is (`dom.js`; `brand.js`'s `iface` lets a constructor body
  answer the instance), and `createElement` of a defined name. Three
  syscalls join `syscall/tree.rs` — `__frot_connected`, `__frot_custom_nodes`
  (the subtree's elements that are or may become custom), `__frot_set_custom`
  (the arena's custom state, `dom::live`, read by `:defined`). lit-html needs
  the attribute list beyond get/set, so `prelude/attr.js` adds
  `getAttributeNames`, `hasAttributes`, `toggleAttribute`, `localName` and
  `attributes`. Pinned by two Firefox 153.0esr captures, `js/tests/customel/`
  (46 answers, the reaction log of every operation in 15.1; two declared, the
  15.3 `innerHTML` upgrade, held at Chrome 158's answers) and `js/tests/attr/`
  (17; `NamedNodeMap`'s write half declared).
- **Stage 3 (`bl-3787`), shadow roots.** `NodeKind::Shadow` (`dom/shadow.rs`)
  records a root's host and the options it was attached with; the host's
  `content` names it. `absorb_children` attaches a declarative root for the
  document's parse only (`innerHTML` never does), reading `shadowrootmode`
  ASCII case-insensitively as Firefox does (html5ever compares it exactly,
  and frot makes the decision itself). `attach_shadow` answers Firefox's
  refusals and re-uses an untouched declarative root; the hierarchy rule is
  host-including, so a host cannot go into its own shadow tree. Slot
  assignment is `assigned`/`assigned_slot`, a query over the tree; manual
  assignment assigns nothing (`slot.assign()` is not built). Six syscalls join
  `syscall/tree.rs`; `prelude/shadow.js` builds `ShadowRoot`, `attachShadow`,
  `shadowRoot`, `assignedSlot`, `slot`, `getHTML` and `HTMLSlotElement`'s
  members; `markup.js` serializes a chosen root as `<template
  shadowrootmode>`; `getRootNode({composed})`, `isConnected` and the custom
  element reactions are shadow-including. Pinned by a 49-answer Firefox
  153.0esr capture (`js/tests/shadow/`; the `ShadowRoot` and
  `HTMLSlotElement` member lists are declared subsets). The views still read
  the light tree: stage 4 flattens it. Measured after it, Amazon's home page:
  `js.errors` 0 on three runs (the Lit bundle defines, upgrades and renders
  into its shadow roots; its text is not yet in `--out text`).
- **Stage 4 (`bl-00f5`), the flat tree.** `dom/flat.rs` is the one seam:
  `flat_children` / `flat_parent` / `walk_flat`. The cascade's walk and
  inheritance, layout (block, inline, flex, the menu-list rule), the text
  and AX accessors (`painted_children` / `ax_children`, so `text`, `ax` and
  accessible names), `bboxes` (its source ordinals too), `links`, `forms`
  and the needs detector descend through it; selectors, `querySelector`,
  `textContent`, `meta`, the serializers and scripts keep the node tree, and
  a `<label>` is looked for in its control's own tree. Style scoping is
  `css/trees.rs` (an index per tree) and `css/shadow.rs` (`:host`,
  `::slotted()`, the featureless host, the context step) — css.md, "Shadow
  trees". `prelude/cssom.js` builds constructable `CSSStyleSheet` and
  `adoptedStyleSheets` on the document and every shadow root; a root's
  adopted text is arena state (`dom::live`, `__frot_adopt`) the cascade
  reads. `--out dom` writes a shadow root as its host's first child, a
  `<template shadowrootmode>` element (item 10); nothing else in its output
  changed. ParentNode's `firstElementChild` / `lastElementChild` /
  `childElementCount` were missing on every node and are built (a
  component's `importNode(template.content).firstElementChild` was
  `undefined`). *(2026-11-24, `bl-59f7`: the NonDocumentTypeChildNode pair,
  `previousElementSibling`/`nextElementSibling`, followed on Element and
  CharacterData — a doctype has neither — pinned against Firefox 153.0esr in
  `src/js/tests/traverse.rs`.)* Measured: the fidelity corpus gains `shadow` (declarative,
  no script) and `shadowjs` (custom elements, `attachShadow`,
  `importNode`, adopted sheets), both equal to Chrome 158 on all five
  channels with no ledger row, once the recorder's rulers were taught the
  flat tree (fidelity.md §15.4). A real Lit 3.3.1 component renders and is
  styled (`:host`, adopted sheets) under `--css --js`. lit.dev under `--css
  --js`: its components now upgrade and render, and three Material Web
  constructors throw at `attachInternals` (`bl-be13`), so the run reads 37
  `js.errors` where stage 3 read 8, and 4.9 kB of text against 4.8 kB.
  A script inserted into a connected shadow tree runs (§4.7's connected test
  is `Document::connected`, shadow-including since stage 3), and one in a
  detached host's tree does not, as in Firefox (`js/tests/shadow.rs`).

### 15.5 Measured on the targets (2026-11-24, `bl-aff4`)

Release builds of main before custom elements (`1c2698f`, "before") and with
all four stages ("after"), the same hour, one egress, one run per cell (these
pages vary run to run by more than some of the differences).

| page, recipe | `js.errors` before → after | `text` bytes | `ax` nodes |
|---|---|---|---|
| Amazon home, `--js` (3 runs) | 1 → 0 | ≈2.8–3.6 kB either way | — |
| lit.dev, `--js` | 8 → 37 | 5361 → 5604 | 149 → 195 |
| material-web.dev, `--js` | 3 → 32 | 428 → 603 | 32 → 45 |
| shoelace.style, `--js` | 3 → 5 | 5560 → 5560 | 325 → 332 |

- **Amazon.** The component bundle (`AmazonHomepageBuzzWebComponents`, Lit
  plus some fifty `hp-*` definitions) now loads, defines and upgrades with
  no error: the `customElements is not defined` throw is gone, `js.errors`
  is 0 on three runs of three. None of the seven responses examined that day
  carried an `hp-*` element (the bundle's `hp-stripe` strip included), so
  the strip's rendering could not be observed on the live page; the bundle's
  machinery is the fidelity corpus's (`shadowjs`) and a real Lit 3.3.1
  component's, both measured. Under `--css --js` the page stops on the compute
  budget with or without this work (`stopped:"budget"` before and after).
- **Pages built from components.** lit.dev and material-web.dev (Lit and
  Material Web) render more of themselves — their shadow trees' text and
  roles now reach `text` and `ax` — and read *more* errors: their modules,
  which failed early before, now load, define and upgrade, and every Material
  Web constructor then throws at `attachInternals`, which frot does not have
  (`bl-be13`, the next wall; filed, not chased, per the ruling's scope).

*Remeasured 2026-11-25, after §15.6–15.11 (`bl-be13`, `bl-9872`,
`bl-352f`, `bl-f432`, `bl-326a`, `bl-c1a3`).* Release builds of `a1ee372`
("before", the end of `bl-aff4`) and `a238ab7` ("after"), the same hour, one
egress, `--js --js-errors`, two runs per cell; a range where the runs
differed (shoelace.style and redhat.com stop on the network budget, which
moves run to run).

| page | `js.errors` before → after | `text` bytes | `ax` nodes | next wall |
|---|---|---|---|---|
| lit.dev | 37 → 0 | 5630 → 5630 | 195 → 195 | none on the page; no error |
| material-web.dev | 32 → 1 | 603 → 603 | 45 → 16 | `DOMParser` (the template-shadowroot ponyfill's feature test, `bl-f7f0`) |
| shoelace.style | 2–5 → 8 | 5628 → 5628 | 332 → 332 | the network budget (`@hotwired/turbo` from a CDN refused) |
| redhat.com/en | 125 → 20–22 | 11707 → 11707 | 536 → 536–539 | `performance.mark` (`bl-95e5`); then the network budget on the RHDS element modules |

- **lit.dev and material-web.dev**: every `attachInternals` throw is gone.
  material-web.dev's AX tree *shrinks* because its components now run: the
  nav drawer is collapsible below 1500 px (`matchMedia("(max-width:
  1500px)")`) and Lit renders its `<aside>` `inert`, as it does in a 1280 px
  Chrome; the 45 nodes before were the drawer of a page whose scripts had
  failed.
- **redhat.com** (Red Hat Design System, Lit): 100+ errors were the
  `attachInternals`/`ElementInternals` wall; what remains is
  `performance.mark` in three inline scripts and modules the network budget
  refuses.
- **shoelace.style**: its text and tree do not move; its extra errors are
  modules that now load far enough to reach the CDN fetches the budget
  refuses — the budget, not a missing API, is its wall.

### 15.6 `ElementInternals` and form-associated custom elements (`bl-be13`, 2026-11-25)

Material Web and Lit's form controls call `this.attachInternals()` in their
constructors; without it every such upgrade threw (§15.5). Measured on
Firefox 153.0esr (identity.md §3.19 rig, `js/tests/internals/`, 53 answers)
and, for what the views show, Chrome 158 (fidelity fixture `internals`).

**What the browsers do.**

| fact | value |
|---|---|
| `attachInternals()` | on an autonomous custom element whose definition exists; else `NotSupportedError` — "…to a customized built-in or non-custom element 'div'", "…to a non-custom element 'x-undef'", "AttachInternal() to 'x' is disabled by disabledFeatures" (`static disabledFeatures = ['internals']`), "AttachInternals() has already been called from 'x'" |
| `ElementInternals.prototype` | `setFormValue setValidity checkValidity reportValidity shadowRoot form willValidate validity validationMessage labels states`, then the 52 ARIAMixin members (`role`, `ariaLabel`… and the `…Element(s)` references); `new ElementInternals()` → Illegal constructor |
| ARIA on the internals | `null` until set; `ariaLevel = 3` reads `'3'`, `= undefined` reads `null`; no attribute is written. Chrome exposes each as the element's default where the author set no attribute: `internals.role='button'` is a button, a `role=` attribute wins, `ariaLabel` names, `ariaLevel` levels, `ariaHidden='true'` hides |
| `static formAssociated` | read once at `define` (a later assignment does nothing); with it, `formAssociatedCallback`, `formResetCallback`, `formDisabledCallback`, `formStateRestoreCallback` are read too |
| form-only members on a plain element | `form`, `labels`, `willValidate`, `validity`, `validationMessage`, `setFormValue`, `checkValidity`… throw `NotSupportedError: ElementInternals.<m>[ getter]: Target element is not a form-associated custom element`; `states` and the ARIA members work |
| form owner | the HTML rule (`dom::form`); `formAssociatedCallback(form)` each time it changes: after the upgrade's `connectedCallback`, on insertion after `connectedCallback`, on removal before it (`move` reads `assoc null, conn`), on a `form` attribute write. Inside the constructor `form` is still `null` |
| disabled | its own `disabled` or a disabled fieldset above, as a button; `formDisabledCallback(bool)` on each change, at upgrade too; `:disabled`/`:enabled` match it |
| `labels` | a `NodeList`, tree order, wrapping and `for` labels alike (a FACE is labelable); the same object at every read while unchanged |
| validity | `setValidity(flags, message, anchor)`: any true flag needs a non-empty message (`TypeError … Need to provide validation message`); an anchor outside the element → `NotFoundError`; no flag clears the message. `checkValidity`/`reportValidity` fire a cancelable, non-bubbling `invalid` and answer `false`; a disabled or `readonly` element does not validate. `:invalid`/`:valid` match it, and its form and fieldset |
| `states` | `CustomStateSet`, a setlike (`add` answers `undefined`); any string is accepted; `:state(x)` matches case-sensitively; `:state()` and `:state(a b)` are `SyntaxError`s |

**The design.** The facts the views read live in the arena,
`dom::live::internals` — form-associated, the custom states, whether a
validity flag is set, the ARIA defaults — written through by
`prelude/internals.js` and read back by it, never copied: `:state()`
(`Simple::CustomState`), `:disabled`/`:valid` (a FACE is a listed,
validatable control), the label rule (`Document::labels`), and `ax`, which
asks `Document::aria(id, el, name)` — the author's attribute, else the
internals default — for `role`, `aria-label`, `aria-level` and
`aria-hidden`, and names a FACE from its label before its contents.
`prelude/facereact.js` wraps the mutation seam outside cereact.js's and queues
the two form callbacks by comparing each query's answer with the last one it
reported; that last owner is what `internals.form` reads. A detached
control's `form` attribute now names nothing (`dom::form_owner`), as HTML's
"reset the form owner" says.

**Residuals.** `setFormValue` keeps nothing — frot submits no form and
`new FormData(form)` is refused (identity.md §11); ~~`form.reset()` is not
built, so `formResetCallback` never runs and the probe's `reset` answer is
declared~~ *(built 2026-11-29, `bl-435e`, `prelude/formsubmit.js`, measured in
`js/tests/formsubmit/`: `reset()` fires a cancelable, bubbling `reset`, then
forgets every checkedness and selectedness a script set on the form's controls
— `Document::unpick`, so the attributes answer again — and runs each FACE's
`formResetCallback`; a value is not reset, since frot keeps no dirty value.
`submit()` is a navigation, refused and counted (§11); `requestSubmit
(submitter)` checks the submitter as Firefox does, fires `invalid` at each
`:invalid` control and stops, else fires a `SubmitEvent` and, uncancelled,
is refused the same way; `checkValidity`/`reportValidity` are the same
validation without the submit)*; `formStateRestoreCallback` never runs (nothing is restored); the
ARIA element-reference members are held but reach no view
(`ariaLabelledByElements` does not name); a FACE's owner is not re-computed
when a form with a matching `id` is inserted or renamed; the probe predates
`CSS.supports` (§21, which answers `selector(:state(x))` true) and does not
ask it.

### 15.7 Events across shadow boundaries (`bl-9872`, 2026-11-25)

Measured on Firefox 153.0esr (identity.md §3.19 rig, `js/tests/composed/`,
16 answers, every listener's phase, target and `composedPath()`), and built
in `prelude/eventpath.js`, under the one dispatch path (events.js, `bl-810b`):

- **Get the parent.** A slotted node's parent is its slot (so an event in
  the light tree passes through the slot and the shadow root on its way to
  the host); a shadow root's is its host, except when the event is not
  `composed` and the root is the target's own — then the path ends there.
  An event dispatched at a shadow root that is not composed reaches that
  root alone.
- **Retargeting.** Each object on the path sees `event.target` retargeted
  into its own tree (DOM "retarget": the host of the shadow tree holding
  the target, repeatedly, until the object can see it). An object is *at
  target* (phase 2) where that target is itself: the first object, and
  every shadow host the event leaves — so a host's listeners run, in phase
  2, even for an event that does not bubble.
- **`composedPath()`.** The path during dispatch, less what a closed shadow
  tree holds when the current target is outside it (DOM's hidden-level
  count over closed roots and slots in closed trees); empty after.
- **After dispatch** `event.target` is the target the last object saw, or
  `null` if that is still inside a shadow tree (DOM "clearTargets"): a
  composed event from a shadow tree reads its host, an uncomposed one
  `null`.

Not built: `relatedTarget` retargeting (frot raises no pointer or focus
events, §11) and the touch target list.

### 15.8 `slotchange` (`bl-352f`, 2026-11-25)

Measured on Firefox 153.0esr (identity.md §3.19 rig, `js/tests/slotchange/`,
17 steps, each read a task later). A slot whose assigned nodes change is
*signalled*; in the mutation-observer microtask, after the observers'
callbacks, each signalled slot gets one `slotchange` (bubbles, not composed,
not cancelable, trusted) however many changes the task made. Signalled:
every slot that gains or loses an assigned node — a slottable inserted,
removed, or given another `slot`; a slot inserted (it takes nodes from the
slot that had them), removed or renamed; a host with no listener and no
document (a detached host) included. A slot that lost nodes is signalled
before one that only gained them (inserting a slot fires the old slot first,
then the new one), each group in tree order. **Firefox's own rule**, kept:
a slot with nothing assigned is also signalled when its own child list
changes (its fallback), though not for a deeper change or a text edit. A
slot assigned into another slot passes its event up through that slot
(§15.7's path), so an outer slot's change is heard on the inner slot too.
Setting a `slot` attribute to the value it has signals nothing.

Assignment stays a query (§15.2 item 7); `prelude/shadow.js` finds a change
by asking it around each tree mutation — the slots of the shadow trees the
mutation can touch, before and after — and `observer.js` delivers the
signals in its microtask. Slots declared by the parser before any script
ran are never signalled for what the parse assigned them.

### 15.9 Manual slot assignment (`bl-f432`, 2026-11-25)

Measured on Firefox 153.0esr (identity.md §3.19 rig, `js/tests/assign/`, 21
steps with the `slotchange`s each made). In a shadow root attached with
`slotAssignment: "manual"` (or `shadowrootslotassignment=manual`) nothing is
assigned by name. `slot.assign(...nodes)` (elements and text only; anything
else is a `TypeError`, "Argument N could not be converted to any of:
Element, Text.") gives the slot its *manually assigned nodes*: each once, in
the order given, taken from any other slot that had them. A slot's assigned
nodes are those of its list that are children of its tree's host, in the
list's order — so a node moved out of the host and back is assigned again,
and a slot removed and reinserted keeps its list. A node's `assignedSlot` is
the slot in its parent host's shadow tree whose list holds it. In a
named-assignment root the list is kept but ignored. `assign()` signals each
slot whose list it changed (one that lost a node first, then the slot
itself), whether or not what it shows changed; the same list again signals
nothing.

The lists are live state (`dom::live::assign`); `Document::assigned` and
`assigned_slot` read them for a manual root, so the flat tree, the views and
§15.8's change detection follow without more. **Firefox's parse into
place**, kept: a slot the markup parser made (`innerHTML`, `setHTMLUnsafe`)
with fallback children is signalled when it reaches a shadow tree, assigned
or not.

### 15.10 `setHTMLUnsafe` (`bl-c1a3`, 2026-11-25)

Measured on Firefox 153.0esr (identity.md §3.19 rig, `js/tests/sethtml/`, 12
answers). `Element.prototype.setHTMLUnsafe(html)` and
`ShadowRoot.prototype.setHTMLUnsafe(html)` (one required argument, coerced
to a string) replace what the node holds — a template's contents for a
`<template>` — as the `innerHTML` setter does, but the parse admits
declarative shadow roots: a `<template shadowrootmode=open|closed>` child of
a valid host becomes its shadow root, at any depth, inside a template's
contents too. Scripts it makes never run. Built as `innerHTML`'s one
parse with the flag `Document::parse_fragment` already had for the
document's own parse (`__frot_fragment(html, true)`, `markup.js`
`__frot_set_inner`); the custom element reactions scope it like `innerHTML`.

~~Declared: **`Document.parseHTMLUnsafe`** is absent — Firefox answers a new
`HTMLDocument`, and frot has one document per realm (§2; `bl-f7f0`).~~
*(Built 2026-11-29, `bl-f7f0`, §17.)* Declared: **A
defined element `setHTMLUnsafe` makes** is upgraded at once by frot, as
`innerHTML`'s is; Firefox upgrades it a task later without its
`connectedCallback` (measured), which frot does not copy.

### 15.11 Focus in shadow trees and `delegatesFocus` (`bl-326a`, 2026-11-25)

Measured on Firefox 153.0esr (identity.md §3.19 rig, `js/tests/delegates/`,
12 answers):

- **Focus may be inside a shadow tree.** An element there that can take
  focus takes it (`focused_element` asks whether it is connected
  shadow-including, as `Document::connected` does).
- **`host.focus()`** on a host whose shadow root delegates focus focuses its
  *focus delegate*: where focus already is, when that is inside its shadow
  tree (then nothing changes and no event fires); else its first
  `autofocus` element that can take focus; else its first element that can,
  in tree order; with none, nothing happens. A host that does not delegate
  is focused itself, if it can be (`css::focus_target`).
- **`blur()`** on a delegating host takes focus from inside its shadow tree;
  on any other host it does nothing unless the host itself is focused
  (`css::blur_target`).
- **`document.activeElement`** and **`shadowRoot.activeElement`** answer
  the focused element retargeted into their own tree — the host whose
  shadow tree holds it — or `null` (a root) / `body` (the document) when
  focus is not in or under that tree (`css::active_in`).
- **`:focus`** matches the focused element and every host whose shadow tree
  holds it, delegating or not; **`:focus-within`** climbs through shadow
  roots to their hosts.

- **Focus events** (`bl-25e4`, `js/tests/focusev/`, 12 answers): moving
  focus fires `blur` then `focusout` at the element losing it — focus has
  already left it, so `activeElement` reads the body — then `focus` then
  `focusin` at the one gaining it; `blur()` fires the first pair alone.
  Every mover takes that one path — `focus()`, a dialog's `show()`/
  `showModal()`/`close()`, a popover's `autofocus` (`bl-5913`,
  `js/tests/focusmove.rs`, measured). Each is a trusted, composed `FocusEvent` (view the window, `focusin`/
  `focusout` bubbling) whose `relatedTarget` is the other element. Dispatch
  retargets `relatedTarget` per listener as it does the target, and a path
  stops where it would climb into the related target's host (DOM "dispatch"),
  so focus moving inside one shadow tree is heard inside it alone; this
  holds for a page's own `MouseEvent` too. A focused element that is
  removed fires nothing, and Firefox has no `onfocusin` handler.

Not built: `autofocus` inside a shadow tree is not looked for at load.
(`hidePopover()` and `close()` give focus back since `bl-e5fa`.)

## 16. Streams (`bl-96f7`, 2026-11-24)

Cloudflare's managed challenge on medium.com and npmjs.com reads
`ReadableStream.prototype` from a timer and, finding nothing, throws and never
answers (challenge.md §11.7). Under the standing ruling (identity.md §10:
match what the server requires, a real implementation, not a costume) frot
builds the WHATWG Streams standard as its abstract operations say.

### 16.1 What Firefox 153.0esr has (measured)

Read on the identity.md §3.19 rig, as page scripts in the page's own realm:
`ReadableStream` (with `from`, `values` and `[Symbol.asyncIterator]` the same
function), `ReadableStreamDefaultReader`, `ReadableStreamDefaultController`,
`ReadableByteStreamController`, `ReadableStreamBYOBReader`,
`ReadableStreamBYOBRequest`, `WritableStream` and its writer and controller,
`TransformStream` and its controller, `ByteLengthQueuingStrategy`,
`CountQueuingStrategy`, `TextEncoderStream`, `TextDecoderStream`,
`CompressionStream`, `DecompressionStream`. `Response.body` and
`Blob.prototype.stream()` are **byte** streams (a BYOB reader works on both).
Three facts a reading of the standard would get wrong:

- **A transformer's `cancel` is never read.** Firefox 153 implements
  TransformStream as the standard stood before that member: cancelling the
  readable side errors the writable side with the reason, and `abort` errors
  the readable side; nothing of the transformer's is called.
- **A piped abort cancels the source before it aborts the destination.**
- **Error messages are Gecko's**, several without the `Interface.member:`
  prefix (`Stream is closed or closing`, `Releasing lock`, `Canceled Locked
  Stream`, `Can not close locked stream`, `Terminating the stream`).

The oracle is not a table typed from these readings: 147 calls
(`tests/fixtures/js/streams-probe.js` — every interface's members, lengths and
descriptors, then constructor conversions, reads, BYOB fills, backpressure,
pipes with each option, tee, iteration, transforms, text streams, `Response`
and `Blob` bodies) were run in Firefox and their answers captured verbatim in
`tests/fixtures/js/streams-firefox153.json`. `js::tests::streams` runs the
same file in frot and requires the same answer for every key but the three
residuals below.

### 16.2 The design, in the order it happens

1. **One set of abstract operations, shared by nine prelude files** through a
   `__frot_streams` object that `response.js`, their last user, removes:
   `streams.js` (queues, strategies, the stream's state, the default
   controller), `streamread.js` (the ReadableStream interface and both
   readers), `streambyte.js`/`streambyob.js` (the byte controller and BYOB
   request), `streamwrite.js`/`streamwriter.js` (WritableStream's state
   machine and its writer), `streampipe.js` (pipeTo, pipeThrough, tee),
   `streamiter.js` (async iteration, `from`, then `locked`, last as measured),
   `streamxform.js` (TransformStream, the strategies, the text streams,
   `Blob.stream`). Every internal slot is in brand.js's one WeakMap: an
   instance owns nothing.
2. **Promises are the loop's.** A stream runs on promise reactions only — no
   timer, no host call — so it lives inside the §5 microtask drain and the
   run's one compute budget like any page code.
3. **A body is bytes until a page asks for a stream.** A `Response` keeps the
   text frot fetched (or the `BodyInit` it was built from) as bytes; the
   first read of `body` makes a byte stream that holds them as one chunk.
   Every reader method (`text`, `json`, `arrayBuffer`, `bytes`, `blob`) reads
   through that stream, so `bodyUsed` is simply the stream's "disturbed" and a
   locked or read body refuses as Firefox does; `clone` tees. A `Response`
   built from a string, a Blob, a `URLSearchParams` or a `FormData` carries
   the Content-Type Firefox gives it.
4. **Async iteration runs its steps at once when nothing is in flight.**
   QuickJS does not await `return()` when a `for await` loop breaks; Firefox
   does, so by the loop's next line the reader is released. Running the
   return steps synchronously when no `next()` is pending gives the same
   observable state.

### 16.3 What this does not solve (declared residuals)

- `TextDecoderStream` decodes UTF-8 only — `encoding.js`'s refusal of every
  other label (identity.md §11), so `new TextDecoderStream('latin1')` throws
  where Firefox answers `windows-1252`.
- `CompressionStream`/`DecompressionStream` are absent: a deflate codec is a
  dependency or a codec written here, neither earned by a measured page.
- `Response` still has no `formData`, `type` or `redirected`, and ignores its
  `init` argument; `AbortSignal` (abort.js) still reports
  `[object EventTarget]`.
- Chunking: a body or a blob is one chunk; Firefox splits large ones. Both are
  legal schedules of the standard.

## 17. Second documents (`bl-f7f0`, 2026-11-29)

*Supersedes §2's "the arena stays the one document" for documents a script
makes (Mark ruled yes on `bl-f7f0`), §15.3's "template contents have the page
as `ownerDocument`", and §15.10's declared `parseHTMLUnsafe`.* A page asks
for a document that is not the page: `DOMParser` (material-web.dev's
template-shadowroot ponyfill feature-tests with it), `parseHTMLUnsafe`,
`document.implementation.createHTMLDocument` (jQuery's parse test),
`new Document()`, `document.cloneNode`, an XHR's `responseXML`.

### 17.1 What Firefox does (measured)

Firefox 153.0esr, the identity.md §3.19 rig, the probe as a page script
(`js/tests/docs/`, 63 answers; `js/tests/net/xhrdoc.*`, 9).

| fact | value |
|---|---|
| `DOMParser` `text/html` | a new `HTMLDocument`; `URL` the page's, `readyState` `uninitialized`, `compatMode` from the parse (`BackCompat` with no doctype), `defaultView` and `location` `null`; scripting off (scripts never run, not even moved into the page); `includeShadowRoots` ignored — a declarative root stays a `<template>` |
| `DOMParser` XML types | an `XMLDocument` whose `contentType` is the type given, `readyState` `complete`; not well-formed: one `parsererror` element in Mozilla's parsererror namespace; any other type: `TypeError … is not a valid value for enumeration SupportedType.` |
| `Document.parseHTMLUnsafe(html)` | as `DOMParser`'s HTML, but `URL` `about:blank` and declarative shadow roots attached |
| `implementation` | one `DOMImplementation` per document: `hasFeature`, `createDocumentType`, `createDocument` (an `XMLDocument`, `contentType` by namespace: XHTML, SVG, else `application/xml`), `createHTMLDocument(title)` (doctype, `html`/`head`/`title`/`body`; `URL` `about:blank`, `readyState` `complete`) |
| `new Document()` | a `Document` (not `XMLDocument`), `application/xml`, empty, `complete` |
| `document.cloneNode(deep)` | an `HTMLDocument` with the page's `URL` and `title`, `uninitialized`, no `defaultView` |
| a node of another document inserted, `adoptNode`, `importNode` | adopted (insert adopts too): `ownerDocument` changes for the subtree; import clones into the importing document |
| custom elements | a second document has no registry: `createElement` of a defined name there is a plain `HTMLElement`, not `:defined`, never upgraded; an already-custom element moved there hears `disconnected`, `adopted(old, new)`, `connected` (it *is* connected — to that document) |
| template contents | owned by the document's *template contents owner document*: one inert `HTMLDocument` per document (the page's has the page's `URL`, `uninitialized`), whose own templates use itself; contents are not upgraded until imported |
| a second document's members | `isConnected` true in its tree, `cookie` `''` (a write is dropped), `hidden` true, `visibilityState` `hidden`, `hasFocus()` false, `activeElement` its body, `referrer` `''`, `currentScript` `null`; its `<img>` never loads (`complete` true) |
| XHR | `responseXML` parses an XML-typed body (none is `text/xml`) for `responseType` `''`/`document`; `document` also takes `text/html` (`readyState` `complete`); not well-formed: `null`; `json` parses or answers `null`; `arraybuffer` an `ArrayBuffer`, `blob` a `Blob` typed by the Content-Type (`bl-681a`) |

### 17.2 The design, in the order it happens

1. **A document is one more parentless arena node** (`dom/owner.rs`), as a
   fragment and a template's contents already are (§2, §15.2): no third
   mechanism, no second arena. `NodeKind::Document` at an id other than
   `Document::ROOT` is a second document; the views walk from `ROOT` and
   never reach one, so nothing it holds is rendered, laid out or reported.
   A frame's document stays what §14 made it: the `ROOT` of its own realm's
   arena.
2. **Every node records its node document** (`NodeEntry::owner`), set to the
   page's at creation. It is the one stored fact, because a detached node's
   document cannot be computed; DOM "adopt" (`Document::adopt`) rewrites it
   over a shadow-including subtree, and `insert_child` adopts whatever it
   moves into the parent's document, so "a node's owner is its tree's
   document" holds after every insertion by construction.
3. **Template contents owner documents are made on first need**
   (`Document::template_doc`, a `(document, owner)` pair list): adopting a
   template moves its contents to the new document's. The page's parse,
   `parse_fragment` and `parse_document` settle their templates the same way.
4. **Connected is two questions.** `Document::tree_doc` answers DOM's
   "connected" to any document (`isConnected`, the custom element
   callbacks); `Document::connected` keeps its meaning, *connected to the
   page*, for everything that runs or fetches: script preparation, frames,
   `srcdoc`, focus, form owners. A script prepared inside a second document
   is marked started there (HTML: scripting is disabled for it), so it never
   runs, even moved into the page.
5. **What a document is beyond its tree lives on its wrapper**
   (`prelude/docs.js`): content type, URL, compat mode, ready state, set by
   whatever made it. The page's are the window's; a template contents owner
   document the arena made takes its document's (`__frot_template_source`).
   `defaultView`, `location`, `cookie`, `hidden`, `referrer`, `hasFocus`,
   `activeElement`, `currentScript` answer the page's values for the page
   only. `tagName` upper-cases in an HTML document only.
6. **Nothing in a second document runs, fetches or upgrades.** Custom
   element lookup answers no definition for an element not owned by the
   page; `Document.createElement`/`importNode` are one `[CEReactions]`
   scope, so the upgrade queued at creation is judged after the node reaches
   its document; `adoptedCallback` is queued wherever the owner changes;
   an image owned by a second document makes no request, and one adopted
   into one has its request ended.
7. **XML** is parsed by `xml5ever` — already compiled into the tree under
   `markup5ever_rcdom` — into the same arena; its reported errors make the
   parsererror document. `XMLHttpRequest` gains `responseType`,
   `responseXML` and the `document`/`json` responses over the same makers.

### 17.3 What this does not solve (declared residuals)

- *(Superseded by §22, `bl-5f05`.)* **The arena keeps lower-cased local names and no namespace** (identity.md
  §11, `bl-5f05`): in an XML document `Kid` reads `kid`, `createElement('DiV')`
  makes `div`, no element has `namespaceURI`, interfaces follow the tag
  (`[object HTMLDivElement]` where Firefox answers `Element`), `xmlns` is not
  kept and markup serializes as HTML (`<b></b>`, not `<b/>`). Declared in the
  probe (six keys). `XMLSerializer` is absent. An element inside `<svg>` or
  `<math>` does read its HTML-parser name (`foreignObject`, never upper-cased,
  `bl-84d5`) — by where it sits, so `createElementNS(svgNS, 'clipPath')`
  reads `clippath` until it is inserted under an `<svg>`.
- xml5ever accepts some markup Firefox calls not well-formed (an unquoted
  attribute value, a bare `&` — `bl-69c6`, §22.3), and the parsererror
  element's text is frot's own (§22.3).
- A node of a second document made in a frame realm cannot be adopted into
  its parent window (`adopt.js` finds a node's window by its document's
  `defaultView`, which is `null`).
- A `Range`'s `createContextualFragment` parses into the page's arena
  whichever document the range is in (§19); `document.lastModified` is absent on every document.
- Firefox upgrades a `setHTMLUnsafe`-made element a task later (§15.10);
  frot's second documents never upgrade, so that difference is unchanged.

## 18. UI events (`bl-ff46`, 2026-12-18)

`UIEvent`, `MouseEvent`, `PointerEvent`, `KeyboardEvent`, `FocusEvent` and
`InputEvent` are built in `prelude/uievent.js` and `uievent2.js`, each a
constructable interface over `event.js`'s `Event`. They exist for pages that
build and dispatch their own (`el.dispatchEvent(new MouseEvent('click'))`) and
for feature tests; §11 is unchanged — the host still fires none of them.

**Measured** on Firefox 153.0esr (identity.md §3.19 rig,
`js/tests/uievent/`, 122 answers, all matched): member lists and order, the
constants (UIEvent's two `SCROLL_PAGE_*`, `MOZ_SOURCE_*`,
`DOM_KEY_LOCATION_*` and Gecko's 186 `DOM_VK_*`, on prototype and
constructor), each init dictionary's WebIDL conversions and messages (the
message names the dictionary that declares the member: `'view' member of
UIEventInit` even for a `MouseEvent`), the `init*Event` legacy methods (no-ops
while dispatched), `getModifierState` (Accel is Control; OS is always false),
and `document.createEvent` for `UIEvent(s)`, `MouseEvent(s)`, `KeyboardEvent`
and `FocusEvent` (whose events' `view` is the window). Gecko facts a spec
reading would miss: a `MouseEvent`'s screen/client coordinates are floored to
whole pixels and its movement truncated, while a `PointerEvent` keeps the
fraction; a constructed `KeyboardEvent` is never `composed`; `which` is a
mouse event's `button + 1` and a key event's init `which`; a pointer event's
tilt pair and angle pair are each derived from the other when only one is
given, after the azimuth is brought into [0, 2π), the altitude into
[0, π/2] and each tilt into [-90, 90].

**Residuals.** `offsetX`/`offsetY` are measured from the target's box as
frot lays it out (layout.md §6 — no borders, margins or positioning), so they
agree with Firefox only where the layouts agree; `layerX`/`layerY` are 0, as
Firefox answers for a page-made event. frot has no `DataTransfer` or
`StaticRange`, so an `InputEvent` init naming one is refused as Firefox
refuses a wrong object. `WheelEvent`, `CompositionEvent` and `DragEvent` are
not built (`bl-b47e`'s sweep lists them).

## 19. Range (`bl-7b6b`, 2026-12-18)

`document.createRange()` and `new Range()` answer a `Range` (under
`AbstractRange`) built in `prelude/range.js`, for what pages use one for:
`selectNodeContents(el)` then `createContextualFragment(markup)` — Turbo and
template libraries parse markup that way because, unlike `innerHTML`, the
fragment's scripts run once it is inserted (the arena's fragment parser
leaves them not yet started, `Document::parse_fragment`'s `runnable`).

**Measured** on Firefox 153.0esr (identity.md §3.19 rig, `js/tests/range/`,
32 answers): the boundary attributes on `AbstractRange`, `collapsed` and
`commonAncestorContainer`; `setStart`/`setEnd` and the four `set*Before/After`
(a point in another tree, or past the other end, collapses the range to it;
a doctype is `InvalidNodeTypeError`, an offset past the node's length
`IndexSizeError`); `collapse`, `selectNode`, `selectNodeContents`,
`cloneRange`, `detach` (a no-op), `toString`; the four comparison constants;
and `createContextualFragment`'s context (the start node's element, its
parent's for character data, a `<body>` for a document, a fragment or an
`<html>`). A boundary point is compared by its node's child indices from the
root, then its offset (DOM "position of a boundary point").

**Residuals.** A range is not live: a mutation does not move its boundary
points (declared in the probe, two keys). The content methods
(`cloneContents`, `extractContents`, `deleteContents`, `insertNode`,
`surroundContents`), the comparisons (`compareBoundaryPoints`, `comparePoint`,
`isPointInRange`, `intersectsNode`) and `getClientRects`/
`getBoundingClientRect` are not built; `StaticRange` is not built either.

## 20. The receiver check (`bl-9df0`, 2026-12-18)

**The invariant.** A member of a web interface — getter, setter or operation
— runs only on a receiver that inherits that interface's prototype. On
anything else it answers Firefox's `TypeError: '<member>' called on an object
that does not implement interface <I>.` — thrown, or as a rejection when the
member returns a promise. A null or undefined receiver is the window.

**Measured** on Firefox 153.0esr (identity.md §3.19 rig):
`js/tests/brandck/sweep.js` calls every member of every interface prototype
the window exposes on a plain object — 9047 members. All but 266 answer
exactly that error. The 266, kept verbatim in `sweep153.json`: 204 members
return a promise and reject with it; 44 are `Array.prototype`'s own functions
on a list interface (`NodeList.prototype.forEach === Array.prototype.forEach`,
@@iterator, `keys`/`values`/`entries`), which take any receiver; 18 are the
[LegacyLenientThis] handlers (`onmouseenter`, `onmouseleave`,
`onreadystatechange`), which answer `undefined`.

### 20.1 The design, in the order it happens

1. **A module defines its members and checks nothing.** No file carries a
   receiver check. A member reads its state (`slots(this)`) as if the receiver
   were right, because by the time it runs it is.
2. **A promise-returning member is marked where it is defined:**
   `__frot_promised(fn)` (brand.js) records the function and returns it. The
   mark is the function's, not a name's — `close` is a promise on a stream and
   not on a dialog. The name table this replaces (`decode`,
   `requestFullscreen`, `exitFullscreen`, looked up in a plain object) would
   have made `TextDecoder.decode` and every `toString` reject.
   A [LegacyLenientThis] member is marked the same way, `__frot_lenient(fn)`,
   and answers `undefined` instead of throwing (`bl-0fc8`): the getters and
   setters of `onmouseenter`/`onmouseleave` on `HTMLElement`, `SVGElement`
   and `Document`, and `Document`'s `onreadystatechange`. One map in
   brand.js holds both marks.
3. **After the last module, `nativebrand.js` asks which interfaces exist**
   (`__frot_iface_seal`): every global the prelude added whose prototype is
   tagged (@@toStringTag) with the global's name. A query, not a registry — a
   hand-rolled constructor needs no registration (the observers and the audio
   nodes were never registered, so never checked), and an alias (`Image`) is
   not a second interface. `URL`, `URLSearchParams`, `AbortController` and
   `AbortSignal` had no tag; they have Firefox's now.
4. **It wraps every own member of each prototype once** in the check above.
   The wrapper keeps the member's `length` and is branded with the member's
   WebIDL name (`get href`, `append`). Two keys holding one function
   (`entries` and @@iterator) get one wrapper; a function that is
   `Array.prototype`'s is left alone.
5. **At call time** the wrapper tests `P.isPrototypeOf(receiver)`, else — for
   another window's object, whose prototypes are that window's — whether the
   receiver's chain holds a prototype tagged `<I>`.

Deleted by this: the receiver checks in `streamread.js` (`guard`, with its
per-call tag and name arguments on all fifteen `S.members` calls), `blob.js`
(two), `filereader.js`, `formdata.js`, `geometry.js`, `idle.js`, `subtle.js`
(two), `internals.js`, `treewalker.js`, `nodeiter.js`, `perfobserver.js` and
`streamxform.js`; the `iface` slots two of them stored to check against;
the registry of built interfaces and the list of ten hand-rolled constructors
passed to it; and the second native-code sweep over the node interfaces (the
wrapper is branded when it is made).

**The test is the whole surface, not a sample.**
`every_member_answers_a_foreign_receiver_as_firefox_153_does` runs the same
sweep in frot and requires every member frot has to answer as the capture
says: the receiver error unless the capture lists it. A promise-returning
member added without its mark, a check that names the wrong interface, and a
constructor left untagged (so unchecked) each fail it.

### 20.2 What this does not solve (declared residuals)

- **A forged receiver passes.** `Object.create(Blob.prototype).size` and
  `Object.setPrototypeOf(url, Blob.prototype)` throw the receiver error in
  Firefox (measured), where an object *is* its interface from birth. Here
  "implements" is the prototype chain — computed, nothing stored on any
  object — so a forged object passes the check and the member runs on empty
  state: an engine `TypeError` (`cannot read property 'length' of undefined`)
  or `undefined`. The dozen files that checked a private slot were exact for
  their own interfaces; the node interfaces never were. Exactness everywhere
  means recording every platform object at each of ~90 creation sites, shared
  across windows; not built.
- **Members that live on the instance are unchecked**: the window's own
  (`setTimeout.call({})`, `atob.call({})`) and the [LegacyUnforgeable] ones of
  `Location` and `document.location`. Firefox throws the receiver error naming
  `Window`, `Location`, `HTMLDocument` (measured).
- **The engine's own classes keep the engine's messages**: `DOMException`'s
  three getters (`DOMException object expected`), and `forEach` on a list
  interface with no callback (`not a function`; Firefox `missing argument 0
  when calling function Array.prototype.forEach`).
- **Only the receiver check rejects.** WebIDL turns *every* exception of a
  promise-returning operation into a rejection; the argument checks of those
  members still reject by hand, each in its own module.
- **Cost**: one wrapper per member, made at startup, and one prototype-chain
  test per call. A `--js` run of a one-script page takes ~50 ms with the check
  on the node interfaces only and with it on all of them (40 runs each; the
  difference is inside the noise).

## 21. The CSS namespace (`bl-07bb`, 2026-12-18)

`CSS` was the global most often missing on real sites (7 of 8 in `bl-b47e`'s
ranking): `CSS.supports()` for feature tests, `CSS.escape()` for building
selectors. It is built in `prelude/cssns.js`, with the Highlight API it
publishes in `prelude/highlight.js`.

**Measured** on Firefox 153.0esr (identity.md §3.19 rig, `js/tests/cssns/`,
357 answers): `CSS` is a plain object (prototype `Object.prototype`, not
constructable or callable), a non-enumerable writable configurable window
property owning, in order, `supports`, `escape`, `registerProperty` (methods
of length 1 that refuse `new`) and an enumerable `highlights` getter, tagged
`CSS`; there are no unit factories (`CSS.px` is undefined). `escape` is CSSOM's
serialize-an-identifier, built exactly. `supports()` with no argument throws
`CSS.supports: 0 is not a valid argument count for any overload.`; one
argument is a condition, two or more a property and a value, each
stringified.

**How `supports()` answers, in order.** The prelude hands the strings to one
syscall, `__frot_css_supports`, and `css/supports.rs` answers:

1. Comments are removed (strings kept whole).
2. A condition is parsed by the `<supports-condition>` grammar — `not X`, or
   `X` joined by only `and`s or only `or`s; keywords case-insensitive; an
   identifier directly followed by `(` is a function, so `not(x)` is not a
   negation; a string, `(` or `[` still open where the text ends is closed
   there (`selparse::closed`, the recovery a query's selector gets, so
   `selector(a[b` is true; `bl-a7ec`, probe `js/tests/supopen/`). If it does
   not parse, it is tried once more wrapped in brackets (how `display: grid`
   passes). Anything balanced that is not a condition, a declaration or a
   known function is false (`<general-enclosed>`), and `not` of it is true.
3. A declaration (`prop: value`, or the two-argument form) is looked up in
   `css/supports/firefox153.txt`: Firefox's 571 property names (ASCII
   case-insensitive) and, per property, the keywords it accepts. A
   custom property (`--x`) takes any balanced value. A value that is one
   identifier is answered from the property's keyword set (plus the CSS-wide
   keywords; `*` marks a property taking any identifier, `--` one taking a
   dashed identifier). Any other value is only checked for form: brackets
   balanced, no `;` or `!` outside them, no `{}`. Inside a condition a
   trailing `!important` is allowed; in the two-argument form it is not.
4. `selector(X)` holds when X is one complex selector (no list, no leading or
   trailing combinator) that frot's selector parser reads, with a
   pseudo-element only in its last compound (the parser holds every name to
   an identifier, so `.1a` is false), and every pseudo-class and pseudo-element, at any depth, one
   Firefox accepts. `font-format()` and `font-tech()` take the measured
   names.

**The table is generated, never edited.** `css/supports/measure.py` drives
the rig over Marionette: it takes every property name and the keywords each
advertises from `InspectorUtils` (chrome context), adds the named and system
colours and a list of pseudo-class, pseudo-element and font names, then
keeps only what `CSS.supports()` in a page served from 127.0.0.1 answers
true — brute force, about 500,000 calls. Re-run it for the next ESR. The
encoding shares one line among properties with the same keyword set and
names the colour keywords once (`@color`): 24 KB, 197 lines.

**`registerProperty`** checks its argument as Firefox does — the argument
count, a dictionary, the required `inherits` then `name`, a custom-property
name, the `syntax` descriptor's grammar (data type names, identifiers, `+`/`#`,
`|`), an initial value required unless the syntax is `*`, and a second
registration of a name (`InvalidModificationError`).

**`Highlight` and `HighlightRegistry`** are built to the measured shape: a
`Highlight` is a setlike of ranges (an `AbstractRange` is required),
`priority` a long, `type` one of three values; `CSS.highlights` is one
maplike registry per window. Both are backed by a real `Set`/`Map`, so their
iterators are `Set Iterator`/`Map Iterator` exactly as Gecko's.

**Residuals** (declared in the probe and in `css/supports/tests.rs`):

- A value that is not a single keyword — a number, a dimension, a function, a
  string, several components — is only checked for form, so `display: 5`,
  `width: url(x)`, `color: "red"`, `color: red,` and a five-value `margin`
  answer true where Firefox answers false. A keyword no candidate source
  named is absent from the table and answers false.
- `selector()` leaves a functional pseudo's argument to frot's parser
  (`:nth-child(bogus)` is true) — but each argument of `:is()`, `:where()`
  and `:not()` must be a selector with no pseudo-element, so
  `selector(:is(div >))` is false as in Firefox (`bl-cc4e`, css.md) — and
  reads no namespace prefix (`*|a` is
  false). A pseudo the generator's candidate list does not name is false.
- `registerProperty` holds the initial value to well-formedness, not to the
  syntax (`<length>` with `red` or `1em` is accepted), and a registration
  reaches neither the cascade nor `getComputedStyle`.
- A highlight is never painted, and `highlightsFromPoint` always answers
  `[]`: frot has no hit testing.
- A bad `new`, call or Symbol argument throws in the engine's own words
  (identity.md §11, "Engine error messages").

## 22. Namespaces (`bl-5f05`, 2026-12-18)

**The invariant.** An element's namespace, prefix and local name are facts
stored on it when it is made, by whatever made it, and never change. Nothing
in the arena lower-cases a name and nothing asks where an element sits to
learn what it is. Every other name a page or a view reads is derived from
those three facts and the kind of document the element is in.

Until now the arena kept a lower-cased local name and nothing else
(`dom/parse.rs` threw away the namespace and the case html5ever had already
worked out), and `bl-84d5` put SVG's camelCase back by tree position
(`css/foreign_name.rs`: a 37-name table, consulted when an ancestor is
`<svg>`). Position is the wrong fact, measured: an element made by
`createElementNS(svgNS, 'clipPath')` is `clipPath` before it is inserted
anywhere, and one made by `createElement('clipPath')` stays
`clippath`/`CLIPPATH`/`HTMLUnknownElement` inside an `<svg>`.

**Measured** on Firefox 153.0esr (identity.md §3.19 rig): `js/tests/ns/`,
109 answers kept verbatim in `firefox153.json`. What the design rests on:

| fact | Firefox 153.0esr |
|---|---|
| a parsed `<div>` inside `<foreignObject>` inside `<svg>` | `namespaceURI` XHTML, `tagName` `DIV` — the parser decides per element |
| `createElementNS(svgNS, 'clipPath')`, detached | SVG, `localName`/`tagName` `clipPath` |
| `createElementNS(svgNS, 'CLIPPATH')` | SVG, `CLIPPATH` kept, `[object SVGElement]` |
| `createElementNS(svgNS, 'svg:rect')` | `prefix` `svg`, `localName` `rect`, `tagName` `svg:rect` |
| `createElementNS(xhtmlNS, 'DIV')` | XHTML, `localName` `DIV` (kept), `[object HTMLUnknownElement]` |
| `createElementNS(xhtmlNS, 'x:div')` | `prefix` `x`, `tagName` `X:DIV`, `[object HTMLDivElement]` |
| `createElementNS(null, 'Foo')`, `('urn:x', 'a')` | `namespaceURI` null / `urn:x`, `[object Element]` |
| `tagName` | the qualified name; upper-cased only for an XHTML-namespace element in an HTML document (`p` in an XHTML document) |
| `createElement('DiV')` | HTML document: XHTML, `div`. `application/xhtml+xml` document: XHTML, `DiV`, `HTMLUnknownElement`. Any other XML document (`image/svg+xml` too): null namespace, `DiV`, `[object Element]` |
| type selectors and `getElementsByTagName` in an HTML document | lower-cased against XHTML-namespace elements, exact against every other: `clipPath` 1, `clippath` 0, `DIV` 2, `MI` 0 |
| an attribute of a non-HTML element | case kept (`viewBox`), matched exactly: `getAttribute('viewbox')` null, `[viewbox]` matches nothing |
| `xlink:href` (parsed) | `name` `xlink:href`, `localName` `href`, `prefix` `xlink`, the XLink namespace |
| XML document | `<a:k>` is `prefix` `a`, `localName` `k`, `tagName` `a:k`; `xmlns=""` is the null namespace; `getElementsByTagName('k')` matches the qualified name, `querySelectorAll('k')` the local name |
| an XML document's `xmlns`/`xmlns:a` | an attribute in the xmlns namespace (`prefix` `xmlns`, `localName` `a`) on the element that wrote it, in source order among the others, serialized there |
| an XML element adopted into the page | still null-namespace `Kid`; serialized `<Kid></Kid>` |
| `XMLSerializer`, `innerHTML`/`outerHTML` in an XML document | `xmlns` written where the namespace changes; an empty non-HTML element `<b/>`, an HTML void `<br />`, an empty HTML non-void `<p></p>`; text escapes `& < >`, attributes `& < > "` |

### 22.1 The design, in the order it happens

1. **The arena's `Element` is `{ ns, prefix, name, attrs }`.** `ns` is an
   enum — `Html`, `Svg`, `MathMl`, `Null`, `Other(uri)` — so the three
   namespaces every page has cost no allocation and compare as a tag;
   `prefix` is `None` almost always. `name` is the local name, exactly.
2. **Whoever makes an element decides its case, once.** The HTML parser
   lower-cases HTML names and adjusts SVG's (`foreignObject`); html5ever has
   always done both, and `dom/parse.rs` now keeps what it is given, with the
   namespace. The XML parser keeps everything. `createElement` lower-cases on
   an HTML document and nowhere else, and takes its namespace from the
   document (XHTML for an HTML or `application/xhtml+xml` document, else
   null). `createElementNS` validates the qualified name (Firefox's
   `InvalidCharacterError` and `NamespaceError`) and stores it as given.
   Cloning, importing and adopting copy the three facts.
3. **Everything else is a query over those facts.**
   - *Foreign content* (`css::foreign`) is `ns != Html`. The ancestor walk and
     `css/foreign_name.rs` with its table are deleted; the views print
     `name`.
   - *`tagName`/`nodeName`* is `prefix:name`, upper-cased iff the namespace
     is XHTML and the element's document is an HTML document.
   - *The interface* is chosen by namespace then name: XHTML → the
     `HTML…Element` of the name (`HTMLUnknownElement` for a name that is not
     an HTML element's, case included); SVG → `SVGElement`; MathML →
     `MathMLElement`; anything else → `Element`.
   - *A name in a selector or `getElementsByTagName`* is compared lower-cased
     with an XHTML-namespace element and exactly with any other element. A
     type selector keeps both spellings (`Simple::Type(lower, written)`), and
     the cascade's rule index files it under the lower-cased one.
     `getElementsByTagName` compares the qualified name (`a:k`) and
     `getElementsByTagNameNS` the namespace and local name, each one walk in
     `dom/lookup.rs` — neither is a selector, so a name no selector could spell
     (`a:k`, `x.y`) is found. `getElementById` and `getElementsByClassName`
     are walks there too (`bl-6daa`; they were `querySelector('#' + id)` and
     `'.' + classes`, so `getElementById('x.y')` missed and
     `getElementsByClassName('a:b')` threw): an exact `id` (an empty one is no
     ID), and every token in the element's classes (`Element::classes`, what a
     class selector matches too). The Rust side's one `element_by_id` (form
     owners, `:target`, `aria-labelledby`) is the same walk from the
     document. Probe `js/tests/lookup/`. `getElementsByName` is one more
     walk (`Document::by_name`, `bl-8946`): HTML elements whose `name` is the
     argument exactly, `""` finding none (Firefox 153.0esr, probe
     `js/tests/byname/`). It was `querySelectorAll('[name="' + name + '"]')`,
     so `a"b` threw, `x\y` missed, and an SVG element or a `name=""` was
     found. Each lookup — `getElementById`,
     `getElementsByTagName(NS)`, `getElementsByClassName`, `getElementsByName`,
     `querySelector(All)`, `matches` and its aliases `webkitMatchesSelector` and
     `mozMatchesSelector` (each its own function, `bl-a8c9`, probe
     `js/tests/webkitmatch/`), `closest` — first takes WebIDL's
     argument count through one check, `elem2.js`'s `argc` (`__frot_argc`):
     too few throw `TypeError: Document.getElementById: At least 1 argument
     required, but only 0 passed`, the interface named as Firefox names it; an
     explicit `undefined` is the string `"undefined"` (`bl-e7f7`, probe
     `js/tests/argc/`; until then a missing argument was looked up as
     `"undefined"`, and a selector member threw the engine's conversion
     error).
4. **Attributes follow the same rule.** `Attr` is `{ ns, name, value }` with
   `name` the qualified name as made; `localName` and `prefix` are the two
   sides of its colon when it has a namespace, and the whole name when it has
   none. `setAttribute`/`getAttribute` lower-case the name they are given
   only on an XHTML-namespace element of an HTML document (`fold`, in
   `elem2.js`, the one place). An attribute is found by its qualified name;
   the `…AttributeNS` methods find it by namespace and local name and then
   use the name it has. An attribute selector keeps both spellings, as a
   type selector does. Rust that means "the link" or "the language" asks
   for it: `Element::href` is `href`, else an `xlink:href` that has a
   namespace; `:lang()` reads `lang`, else a namespaced `xml:lang`.
5. **A fragment is parsed in its context element's namespace**
   (`bl-8d7b`): `innerHTML`, `outerHTML`, `insertAdjacentHTML`,
   `setHTMLUnsafe`, a shadow root's `innerHTML` and
   `createContextualFragment` hand the arena the context element itself,
   and `dom/mutate.rs` builds the parser's context from its stored
   namespace and name — so `svgG.innerHTML = '<lineargradient/>'` is an SVG
   `linearGradient`, a `<foreignObject>` or SVG `<title>` context parses
   HTML, and an element of any namespace but SVG or MathML is taken as
   HTML (measured: Firefox does not parse null-namespace content as
   foreign). None, a fragment, a document or an HTML `<html>` is a `<body>`.
6. **Serialization reads the document kind.** An HTML document writes the
   stored names with the HTML rules it has (no `xmlns` is added), save that
   an attribute of the XML, XMLNS or XLink namespace is named by its
   namespace, as HTML's serializer says: `q:href` in XLink is written
   `xlink:href` (`bl-0bce`). An XML document —
   and `XMLSerializer` on any node — writes XML: each element's and
   attribute's prefix chosen, and declared where it is not in scope, by
   Gecko's rule (`nsXMLContentSerializer::ConfirmPrefix`, `bl-e664`) — a
   prefix bound to the namespace in scope is used (the name's own first; an
   unprefixed `k` under `xmlns:p` is written `p:k`), a prefix bound to another
   namespace, or a default the element itself redeclares, gives way to an
   invented `a0`, `a1`…, an attribute in a namespace always gets a prefix,
   and a default declaration on a null-namespace element is dropped — `<b/>` for an
   empty element outside the XHTML namespace, `<br />` for an HTML void
   element. `innerHTML` assigned in an XML document is parsed as XML.
   All of it is `xmlser.js`: `markup.js`'s getters and its `innerHTML`
   setter ask the document kind first (`__frot_html_doc`).

Rust code that matches an element by name (`el.name == "div"`, about 350
sites) is untouched and stays right for HTML elements, whose names are still
lower-case. The eleven literals that name an SVG element in lower case
(`"foreignobject"`, `"clippath"`, `"lineargradient"`… in `tags.rs`,
`dom/conceal.rs`, `dom/pseudo.rs`, `css/lang.rs`, `ax/role/svg.rs`) are
respelled as SVG spells them.

**The views.** `--out dom` and `--out bboxes` print the stored name. For a
parsed page nothing changes — the parser's names are what `bl-84d5` already
printed. Only script-made elements differ, toward Firefox: one made by
`createElementNS(svgNS, 'clipPath')` prints `clipPath` wherever it is, and
an HTML `foreignobject` a script puts under `<svg>` stays lower-case;
markup a script parses into an SVG element is SVG (`linearGradient`,
`viewBox`; it was HTML and lower-case until `bl-8d7b`). No field is added;
the namespace itself is not printed.

Attribute names are printed as stored too, and here a parsed page does
change, toward Firefox: an SVG element's `viewBox` was `viewbox`, and its
`xlink:href` and `xml:lang` were `href` and `lang` (the old flattening,
under which `<a href=x xlink:href=y>` held two attributes named `href`).
`xmlns` stays `xmlns`: html5ever gives it an empty prefix, which is no
prefix (`bl-ee1a`; it printed `:xmlns` from `bl-a584` until then). The
`links` view and the accessibility tree read the same targets as
before.

**The namespace lookups** (`bl-67f4`). `lookupNamespaceURI`,
`lookupPrefix` and `isDefaultNamespace` read declarations, as Gecko does,
not the element's own namespace — measured: a parsed `<clipPath>` in an
`<svg>` with no `xmlns` attribute answers `lookupNamespaceURI(null)` null,
and `lookupPrefix(svgNS)` null. They start from the node's element (itself,
a document's root, an Attr's owner, a text or comment node's parent; a
doctype or fragment has none, and answers null even for `xml`) and take the
first attribute in the xmlns namespace on it or up its ancestors whose local
name is the prefix (`xmlns` for the default) — or, for `lookupPrefix`,
whose value is the namespace, answering null when that is the default
declaration. `xml` and `xmlns` answer their fixed namespaces when there is
an element. A declaration of `""` answers `""`. So the facts are the
attributes, and nothing is stored for the lookups. `createAttributeNS`
validates as `setAttributeNS` does — an attribute's local name may be
anything without a space, `/`, `=` or `>` (`-a`, `a:1`, `1a` pass; an
element's may not) — and makes an Attr no element carries;
`setAttributeNodeNS` is DOM's "set an attribute" (`InUseAttributeError` for
another element's Attr; the one it replaces is returned, loose).
`setAttributeNode` is the same "set an attribute" — it matches by namespace
and local name and folds nothing, so `setAttributeNode(createAttributeNS(null,
'Foo'))` on an HTML `div` stores `Foo`, which `getAttribute('Foo')` (folded to
`foo`) then misses, as in Firefox (`bl-f843`). `createAttribute` names its
Attr as given, lower-cased in an HTML document, under the attribute-name rule
`createAttributeNS` applies to a local name; `setAttribute` and
`toggleAttribute` refuse a name by the same rule, checked once in `doc.js`
(`__frot_attr_name`), with Firefox's `InvalidCharacterError` naming the method
(`Element.setAttribute: Invalid attribute name`, after both arguments are
strings; probe keys `setNames`, `togNames`, `setMsg`, `bl-0730`). The error
is a `DOMException` (§23, key `errShape`). `getAttributeNode` folds as
`getAttribute` does; `removeAttributeNode` takes only an Attr the element
carries (`NotFoundError`) and returns it, loose.
An Attr handle is made once per attribute and lives until the attribute is
removed, by any path: `attr.js` wraps `__frot_remove_attr` (the innermost of
its seams) to turn the handle loose first, keeping the name, namespace and
value it had, and to forget it, so the same name added again is a new Attr —
as in Firefox (`bl-48a9`, probe key `rmPaths`). A removal the arena makes on
its own, with no script asking, is not seen; none is known.

### 22.2 The build, in four steps

Steps 1 and 2 landed as `bl-5f05`; 3 and 4 as their own balls, in this order:

1. **The stored facts** (`bl-a37c`): `ns`/`prefix` on `Element`, both
   parsers keeping names, `foreign` as a query, `foreign_name.rs` deleted;
   `namespaceURI`, `prefix`, `localName`, `tagName`; `createElementNS` and
   `createElement` by document kind; the interface by namespace; type
   selectors by the rule in 22.1 step 3 (they would otherwise stop matching
   `clipPath` the moment its name is stored as spelled).
2. **Matching by tag name** (`bl-50d4`): `getElementsByTagName` by
   qualified name and `getElementsByTagNameNS`.
3. **Attributes** (`bl-a584`): case kept and `ns` on `Attr`; `getAttributeNS`,
   `setAttributeNS`, `hasAttributeNS`, `removeAttributeNS`; `Attr`'s
   `namespaceURI`/`prefix`/`localName`; attribute selectors.
4. **XML serialization** (`bl-6c03`): `innerHTML`/`outerHTML` in an XML document, both
   directions, and `XMLSerializer`.

### 22.3 What this does not solve (declared residuals)

- **SVG has one interface.** Firefox gives each SVG element its own
  (`SVGSVGElement`, `SVGClipPathElement`, `SVGAElement`… — about seventy);
  frot answers `SVGElement` for all of them. So `svgNames` still reads
  `[object SVGElement]` for a parsed `<svg>` root. `MathMLElement` exists
  and has no members of its own.
- **An XHTML-namespace element of an XML document is matched as in an HTML
  one** — a selector's name lower-cased. The arena does not know what kind
  of document a node is in; the wrapper does (js.md §17).
- **The XML error document has Firefox's structure, not its words**
  (`bl-6103`; Mark's ruling 2026-12-19). As in Firefox 153.0esr, for every
  XML type and every error: one `parsererror` in Mozilla's parsererror
  namespace with `dir="ltr"`, holding a text node, then an empty
  `sourcetext` element in the same namespace (`docs.js` `xml`). The text is
  `XML Parsing Error: not well-formed` and a `Location:` line with the
  document's URL. Firefox's names expat's cause and position
  (`XML Parsing Error: mismatched tag. Expected: </b>.\nLocation: U\nLine
  Number 1, Column 9:`) and its `sourcetext` holds the source line and a
  caret (`<a><b></a>\n--------^`); xml5ever reports neither cause nor
  position, and a guessed one would be wrong on most inputs, so frot writes
  no cause, line, column or source pointer — declared in probe
  `js/tests/xmlerr/` (keys `text`, `source`, `sourceKids`). A leading
  `<?xml …?>` is not kept in the error document's serialization (Firefox
  keeps it). Until this landed the error document was a lone `parsererror`
  with no `dir` and no `sourcetext`.
- **Some markup Firefox calls not well-formed parses here** (`bl-69c6`;
  Mark's ruling 2026-12-21: leave it — no strict-parser dependency, no
  scanner of frot's own). xml5ever implements XML5, which recovers from
  errors by design and has no strict mode: it reports none of these, with
  `exact_errors` on or off. Measured 2026-12-20 over 54 inputs on Firefox
  153.0esr: frot already rejects, as Firefox does, a duplicate attribute,
  mismatched, case-mismatched or end-only tags, text before or after the
  root, two roots, an unbound prefix, an undefined entity and a bad
  character reference. It accepts 21 kinds Firefox rejects: an unquoted
  value (`<a b=c/>` reads as `b="c/"`), `&` or `<` in an attribute value, a
  bare `&` in text, a bad element or attribute name (`<1a/>`,
  `<a 1b="x"/>`, `<a ="x"/>`), an attribute without a value (`<a b/>`), no
  whitespace between attributes, an unclosed root or child (`<a>`,
  `<a><b>`), `]]>` in text, `--` inside a comment and `--->`, a C0 control
  character, an XML declaration not at the very start, the PI target
  `xml`, `<a/ >`, `xmlns:p=""`, and two attributes with one expanded name
  through two prefixes bound to one URI. Declared in probe
  `js/tests/xmlerr/` (key `shapeDecl`). The `xml-rs` crate (0.8, pure
  Rust, no dependencies) agreed with Firefox on 51 of the 54, and on 53
  together with xml5ever's own errors: the option if this is reopened.
- **Name comparisons in Rust are still namespace-blind.** `el.name == "a"`
  is true of an SVG `<a>`, a `<title>` in an `<svg>`, and a null-namespace
  `a` of an XML document, exactly as before; only the code that already asked
  "is this foreign content?" now gets the stored answer.
- **An attribute's identity is its qualified name.** Firefox's is its
  namespace and local name, so two attributes spelled `x:y` in two
  namespaces are one here: the second `setAttributeNS` sets the first's
  value.
- **A parsed declaration comes before the other attributes.** The XML
  parser keeps each `xmlns`/`xmlns:p` as an attribute in the xmlns
  namespace on the element that wrote it (`dom/xmlparse.rs`, `bl-47e4`), in
  the order written, but first: xml5ever's tokenizer moves every declaration
  to the front of its tag before any sink sees it.
  `<r b="1" xmlns:a="urn:a">` reads back as `<r xmlns:a="urn:a" b="1">`.
- **`innerHTML` in an XML document parses with one namespace in scope**,
  the element's own as the default. A prefix declared on an ancestor is
  not in scope, so markup that uses one is not well-formed here
  (`SyntaxError`) and parses in Firefox. `outerHTML =` and
  `insertAdjacentHTML` there still parse as HTML.
- **`setAttributeNodeNS` with another prefix moves the attribute to the
  end.** An Attr that takes the place of one of the same namespace and local
  name but another qualified name (`q:href` for `xlink:href`) is a removal and
  an append here; Firefox keeps the position. The four mutation seams that
  wrap `__frot_set_attr` would each need a fifth argument for a corner no
  page was seen to reach.
- **A page served as XML is still parsed as HTML.** Only a second document
  (js.md §17) is ever an XML document.

## 23. DOM errors (`bl-7658`, 2026-12-18)

**The invariant.** Every DOM error frot throws or rejects with is a real
`DOMException`, made in one place: `__frot_domerror(name, message)` in
`brand.js`. Firefox 153.0esr's are (measured, identity.md §3.19 rig, probe
`js/tests/domex/`): `setAttribute('')` throws an object whose `code` is 5,
that is `instanceof DOMException` and `instanceof Error`, whose tag is
`[object DOMException]` and which owns no enumerable keys. Before this, the
maker returned `new Error(message)` with `name` set: no `code`, not a
DOMException, `[object Error]`.

**What the engine gives.** quickjs-ng has its own `DOMException` class (the
`DOMException` global, with the legacy-code table and the 25 constants, its
prototype under `Error.prototype`, tag `DOMException`). Firefox's `length` is
0, the engine's 2. It gives the global only to a runtime's *first* context:
it adds one when the class is unregistered, and the class belongs to the
runtime. So a frame's realm (§14) had none; `engine/realm.rs` adds it when
it opens one.

### 23.1 The design, in the order it happens

1. **`brand.js` runs first and holds the engine's `DOMException`** in a local,
   setting its `length` to 0. A page that later replaces the global changes
   nothing frot throws.
2. **Every module that throws a DOM error calls `__frot_domerror`**, which
   returns `new DOMException(message, name)`. `code` is the engine's lookup
   of `name` in the legacy table (`NotFoundError` 8, `SyntaxError` 12; a name
   outside it, `DataError` or `NS_ERROR_UNEXPECTED`, is 0, as in Firefox).
   `audionode.js` had its own copy of the old maker; it is gone.
3. **A selector frot cannot parse.** `__frot_query` and `__frot_matches`
   (Rust) used to throw the engine's `SyntaxError` themselves
   (`unsupported selector: <sel>`). They now answer `undefined`, and
   `elem2.js` throws `__frot_domerror('SyntaxError', …)` with Firefox's
   message naming the interface and member the page called:
   `Document.querySelector: '::' is not a valid selector`,
   `Element.closest: '' is not a valid selector`,
   `DocumentFragment.querySelector: …`. So the Rust side makes no DOM error.
   Before it is parsed, a query's text gets CSS's end-of-input recovery
   (`selparse::closed`, `bl-7f00`): a string, `[` or `(` still open where it
   ends is closed there, so `a[b` is `a[b]` and `[x="` is `[x=""]`, as in
   Firefox (probe `js/tests/selrecover/`). A stylesheet's selectors are not
   closed — a sheet's prelude ends at its `{`. `[x=` closes to `[x=]`, which
   is no selector, so it throws as in Firefox (`bl-bf71`). `CSS.supports()`
   gets the same recovery (`bl-a7ec`, §21). A `\` that ends the text is U+FFFD, so `.a\` is the class
   `a\u{fffd}` (`bl-03e4`; escapes in names: css.md "Names and escapes").
4. **Reporting.** rquickjs prints a caught engine `Error` as
   `Error: <message>\n<stack>`, but a DOMException is not of the engine's
   `Error` class, so it printed `Exception generated by quickjs:
   Object(0x…)`, a heap address. `engine/caught.rs` (`caught_text`), used by
   all three evaluation paths (classic, module, inserted script), prints any
   thrown object that carries a string `stack` the way rquickjs prints an
   `Error`. Any other thrown value — an object, a string, a number, a
   symbol — reads as Firefox 153.0esr's error event says it, measured
   (`bl-8802`): `uncaught exception: ` and the value as `String()` gives it
   (`[object Object]`, `x`, `1,2`, `Symbol(s)`, a page's own `toString`), or
   `uncaught exception: unknown (can't convert to string)` when that throws
   (`Object.create(null)`). rquickjs's text for those was `Exception
   generated by quickjs: Object(0x…)` — an address, different every run, so
   two runs of one page printed different envelopes — or `String(Ok("x"))`.
   `events.js`'s `report` takes its words for an exception a listener throws
   from the same function (`__frot_uncaught`); its own `String(e)` threw on a
   value with no string form, so the dispatch broke off and the next
   listener never ran (key `throwingUnconvertible`). The `--js-errors` text of a DOM error is therefore unchanged in
   form: `Error: Element.setAttribute: Invalid attribute name\n    at …`.
   The selector error's message changed (`Error: unsupported selector: ::` →
   `Error: Document.querySelector: '::' is not a valid selector`), and the
   `atob` error, an address before, reads `Error: String contains an invalid
   character\n    at …`: `atob` and `btoa` are the engine's behind a wrapper
   in `window.js` that adds Firefox's argument-count `TypeError` and makes
   the engine's `InvalidCharacterError` Firefox's, by `__frot_domerror`
   (`bl-0f94`; the engine said `The string to be decoded is not correctly
   encoded`).
5. **A tree mutation the arena refuses** answers `[name, message]`
   (`dom/hierarchy.rs`, `Refusal`), and `node.js`'s one `refuse` throws
   `__frot_domerror(name, 'Node.<method>: ' + message)`. Two names: the
   `HierarchyRequestError`s of "ensure pre-insertion validity", and the
   `NotFoundError` of its one precondition on the node a mutation names in
   the parent — `insertBefore`'s reference, `replaceChild`'s old child,
   `removeChild`'s argument must be the parent's child (`Document::not_child`,
   `bl-140d`). Firefox asks it after the parent's kind and the cycle rule and
   before the document rules (measured, keys `notChild*`), so `refusal` asks
   it there; `removeChild` asks it alone (`__frot_removal_refusal`), a
   question like `replaceChild`'s, so the removal itself still goes through
   `__frot_detach`, the seam MutationObserver watches. Until then
   `removeChild` of a non-child detached it from its real parent and a stale
   `insertBefore` reference appended.

### 23.2 What this does not solve (declared residuals)

- **`DOMException.prototype` is the engine's**: none of Gecko's extras
  (`result`, `filename`, `lineNumber`, `columnNumber`, `data`, `stack`), and
  `constructor` before the constants (key `protoKeys`). Its getters keep the
  engine's receiver message (§20.2). A thrown one owns a non-enumerable
  `stack` naming `__frot_domerror` as its top frame.
- **Any thrown object with a string `stack` reads as an `Error`** in the
  `--js-errors` text (`Error: <message>\n<stack>`): that is how a DOMException
  is told from other values. Firefox reports `throw {stack: 's'}` as
  `uncaught exception: [object Object]`.
- **`NS_ERROR_UNEXPECTED`** (`ce.js`, `cereact.js`) is a Gecko XPCOM
  `Exception` in Firefox, not a DOMException; here it is a DOMException of
  that name, code 0.

## 24. WebAssembly, measured — not built (`bl-a734`, 2026-12-19)

> **Since 2026-12-21 it is being built** (`bl-2b33`, §26). This section stays
> as the measurement the ruling was made on; "absent" and "not built" below
> describe the day it was taken.

Mark ruled "measure first" on `bl-2b33` (2026-12-19): eBay's stand-in page
(`challenge.md` §12.4, `needs.md` §3.1) is an Argon2id proof of work that runs
only in WebAssembly, and `WebAssembly` is absent here (§7, §11). This section
is the measurement. **Nothing was added to frot's dependencies or binary, no
budget changed, and no `WebAssembly` object exists.** Everything below was
measured in scratch crates outside the tree, on one 16-thread laptop under a
background load average of about 5, rustc 1.95.0 (frot's pin), frot's own
release profile (`lto = "fat"`, one codegen unit, stripped, `panic = "abort"`),
target `x86_64-unknown-linux-musl`.

**The workload.** `argon2.wasm` as eBay serves it (25,725 bytes, one fetch; it
is byte-identical to `dist/argon2.wasm` of the npm package `argon2-browser`
1.18.0, SHA-256 `0c214988…c901d7`). Parameters from the page: Argon2id, memory
1024 KiB, 2 passes, parallelism 1, 32-byte hash. The page wants 30 answers
and keeps a hash when its first byte is at most `0xDF`, so a full answer set
is about 34 hashes. Each runner hashed the same 34 inputs through the
module's own exports (`malloc`, `argon2_encodedlen`, `argon2_hash_ext`,
`free`) and the first digest matched the native one.

### 24.1 What an interpreter costs the binary

| | static stripped binary | added | crates added |
|---|---|---|---|
| frot, `main` 13f9f28 | 9,520,536 B (9.08 MiB) | — | — |
| the same with `wasmi` 2.0.6 linked and driven (`default-features = false`, `std` + `validate`) | 10,700,184 B (10.20 MiB) | **+1,179,648 B (+1.13 MiB, +12.4%)** | **7**: `wasmi`, `wasmi_core`, `wasmi_ir`, `wasmi_collections`, `wasmparser`, `spin`, `libm` (`bitflags` is already in the tree; `Cargo.lock` also gains `string-interner`, never compiled) |
| scratch binary, no interpreter | 434,736 B | — | — |
| scratch + `wasmi` 2.0.6 | 1,614,384 B | +1,179,648 B | as above, plus `bitflags` |
| scratch + `tinywasm` 0.10.0 (`std` + `parser`) | 1,622,608 B | +1,187,872 B | 6: `tinywasm`, `tinywasm-parser`, `tinywasm-types`, `wasmparser`, `libm`, `bitflags` |
| scratch + `makepad-stitch` 0.1.0 | 729,752 B | +295,016 B | 1 — **but it cannot run this module** (below) |

`wasmi` is pure Rust — no C, no JIT, no build script that compiles anything
— and its source uses `unsafe`. 10.20 MiB is inside VISION's 5–15 MiB.

The alternatives are not credible today. `tinywasm` 0.10.0 is the same size
and five to six times slower (below); its 0.12 beta needs rustc 1.100. `makepad-stitch`
0.1.0, the only release on crates.io, panics while compiling `argon2.wasm`;
its repository head (a875fdb, 2025-11-20) compiles it but exports no way for
a host import to reach linear memory, which this module's import needs, and
a git dependency cannot be published. `wasmtime`'s interpreter was not
measured.

### 24.2 Argon2id under it

34 hashes, five runs each, CPU time (wall is the same; one thread):

| | 34 hashes | per hash | against native |
|---|---|---|---|
| native Rust (`argon2` 0.5, no SIMD) | 46–51 ms | 1.4–1.5 ms | 1× |
| `wasmi` 2.0.6, scratch binary | 758–844 ms (median 776) | 22–25 ms | about 15× |
| `wasmi` 2.0.6, linked into the frot copy | 682–751 ms (median 698) | 20–22 ms | about 14× |
| `tinywasm` 0.10.0 | 4,054–4,819 ms | 119–142 ms | about 85× |

Load and instantiate under `wasmi`: 0.35 ms. The first hash costs about 36 ms
(functions are translated on first call). Linear memory stayed at its initial
256 pages (16 MiB): the module's `emscripten_resize_heap` import was called
**0** times. Its other import, `emscripten_memcpy_big`, was called **209,542
times** (6,163 per hash, 1,024 bytes each) — in the runners a Rust closure;
in a real build each is a call from the interpreter into a page function
(`HEAPU8.copyWithin(dest, src, src + num)`). That many calls of exactly that
function took **44 ms** in frot's engine today (measured with the stock
release binary); the crossing from the interpreter into the engine is on top
and was not measured. So: **about 0.75–0.9 s of CPU for a full answer set**.
Firefox 153 on the same machine fetched the module at 2.7 s and started its
answer POST at 3.1 s, so all its hashing fits in 0.4 s (`bl-2b33`).

### 24.3 The JavaScript surface the loader needs (read, not built)

Read from the page's own scripts as captured 2026-12-18: the Emscripten
loader (15 KB) and the `argon2-browser` library inside the page's bundle.

- `typeof WebAssembly === "object"` — else the loader aborts with `no native
  wasm support detected`.
- `new WebAssembly.Memory({initial: 512, maximum: 32767})` — the library
  constructs it and hands it to the loader. The module imports no memory, so
  the object is never used, but the constructor must work.
- `WebAssembly.instantiate(bytes, {a: {a: fn, b: fn}})` with a `Uint8Array`,
  returning a promise of `{instance, module}`; only `instance.exports` is
  read. The bytes come from `fetch(url).then(r => r.arrayBuffer())`, cross
  origin, which frot has. Because the bytes are supplied,
  `WebAssembly.instantiateStreaming` is never reached.
- `WebAssembly.RuntimeError` — constructed only when the loader aborts.
- `instance.exports`: ten functions called with up to 17 numbers and
  returning a number (`__wasm_call_ctors`, `malloc`, `free`,
  `argon2_encodedlen`, `argon2_hash_ext`, `argon2_error_message`, and four
  the page does not call), a **`Memory`** (`c`) and a **`Table`** (`k`, kept,
  never called at these parameters).
- `Memory.buffer`: an `ArrayBuffer` that **is** the 16 MiB linear memory, not
  a copy — the page writes its inputs through `Uint8Array` views of it and
  reads the hash back through them. `Memory.grow` exists in the loader and
  was not reached; when it is, the old buffer must detach.
- Two imports the module calls back: `a.a` (`memcpy_big`, 209,542 calls per
  answer set) and `a.b` (`resize_heap`, 0 calls).
- Not needed by this page: `WebAssembly.Module`, `Instance`, `compile`,
  `validate`, `instantiateStreaming`, `Table`/`Global`/`Tag` constructors.
- Outside WebAssembly, after the hashes: one JSON `POST` through jQuery's XHR
  (frot has it), then `location.href = <form action>` when the form's method
  is `get` — and `form.submit()` when it is not, which frot never performs
  (`challenge.md` §2).

The hard part is not the list's length. It is the `ArrayBuffer` that aliases
interpreter memory inside QuickJS, with its lifetime and the 64 MiB engine
heap limit (§5) to decide, and 200,000 calls from the interpreter back into
page functions.

### 24.4 The budgets, in numbers

Three things were measured, all CPU, all on this machine:

1. **The page's scripts without any hashing: about 1.4 s.** The four
   external scripts of the stand-in (150 KB jQuery bundle, 15 KB loader, 4 KB
   challenge script, 483 KB Akamai sensor), served from loopback to a frot
   copy with both budgets raised to 60 s, settled after 1.35–1.47 s of
   process CPU. Stock frot stops at `stopped:"budget"` on the same page, as
   it does live (`js:{scripts:12, …, stopped:"budget"}`, 2026-12-19). It is a
   floor: the live page has 12 scripts, 8 of them inline and not captured.
2. **The hashing: 0.75–0.9 s** (§24.2).
3. **Network** was not re-measured. `bl-2b33` recorded 0.7 s for the first
   script alone on a slow uplink and `stopped:"network"` about every other
   run; the round needs four scripts, the module and two POSTs from two
   hosts. Firefox took 3.1 s of wall time to the answer POST.

So answering the stand-in costs **about 2.2–2.4 s of CPU** here before the
listing itself is fetched, against `EXEC_CPU_MS = 1 s` for the whole
invocation. For eBay to pass, each option of `bl-2b33` would have to be:

- **b1, a challenge round gets its own allowance:** CPU at least 2.4 s on
  this machine — 5 s to leave a slower host any margin — and network about
  3 s, for the round only. The page behind it keeps 1 s + 1 s. The worst
  case of an invocation that meets a challenge goes from about 2 s to about
  10 s; a page with no declared challenge is unchanged.
- **b2, raise both for every page:** the two share one allowance, so CPU
  at least 2.4 s plus whatever the listing needs (unmeasured; 1 s today) —
  5 s in practice — and network 3–4 s. Every heavy page on the web may then
  spend 5 s where it spends 1 s now.
- **b3, leave them:** eBay does not pass, with or without WebAssembly. The
  page's own scripts use the whole second before the first hash, and the
  hashing alone would leave 0.1–0.25 s of it.

Both b1 and b2 reverse a standing ruling — VISION's carve-out, *"neither
bound is ever raised to make a gate pass"*, and §13 OQ-5.

**Still unknown after all of it:** whether Akamai's sensor accepts frot's
answers, whether the answer POST sets the cookie that earns the round
(`challenge.md` §12.1), and what the listing page itself needs.

Scratch crates and logs were not kept in the tree; the method above is
enough to repeat it.

## 25. Named properties (`bl-de60`, 2026-12-19)

**The invariant.** `window.someId`, `document.formName` and `form.controlName`
are one thing: a property the host does not have, answered by a question put
to the arena at the moment it is read. Nothing is stored — no table of names,
no cache — so an element inserted, renamed or removed is seen at the next
read, and there is nothing to keep in step.

**Ruling** (Mark, 2026-12-19, option A of the ball): a hand-made exotic
object over the engine's C interface, the unsafe code inside the engine
module. rquickjs's safe class machinery cannot do it: it installs a
`get_property` hook on every exotic class, and quickjs-ng returns that hook's
answer without throwing the "not defined" ReferenceError, so every misspelled
global would read `undefined`. The ruling also approved `rquickjs-sys` as a
direct dependency. It is not needed: `rquickjs::qjs` re-exports the same
bindings (as `engine/realm.rs` already uses), so `Cargo.toml` is unchanged.

**Measured** on Firefox 153.0esr (identity.md §3.19 rig; probes
`js/tests/named/` and `js/tests/namedorder/`, answers kept verbatim):

| host | which elements answer | one match | several |
|---|---|---|---|
| document | `form`, `embed`, `iframe` by `name`; `img` by `name`, and by `id` if it also has a `name`; `object` by `name` or `id` | the element; an iframe's window | `HTMLCollection` |
| form | its listed controls (not an image button) by `id` or `name`; if none, its `img`s by `id` or `name`; a canonical index is the control at that position and never a name | the element | `RadioNodeList` |
| window | first an `iframe` by `name` (its window); else the first element of any kind with that `id`; else whatever the document answers | — | — |

Only HTML elements answer by name; a template's contents and a shadow tree
answer nothing; names compare exactly. Nesting does not hide an `object` or
`embed`. On the window, the page's own properties, `var`s and functions come
first, then `Window.prototype`, then the named property — but only if
`EventTarget.prototype` and `Object.prototype` do not have the name
(`<span id=toString>` leaves `window.toString` the function). A `let` is not
a window property, so `window.lv` is the element while bare `lv` is the
variable. On a document and a form the object's own properties come first,
then the named property, **before** the prototype: `<img name=hasFocus>`
makes `document.hasFocus` the image, `<input name=action>` makes
`form.action` the input. An undeclared name that names nothing still throws
`ReferenceError`, in a frame's window too. Assigning `window.someId = 5`
makes an own property that hides the element until deleted; assigning to a
document's or form's named property does nothing (strict: `TypeError`).

### 25.1 The design, in the order it happens

1. **The engine has one new primitive** (`src/js/engine/named.rs`):
   `__frot_named_object(proto, resolver, writable)` returns an object with
   that prototype which, when asked for a property it does not own, calls
   `resolver.call(object, key)` and treats anything but `undefined` as the
   property's value (configurable, not enumerable, writable as told), and
   refuses to `delete` it. It is a quickjs class with two exotic methods,
   `get_own_property` and `delete_property` — each that one question to the
   resolver — plus the finalizer and GC-mark every class that holds a value
   needs. quickjs asks `get_own_property` per object while walking a
   prototype chain and carries on up the chain on a miss, so the
   ReferenceError at the end of a global lookup survives. The class id is
   the runtime's (`JS_NewClassID` on the runtime, held by `Realms`); the
   method table is an immutable `static`; nothing is module-level mutable
   state. Each object owns one heap cell: its resolver and its flags. The
   primitive is bound in each realm as the realm opens and `dom.js` takes
   it and deletes the global, so a page cannot make one.
2. **The arena answers the question** (`src/dom/lookup.rs`, with the other
   non-selector lookups): `Document::named(host, name, window)` is one walk
   of the host's tree applying the table above — the form's rules when
   `host` is a form, the document's otherwise, with the window's two extra
   steps when `window` is set. One syscall, `__frot_named`.
3. **`dom.js` makes three kinds of host.** `wrap()` makes the wrapper of a
   document or a form a named object instead of a plain one; `window.js`
   makes the window's named properties object one (it already sat between
   `Window.prototype` and `EventTarget.prototype`, inert). One resolver
   serves all three: it ignores a symbol, asks `__frot_named`, and maps the
   ids — none `undefined`, one its wrapper (an `iframe` matched by its `name`
   its `contentWindow`), several a `RadioNodeList` for a form and an
   `HTMLCollection` otherwise.
4. **Who shadows whom is where the object sits, not code.** The window's
   object sits *below* `Window.prototype`, so everything the window owns
   wins, and the global object itself stays an ordinary object — no unsafe
   code touches it. That placement, Firefox's own, is what dissolves the
   misspelled-global problem. A document or form *is* its named object, so
   own properties win and the name is asked before the prototype.
5. **Prototype first, on the window and the document.** The resolver
   answers nothing for a name the object's prototype chain has. On the
   window that is the measured rule. On the document it is a **declared
   difference** (below), taken for cost: every `document.createElement`
   read would otherwise walk the whole tree.
6. **A frame's realm** gets the same three, by the same prelude; the class
   is the runtime's, so one registration serves every realm, and a hook
   called from another realm's code calls the resolver of the realm that
   made the object.

**Unsafe discipline.** All of it is in `engine/named.rs`: 18 `unsafe`
blocks and six `unsafe fn`s (the four hooks quickjs calls — the two exotic
methods, the finalizer, the GC mark — and the two helpers they share), each
with its invariant stated. The FFI used, ten
functions: `JS_GetRuntime`, `JS_NewClassID`, `JS_NewClass`,
`JS_NewObjectProtoClass`, `JS_SetOpaque`, `JS_GetAnyOpaque`,
`JS_AtomToValue`, `JS_DupValue`, `JS_MarkValue`, `JS_FreeValueRT`. Inside a
hook every value is held by an rquickjs handle, so a reference taken is
released on every path, a throw included. A hook returns quickjs's own `-1`
with the exception still pending when the resolver throws, when the heap cap
refuses an allocation, or when the CPU budget's interrupt fires, so the
bounds reach a named lookup like any other code (each pinned in
`engine/named_tests.rs`, with the collector and a refused creation). No raw
pointer leaves the file. A named object's cell (24 bytes) is Rust's
allocation, outside the engine's heap cap: one per form and document.

**The receiver check (§20)** is untouched: it tests the prototype chain,
which a named object has like any other, and the named properties object
is no interface (no global names it), so its final sweep wraps nothing new.

### 25.2 What this does not solve (declared residuals)

- **A document's named property does not shadow a `Document` member.**
  Firefox: `<img name=hasFocus>` makes `document.hasFocus` the image. Here
  it stays the function (key `docOverride`). A form does shadow.
- **Enumeration never lists a named or indexed property.** Firefox lists a
  document's names in `Object.keys` (in its hash table's order) and a form's
  indices; here `Object.keys`, `getOwnPropertyNames` and `for…in` list none
  (`in`, `hasOwnProperty` and `getOwnPropertyDescriptor` do answer). A
  document's named property reports non-enumerable (Firefox: enumerable),
  as does a form's index.
- **`defineProperty` is the ordinary one.** `Object.defineProperty(document,
  'pn', …)` defines an own property that hides the element (Firefox:
  `TypeError`), and on the window's named properties object a definition
  is refused in the engine's words. Strict-mode assignment *to that object
  itself* (`'use strict'; namedProps.x = 1`) does nothing where Firefox
  throws.
- **No past names.** Firefox's form keeps answering a control's old name
  after it is renamed, until the control leaves the form (key `formPast`).
  That is a table of history; not built.
- **Several matches are a new collection per read** (`document.x ===
  document.x` is false), like every collection here (§3).
- **An adopted form** (§14.4) keeps the resolver of the window that made
  it, so it answers from the tree it left.
- **A document made by `new Document()`** and a customized built-in form
  are ordinary objects: no named properties.
- **The prelude reads a form through the page's eyes.** Where frot's own
  JS reads a member of a form (`getAttribute`, `ownerDocument`), a control
  named like that member is what it gets. Firefox's internals do not go
  through the named getter.
- **Cost, on a big page with a hot miss.** §25.3.

### 25.3 Measured (2026-12-19, release build, one machine)

- **The heaviest golden** (`vite_react_tailwind…`, 578 KB of React 19 +
  router + framer): 158.8 ms CPU before, 158.1 ms after (medians of 60
  interleaved runs; the difference is noise). It makes 65 window lookups
  and 5 document or form lookups.
- **Live pages** (ten, among them two documentation sites, an encyclopedia
  article, a news front page, a code host): 46 to 324 window lookups a run,
  0 to 42 document or form lookups. 46 of the window's are the prelude's
  own, at install: assigning a new global asks the prototype chain first.
- **What one lookup costs**, on a synthetic page of 5,100 elements: a
  `document.x` read that the prototype answers, under 1 µs (no walk); a
  window miss (`typeof nothere`), about 40 µs; any property read on a
  form, about 35 µs. So 300 window misses on such a page are 12 ms of the
  1 s budget — and a script that tests a missing global 20,000 times in a
  loop on that page spends 0.8 s there and stops on `"budget"`, where
  before it cost nothing. That is the price of no index; a page that hits
  it reports `stopped: "budget"`, never a wrong answer.
- **Binary size** (static musl, stripped): 9,512,344 bytes before,
  9,536,920 after (+24 KiB).
- **Why the document is prototype-first.** With Firefox's order (names
  before the prototype) the same page's 20,000 `document.createElement`
  reads alone exhausted the budget; prototype-first they cost 15 ms.

## 26. WebAssembly (`bl-2b33`, 2026-12-21)

**Ruled by Mark, 2026-12-21, verbatim:** *"WASM: Build it. It's a requirement,
and the goal of frot is to fully emulate a web-browser. Gotta bite the
bullet."* This reverses the non-goal this document, `VISION.md` and the README
carried ("no WASM"). §24 is the measurement the ruling was made on; this
section is the design. What the ruling approves: `WebAssembly` in frot on the
pure-Rust interpreter `wasmi`, and these documents changing to say so.

**Status: design.** The build order is §26.9; each ball that lands a stage
adds its "as built" note here. The README keeps saying "no WASM" until the
namespace ships (stage 2) — it describes a release, this section a decision.

> **Assumed, not ruled — the budget (b1).** WebAssembly alone does not pass
> eBay's stand-in: the round needs about 2.6 s of CPU against 1 s for the whole
> invocation (§26.8). The coordinator read the ruling as also choosing §24.4's
> option **b1** — *a declared challenge round is metered on its own allowance;
> every other page keeps `EXEC_CPU_MS = 1 s` and `NET_BUDGET_MS = 1 s`
> untouched* — and told the owner so. It is designed in §26.7 and lands as its
> **own ball**, so it can be overruled and reverted alone. Nothing else in this
> section depends on it. Raising the ordinary budget (b2) is not proposed.

### 26.1 What happens, in order

1. A page hands bytes to `WebAssembly.compile`, `instantiate`, `validate` or
   `new WebAssembly.Module`. The prelude copies them out of the page's buffer
   and passes them to Rust. `wasmi` validates them against a fixed feature
   list (§26.5). A module that fails is a `CompileError`; `validate` answers
   `false`.
2. To instantiate, the prelude walks the module's import list, reads each
   import off the page's import object, checks its kind, and gives Rust one
   handle per import: an existing wasm function, memory, table or global, or —
   for a page function — a new **import slot**, a number. The page function
   itself stays in JavaScript, in a table the agent's windows share.
3. Rust instantiates the module in the invocation's one **store** and returns
   a handle for each export. The prelude wraps them: a function export becomes
   a JS function, a memory a `WebAssembly.Memory`, and so on. The same wasm
   object always gets the same JS object.
4. The page calls an exported function. The prelude converts the arguments
   (`ToInt32`, `BigInt` for `i64`, `fround`) and calls Rust, which runs the
   interpreter.
5. When the module calls a page function it imported, the interpreter **stops
   and returns to JavaScript** with the slot number and the arguments. The
   prelude calls the page function and hands the result back; the interpreter
   resumes where it stopped. Rust never calls into JavaScript and never holds
   a JavaScript value (§26.3).
6. The interpreter runs on **fuel**. Every slice of fuel that runs out, Rust
   reads the §5 CPU deadline: time left, refuel and continue; none left, the
   call ends as the page's budget stop (§26.4).
7. The page reads `memory.buffer`: an `ArrayBuffer` that **is** the module's
   linear memory, not a copy (§26.2). When the memory grows, that buffer is
   detached and the next read makes a new one, as the specification says.

### 26.2 Memory: one live buffer, and the unsafe it costs

`Memory.buffer` must alias linear memory: Emscripten's loader keeps
`Uint8Array` views of it and the module's imports copy inside it — 209,542
times per answer set on eBay (§24.2). Copying 16 MiB in and out per call is
not an option, so the bytes are shared.

**The obvious mechanism is unsound and is not used** (found building stage 1,
`bl-8d0b`). `rquickjs::ArrayBuffer::from_source` is a safe constructor that
hands QuickJS a free function which drops the buffer's Rust owner. QuickJS
calls a buffer's free function when the buffer is **detached** and again when
it is **collected**; rquickjs's function drops the owner both times. A buffer
made that way and then detached — which every memory growth requires — is a
double free at the next collection.

So frot builds these buffers itself, with **no free function**, and keeps
their bytes alive by a registry instead (`src/js/engine/realm/alias.rs`,
`Aliases`, owned by the engine beside its realms):

- every buffer that is not detached is listed there with its **backing** — for
  a wasm memory, the memory's base and length as they were when the buffer
  was made, plus a clone of the `Rc` that owns the store;
- an entry leaves the list only by **detaching its buffer**, or when the
  engine itself is dropped, after which no script runs;
- so *not detached ⟹ listed ⟹ the store is alive*.

**`ArrayBuffer.prototype.transfer` would break this**, and is closed in the
same file: in QuickJS, `transfer`, `transferToFixedLength` and
`transferToImmutable` hand a buffer's pointer to a new buffer, or `realloc`
it — neither survivable for bytes QuickJS does not own. At every realm's
birth, before any script can run in it, `Aliases::guard` replaces the three
with native functions that throw `TypeError` for a listed buffer and otherwise
call the method they replaced, which no script can reach any more. A browser
refuses to transfer a WebAssembly memory's buffer too.

The unsafe surface of WebAssembly in frot is exactly three items, each with
its `SAFETY` argument beside it:

1. `Aliases::buffer` — one call to `JS_NewArrayBuffer` over foreign bytes
   (`alias.rs`).
2. `unsafe trait Backing` and its one shipping `unsafe impl`, for a wasm
   memory (`src/js/wasm/view.rs`): the base and length `wasmi` reports are
   valid until the memory grows.
3. `Heap::uncapped` — the `JS_SetMemoryLimit` call that already existed in
   `Realms`, now also used to take wasm's bytes off the heap limit (§26.4).

Two invariants make item 2 true:

- **A memory's bytes move only when it grows, and no script runs between a
  growth and the detach.** Every syscall that lets the interpreter run goes
  through one door (`syscall/wasm.rs`, `Door::enter`), which on the way out
  detaches every listed buffer whose memory no longer has the recorded base
  and length — before control returns to JavaScript.
- **No Rust reference to the bytes is alive while JavaScript runs.** The
  interpreter is stopped (step 5) or finished whenever the page can touch the
  buffer.

The store is per engine — one invocation, one agent, shared by its iframe
windows (§14) — owned by the syscall closures, with no module-level state.
Because Rust holds no JavaScript value (page functions are slots), the store
is plain Rust data and cannot form a cycle with the engine's heap.

`grow(0)` detaches too, and `buffer` returns the same object until a grow
(measured on Firefox 153). `toResizableBuffer`/`toFixedLengthBuffer` are a
declared difference (§26.6).

### 26.3 Imports are stops, not callbacks

The usual embedding lets the interpreter call the host and the host call
JavaScript. Here that would put a JavaScript context and function inside a
`'static` `Send + Sync` closure `wasmi` owns — raw pointers and a second
unsafe surface. Instead every page-function import is the same host function:
it fails with an error that carries its slot number and arguments, and
`wasmi`'s resumable calls (`Func::call_resumable`) turn that failure into a
paused invocation. The call syscall returns "stopped at slot *n* with these
arguments"; the prelude runs the page function and calls the resume syscall
with its result.

Paused invocations form a stack, because a page function may call back into
the module. A stop returns its depth, and resume — or a page function that
threw — names the depth it is answering; everything above it is dropped, so
an exception or a budget stop cannot leave a stale frame on top.

Cost, measured in the spike (`bl-6564`): 34 Argon2id hashes take 1.02–1.09 s
of CPU inside frot this way, against 0.70 s for the bare interpreter (§24.2)
— about 1.4 µs per stop for 209,542 stops — and fuel metering adds 5–8 % of
that. A direct callback would save perhaps 0.2 s per answer set and cost the
unsafe surface above. Not taken.

A module's **start function** would run inside instantiation, where `wasmi`
cannot pause — so it could neither call a page function nor be metered past
one fuel slice. frot removes the case rather than serving it (`bl-8d0b`,
`src/js/wasm/start.rs`): before compiling, the binary's start section is
dropped and its function exported under a private name (`"\0start"`).
Instantiation then runs no code; the prelude calls that export straight after,
through the same call path as every other export, and never shows it to the
page. **One call path; nothing special about starting.** The one module this
refuses that a browser accepts is one that has a start function *and* itself
exports the name `"\0start"` (a duplicate export, `CompileError`).

A page may also call an import **directly**, when a module exports what it
imports. Nothing is running then, so the stop has no interpreter state behind
it: the answer is the page function's result, passed through the function's
declared result types.

### 26.4 Bounds: the same CPU deadline, the same memory cap

- **CPU.** The engine's interrupt (§5) cannot see inside the interpreter, so
  the interpreter is metered with `wasmi` fuel in fixed slices. When a slice
  runs out the call syscall reads the same `Deadline` the interrupt reads. If
  it has passed, the call is abandoned and the syscall answers "budget
  spent"; the prelude then stops in a bare loop, where the engine's own
  interrupt ends the run exactly as it ends any script that outran §5 — the
  same uncatchable stop, the same `stopped: "budget"`, no second mechanism.
  Fuel belongs to the store, not the call, so a thousand short calls reach a
  deadline reading as surely as one long one. A module cannot pass the budget
  by more than one slice (`FUEL_SLICE`), and a module that never calls out is
  stopped exactly like one that does.
- **Memory.** Linear memories and tables are charged to `JS_MEM_LIMIT`
  through `wasmi`'s resource limiter: a memory is created or grown only if
  the store's total stays under the cap, and every byte granted is taken off
  the engine heap's own limit, so *engine heap limit + wasm memory in use =
  64 MiB* at all times. A table slot is charged at 16 bytes. A refused grow answers −1 to the module and
  `RangeError` to `Memory.grow`, as a browser out of address space does.
  eBay's module takes 16 MiB.
- **Stack.** `wasmi` bounds its own value and call stacks; exhausting them is
  a trap (`RuntimeError`). Recursion through page functions is bounded by the
  engine's stack check.
- **Network.** WebAssembly fetches nothing itself. The bytes arrive through
  `fetch`/XHR under §6; `instantiateStreaming` takes a `Response`.

### 26.5 The feature list (what `validate` accepts)

`WebAssembly.validate` answers are a fingerprint, so the list is deliberate:
everything Firefox 153 accepts that `wasmi` 2.0.6 implements is on; the two
things `wasmi` accepts by default that Firefox refuses are off. Measured on
the rig (`identity.md` §3.19) with one probe module per feature.

| feature | Firefox 153 | frot |
|---|---|---|
| MVP, mutable globals, sign extension, saturating float-to-int, multi-value, bulk memory, reference types, tail calls, extended const, multi-memory, memory64 | accepts | accepts |
| fixed-width SIMD, relaxed SIMD | accepts | **refuses** — declared difference. `wasmi` has it behind its `simd` feature, measured at +0.61 MiB of static binary on top of WebAssembly's +1.14 MiB (`bl-8d0b`); that is past the size the owner approved, so it is off until he says otherwise. A page that feature-tests SIMD gets `false` and loads its scalar build |
| exception handling (legacy and `exnref`), GC, typed function references, threads (shared memory, atomics) | accepts | **refuses** — `wasmi` has none; declared difference |
| custom page sizes, wide arithmetic | refuses | refuses (turned off) |

### 26.6 The JavaScript API, and its staging

Firefox 153's namespace, measured: `WebAssembly` is a non-enumerable global,
a plain object tagged `[object WebAssembly]`, owning in this order `compile`,
`instantiate`, `validate`, `compileStreaming`, `instantiateStreaming`
(enumerable functions, `length` 1), `Module`, `Instance`, `Memory`, `Table`,
`Global`, `CompileError`, `LinkError`, `RuntimeError`, `Tag`, `Exception`
(non-enumerable constructors), `JSTag`, `promising`, `Suspending`,
`SuspendError`.

A namespace is published **whole or not at all**: a member that exists
works, and a member that is missing is a whole feature a page's own feature
test reads correctly. So:

- **Published together** (stage 2): the first thirteen — everything up to
  `RuntimeError`. Each interface has Firefox's prototype members, order,
  descriptors and tags (`[object WebAssembly.Memory]`), exported functions
  are named by their function index with no `prototype`, `instance.exports`
  is a frozen null-prototype object, and the error names and the messages a
  page is likely to branch on are Firefox's. Pinned by a test that runs one
  probe in frot and compares with the Firefox capture.
- **Absent until built** (stage 4), declared in that same test: `Tag`,
  `Exception`, `JSTag` — exception handling, which the interpreter lacks, so
  `typeof WebAssembly.Tag === 'undefined'` is the true answer; and
  `promising`, `Suspending`, `SuspendError` — JS Promise Integration, which
  the stop-and-resume design (§26.3) can carry but which no measured page
  needs.
- **Declared differences inside the published thirteen:** the text of
  `CompileError` messages (`wasmi`'s validator words them differently; the
  prefix and error type match); `Memory.prototype.toResizableBuffer` and
  `toFixedLengthBuffer` (absent); a shared `Memory` (`{shared: true}` is a
  `TypeError`: no threads); `Module` objects cannot be cloned or posted.

### 26.7 The challenge round's allowance (b1 — assumed, own ball)

One sentence: **a document that a header or a redirect declared a challenge
(`needs.md` §3, §3.1) runs its scripts on its own allowance —
`CHALLENGE_CPU_MS = 5_000` of CPU and `CHALLENGE_NET_MS = 3_000` of wire time
— and every other document of the invocation shares the ordinary 1 s + 1 s
exactly as today.** The page behind a declared challenge therefore starts
with its full ordinary budget instead of the challenge's leftovers.

- Known before any script runs: the declaration is a response header or the
  resting URL, so no page can talk itself into the larger allowance.
- An *undeclared* page whose script asks to reload (§12.2 of `challenge.md`)
  is an ordinary page until it has run; it and the page behind it share the
  ordinary budget, unchanged.
- Worst case for an invocation that meets a declared challenge: 5 s + 3 s for
  the round, then 1 s + 1 s for the page — about 10 s, against about 2 s
  today. An invocation that meets none is byte-identical and timing-unchanged.
- The numbers are §24.4's: the round costs 2.6 s of CPU on the reference
  machine (§26.8); 5 s leaves a slower host a margin; Firefox took 3.1 s of
  wall time to the answer POST.

This amends `VISION.md`'s carve-out ("neither bound is ever raised to make a
gate pass") and §13 OQ-5.

**As built (`bl-cd37`).** `js::Bounds::challenge()` answers a new, unspent
pair of budgets on the invocation's own clocks; `run::navigate` hands it to
the scripts of a declared challenge document and the invocation's `Bounds`
to every other document. Nothing else moved: no flag, no envelope key.
Pinned in `src/run/roundtrip_guard_tests.rs`: a challenge costing 4.5 s is
answered and the page behind it settles on 0.9 s; that page stops on
`budget` at 1.1 s; a challenge costing 5.1 s is the honest stop; an
undeclared page and the reload it asked for still share one ordinary second.

### 26.8 Measured in the spike (`bl-6564`, 2026-12-21; nothing from it merged)

A throwaway build — `wasmi` 2.0.6, the stop-and-resume imports, the live
buffer, both budgets raised by an environment variable — run against a local
replay of eBay's captured stand-in (its HTML, four scripts and
`argon2.wasm`, served from loopback with a stub for the two POSTs):

- The whole round completes: 30 answers hashed, the answer `POST`ed, the
  page asked for again with the cookie the stub set, the page behind
  delivered. **2.6 s of CPU** in all; the 34 hashes are 1.02–1.09 s of it.
- **Two defects outside WebAssembly stood in the way**, both filed and both
  needed whatever the interpreter: `import()` from a classic script never
  resolved (`bl-675a` — the stand-in loads its Emscripten loader that way),
  and `HTMLFormElement.method` was `undefined` (`bl-7202` — the script reads
  it to choose between navigating and submitting).
- Live, the first run stopped at the `import()` defect and frot then
  re-issued the page without an answer — the sensor script's own `POST` had
  set a cookie, which earns the round (`challenge.md` §12.1) — and was
  answered `403`; the next request from that address was refused at the
  edge. Whether the edge accepts a correct answer from frot was unmeasured
  at this point; §26.13 has what followed.

### 26.9 Build order

1. **The interpreter behind syscalls** — store, compile/validate, instantiate
   with function and memory imports/exports, call and resume, start
   functions, the live buffer, fuel and the memory cap. No `WebAssembly`
   global yet. **Landed, `bl-8d0b`** (§26.11).
2. **Tables, globals, reference values, and the namespace** — the thirteen
   members, published together, Firefox-pinned.
3. ~~Start functions that call page functions~~ — dissolved into stage 1
   (§26.3); `bl-93d5` closed without a change.
4. **`Tag`/`Exception`/`JSTag`, JS Promise Integration.**
5. **The challenge allowance (§26.7)** — independent of 1–4; its own ball.

### 26.10 What this does not solve

- **eBay is not promised.** Measured since (§26.13): a correct answer earns
  the cookie; the edge accepted 10 rounds of 11 from main on 2026-12-24
  (11 of 14 with the earlier spike runs); the listing page's own scripts
  settle inside 1 s on seven loads in ten.
- **Speed.** An interpreter runs this workload at about a fifteenth of
  native speed, and at perhaps a third of Firefox's own. A proof of work
  sized for a compiling browser can outrun any allowance; that is an honest
  budget stop.
- **Modules needing what `wasmi` lacks** — exceptions, GC, threads — fail to
  compile. Languages that compile to WasmGC (Kotlin, Dart, Java) do not run.
- **Compiled code is not charged to the memory cap.** A module's translated
  functions live outside the engine heap; they are bounded by the module's
  byte size, which is bounded by the heap the bytes came from.
- **Nothing is cached**: every invocation compiles again (statelessness).
- **No worker threads**, so a page that hashes in a `Worker` still gets no
  reply (§11).

### 26.11 As built: stage 1 (`bl-8d0b`)

- **Dependency.** `wasmi` 2.0.6 with `std`, `validate`, `memory64`,
  `auto-dispatch`; seven crates enter the tree (wasmi, wasmi_core, wasmi_ir,
  wasmi_collections, wasmparser, spin, libm), none with C. Static musl
  binary, stripped: 9,545,112 → 10,745,240 bytes (**+1.14 MiB**).
  `auto-dispatch` is load-bearing: without it an unoptimised build dispatches
  by tail calls the compiler does not eliminate and a long loop overflows the
  native stack (met in the first test run).
- **Shape.** `src/js/wasm.rs` is the only file that names `wasmi`; the
  syscalls (`src/js/syscall/wasm.rs`, fourteen `__frot_wasm_*` names; twenty-three since stage 2, §26.12) pass
  numbers and bytes. Handles are indices into one list of wasm objects; one
  object has one handle however often it is exported, which is what makes
  `a.exports.mem === b.exports.mem` possible in stage 2.
- **Export order.** `wasmi` keeps exports sorted by name; a page enumerates
  them in declared order, so that order is read from the binary's export
  section at compile time.
- **Limiter.** `wasmi` asks the limiter before it checks a memory's own
  maximum, so the limiter checks the maximum too — otherwise a refused growth
  stays charged.
- **Instantiation failures** are told apart for the prelude: an import that
  does not fit (`LinkError`), a memory or table past the cap (`RangeError`),
  an out-of-bounds data or element segment (`RuntimeError`).
- **Not in stage 1:** the `WebAssembly` global, table and global objects,
  reference values (a reference crosses as a placeholder), trap messages —
  §26.12.

### 26.12 As built: stage 2 (`bl-62f0`)

The `WebAssembly` global: `src/js/prelude/wasm.js` (values, the call loop,
the three error types), `wasmobj.js` (`Memory`, `Table`, `Global`),
`wasmmod.js` (`Module`, `Instance`, the five entry points).

- **Pinned.** `src/js/tests/wasm/probe.js` was run on Firefox 153.0esr and
  its 338 answers kept (`firefox153.json`); `src/js/tests/wasm.rs` runs the
  same probe in frot. 313 agree. The 25 that differ are each written in that
  test with what frot answers instead: the six absent members and the
  namespace key order they change (`Tag`, `Exception`, `JSTag`, `promising`,
  `Suspending`, `SuspendError`); `Memory.prototype.toResizableBuffer` /
  `toFixedLengthBuffer`; seven proposals that do not validate (exceptions,
  exnref, function references, GC, SIMD, relaxed SIMD, threads); a shared
  memory; two `CompileError` texts; `Module`'s own-key order (a JavaScript
  function's `prototype` cannot follow properties defined after it); and
  three engine wordings (`not a constructor`, the read-only message's quote
  marks, an error's own property names).
- **The syscalls are not on the window.** They trust the handles they are
  given, so `wasm.js` takes every `__frot_wasm_*` off the global object as
  it loads and the three files share them in a closure. A page cannot call
  one. (Stage 1 left them reachable; nothing shipped in between.)
- **References.** Rust still holds no JavaScript value: a `funcref` crosses
  as the function's handle, an `externref` as an id the prelude gives the
  value (one id per value, one store entry per id), a null as `null`.
- **Import order.** `wasmi` lists imports by kind; a page reads
  `Module.imports()` and is asked for its import object's members in declared
  order, so that order is read from the binary's import section at compile
  time, as export order already was.
- **Link errors** an import can earn by its type are Firefox's, checked
  before `wasmi` is asked: `imported function 'env.f' signature mismatch`,
  `imported global mutability mismatch`, `imported global type mismatch`,
  `imported Memory with incompatible size`, `imported Table with incompatible
  size`. The two `… with incompatible maximum size` texts are SpiderMonkey's
  message for that case, not measured here.
- **When the asynchronous entry points settle.** Measured: `micro, timer,
  compile, wasm` — a `compile()` settles after a zero timer set in the same
  turn, an `instantiate()` begun before it settles after it. frot reproduces
  the order with two and three task hops.
- **`Response` and `Headers` init.** `new Response(body, {status, statusText,
  headers})` was ignoring its second argument, and `Headers` took only a list
  of pairs; `instantiateStreaming` reads both, so both now honour them. What
  Firefox refuses there (a status out of range, a forbidden header name) is
  not measured: `bl-a2ec`.
- **The transfer guard's message** is Firefox's: `cannot transfer
  WebAssembly/asm.js ArrayBuffer`.

### 26.13 Measured live (`bl-c7ad`, 2026-12-21, the reference egress)

`frot https://www.ebay.com/itm/<id> --out text`, main at stage 2 with the
challenge allowance (§26.7) and the byte-exact ClientHello (`bl-b225`):

- **Without `--js`:** `status:"needs"`, `needs:["js"]`,
  `challenge:{"declared":"location","rounds":0,"passed":false}`, `http.status`
  200, `url.final` the `/splashui/challenge?…ru=…` stand-in.
- **With `--js`, one run:** `status:"ok"`, `http.status` 200, `server:
  ebay-proxy-server`, `challenge:{"declared":"location","rounds":1,"passed":true}`,
  `js:{"scripts":33,"errors":5,"settled":false,"stopped":"budget"}`, and
  `out` is 11,211 characters of the listing — title, price, condition,
  quantity. 4.1 s of CPU, 10.0 s of wall time.
- The wire, in order: the item URL answers 307 to the stand-in; its four
  scripts and `argon2.wasm` load; `POST /splashui/challengesvc/answer`
  answers 200 and sets six cookies; the CDN's sensor script `POST`s and is
  answered 200; the item URL, asked for again as a same-origin navigation,
  answers 200 with the listing.
- **Earlier the same day:** two complete rounds from the throwaway spike
  build (same ClientHello, same request headers, budgets raised to 30 s) had
  the proof accepted and the re-issued request refused with `403` (`server:
  AkamaiGHost`); after each refusal the address was refused outright for
  about three quarters of an hour.
- The fuel slice (§26.4) was timed: 2.7 ms for the tightest loop, release
  build — the most a module can overrun its CPU budget by.

#### The rate (`bl-a135`, 2026-12-24, the reference egress)

Unmodified main (`25113d3`, release build), one public item URL, `--js
--js-errors --out text` (`--js-errors` only adds `js.messages`; it changes
no request), one invocation every 15 minutes, 60 minutes after a refusal.
Run 11 was `--out dom`, an hour after run 10, to read the page's scripts.
CPU is user + system seconds; every run's `challenge` was
`{"declared":"location","rounds":1,"passed":true}`.

| run | UTC | status | `http.status` | `js` (scripts / errors / end) | CPU s | wall s |
|----:|------|--------|-----:|------------------|-----:|-----:|
| 1 | 14:26 | ok | 200 | 34 / 4 / settled | 3.58 | 5.86 |
| 2 | 14:41 | ok | 200 | 33 / 4 / settled | 3.30 | 5.94 |
| 3 | 14:56 | ok | 200 | 33 / 4 / settled | 3.17 | 5.47 |
| 4 | 15:11 | ok | 200 | 33 / 4 / settled | 3.44 | 5.65 |
| 5 | 15:26 | ok | 200 | 34 / 4 / settled | 3.50 | 6.03 |
| 6 | 15:41 | ok | 200 | 34 / 4 / settled | 3.50 | 5.79 |
| 7 | 15:56 | ok | 200 | 32 / 2 / budget | 3.54 | 5.78 |
| 8 | 16:11 | ok | 200 | 33 / 3 / budget | 3.59 | 5.68 |
| 9 | 16:26 | ok | 200 | 33 / 4 / settled | 2.91 | 5.73 |
| 10 | 16:41 | error `http.403` | 403 | — | 4.97 | 6.37 |
| 11 | 17:43 | ok | 200 | 33 / 3 / budget | 3.60 | 5.94 |

- **10 ok, 1 refused, 0 other, in 11.** With the 2026-12-21 runs, 11 of
  14 complete rounds.
- **What the refused round showed:** `status:"error"`,
  `error.kind:"http.403"`, `server: AkamaiGHost`, `url.final` the item URL —
  the refusal was the answer to the re-issued request, after the proof was
  accepted. `challenge.passed` is `true` on it: `passed` means the last
  answer declared no challenge, and a bare 403 declares none — true to the
  definition, but it reads as success beside an error. It spent 1.4 s
  more CPU than the costliest pass (4.97 s against 2.91–3.60 s); wall time
  was within 0.4 s of the passes. Not observable with frot's flags:
  cookies set, request headers, the challenge page's own script errors,
  how that CPU split between the proof of work and the sensor. The next
  run, an hour later, passed. No cause is claimed.
- **The listing page now usually settles:** 7 of 10 passes settled inside
  the ordinary 1 s with 4 errors; 3 stopped on `budget` (2–3 errors
  counted, the rest not reached). The 2026-12-21 run's `budget` stop with 5
  errors was one draw of this, not the rule. The text is the same either
  way (server-rendered; 11.4–11.7 k characters).
- **The four errors** (`js.messages` holds three; the fourth is counted
  only):
  1. `cannot read property 'length' of undefined` in eBay's global
     header, `buildCategoryOptions`: it reads `select.options.length`.
     **A frot gap** — `HTMLSelectElement.options`, `selectedIndex`,
     `length`, `add()`, `item()`, `option.text`/`index`/`label`, `Option`
     and `HTMLOptionsCollection` are all absent (checked on a file://
     page). Every pass. `bl-425a` — built 2026-12-24, §28.
  2. A different message each load — `uncaught exception: null` (6),
     an empty `Error:` (1), `Error: out of memory` (1), `Error: invalid
     assignment left-hand side` (1, naming the CDN's per-load sensor
     script on an obfuscated `www.ebay.com` path), absent (1). Not
     established as a frot gap; only the one message names its script.
     `bl-07e0`.
  3. `EbayCriticalHydrationError: ABOUT_THIS_ITEM, BUY_BOX, …` — the
     page's own inline check: at `load` it lists every
     `[data-ebay-critical-module]` that did not dispatch
     `critical-module-hydrated`, which each Marko component of the
     `item_evo` module graph does in `onMount`. None did. frot runs a
     module graph before `load` in the right order (checked on a file://
     page), so the cause is upstream of the check.
  4. Counted, no message. frot reported a module script's top-level
     exception that way — no `js.messages` entry, no window `error`
     event, `onerror` not called (checked on a file:// page; Firefox
     reports it) — which would also explain 3, but it could not be seen
     until it was reported. Fixed 2026-12-24 (`bl-f92e`, §10): it is now
     a `throw` with its message and stack, and the window hears it.

### 26.14 Would compiling WebAssembly make the round cheaper? (`bl-6d84`, 2026-12-24)

The owner asked whether WebAssembly could be compiled to machine code
instead of interpreted, since frot is meant to be efficient. This is the
measurement. **Nothing in frot changed: no dependency, no budget, no code.**
Method as §24: scratch crates outside the tree, the same 16-thread laptop,
rustc 1.95.0 (frot's pin), frot's release profile, target
`x86_64-unknown-linux-musl`, static and stripped; the same `argon2.wasm`
(SHA-256 `0c214988…c901d7`, 25,725 bytes), the same 34 Argon2id hashes
through the module's own exports, five runs each; every runner's first
digest matched native's.

**The candidate.** `wasmtime` is the compiling engine for Rust. Its newest
release, 52.0.1, needs rustc 1.98; 49 needs 1.96; **48.0.5 is the newest
that builds on frot's pin**, so that is what was measured, with
`default-features = false` and only `runtime` plus one compiler: Cranelift
(the optimising one) or Winch (the fast baseline one). Winch failed at
`Engine::new` (*unknown shared setting "enable_licm"*) until the lockfile
held `cranelift-codegen-meta` and `cranelift-codegen-shared` at 0.135.5:
by default cargo resolves them to 0.135.12, a patch skew wasmtime's own
manifest allows.

#### What it costs the binary

| | static stripped binary | added over the empty runner | crates new to frot's tree |
|---|---|---|---|
| empty runner | 434,736 B | — | — |
| `wasmi` 2.0.6 (what frot ships) | 1,622,576 B | +1,187,840 B (1.13 MiB) | 0 (already in) |
| `wasmtime` 48.0.5, Cranelift | 9,851,656 B | **+9,416,920 B (8.98 MiB)** | **55** |
| `wasmtime` 48.0.5, Winch | 9,413,384 B | **+8,978,648 B (8.56 MiB)** | **57** — Winch still pulls in `cranelift-codegen` |
| Cranelift + `async` (needed for stops, below) | 9,868,040 B | +16,384 B over Cranelift, a lower bound (nothing in the runner used it) | +1 (`wasmtime-internal-fiber`) |

Inferred, not built: frot with Cranelift in place of `wasmi` would be about
10,745,240 − 1,187,840 + 9,416,920 ≈ **18.1 MiB** (Winch ≈ 17.7 MiB), against
10.2 MiB today and VISION's 5–15 MiB. Crates frot already has would shave
some of that; not enough to matter.

- **C code.** Yes. `wasmtime`'s build script compiles
  `src/runtime/vm/helpers.c` with `cc` whenever `runtime` is on, on Unix.
  Twenty-one crates in the Winch tree have build scripts (Cranelift's
  generate Rust from its ISLE rule language; `wasmtime`'s is the C one).
- **Executable memory.** Compiled code is written to fresh pages and then
  made executable. A host that refuses that (SELinux `execmem` denial, PaX
  `MPROTECT`, some locked-down containers) cannot run it.
- **Process-wide signal handlers.** By default `wasmtime` installs handlers
  for `SIGSEGV`, `SIGBUS`, `SIGILL` and `SIGFPE` and turns faults in compiled
  code into traps; each linear memory reserves 4 GiB of address space plus a
  32 MiB guard so bounds checks can be faults. Cranelift can be told not to
  (`signals_based_traps(false)`, slower code); **Winch cannot**. Signal
  handlers are process-global state, which frot's statelessness rule
  (AGENTS.md) forbids without a ruling.
- **Unsafe.** `wasmi`'s is an interpreter's; `wasmtime`'s includes the code
  generator and the trap machinery, and the code it generates is trusted.
- **Build time.** A clean release build of the scratch runner: `wasmi` 22 s,
  Cranelift or Winch about 2 min.

#### What it buys on the proof

34 hashes, wall time of the hashing loop (CPU is the same; one thread):

| | compile `argon2.wasm` | 34 hashes | with fuel | with epoch interruption |
|---|---|---|---|---|
| native Rust | — | 41–71 ms (median 41) | — | — |
| `wasmi` 2.0.6 | 0.33–0.40 ms (lazy; the first hash pays ~35 ms of translation) | 659–677 ms (median 665) | 709–862 ms (median 719), frot's feature set | — |
| Cranelift | 34–36 ms | **78–82 ms** (one outlier of 192) | 141–144 ms | 119–123 ms |
| Winch | 7.7–7.9 ms | **161–171 ms** | 244–251 ms | 175–190 ms |

Cranelift runs the proof at about 8.5× `wasmi`'s speed and close to native;
Winch at about 4×. Metering costs a compiler more than it costs `wasmi`
(+7 %): fuel adds 82 % to Cranelift's time and 53 % to Winch's; epoch
interruption, the cheaper of the two, adds 53 % and 10 %.

**Against what frot relies on (§26.2–§26.4):**

- **A CPU deadline — available.** Both compilers support fuel and epochs.
  An epoch callback can read the `Deadline` and either continue or trap,
  which is the §26.4 shape. Fuel can only trap when it runs out, unless the
  call is `async`.
- **A live memory view — available, and simpler.** `Memory::data_ptr` and
  `data_size`; with the default reservation a memory's base never moves on
  growth. A resource limiter exists, as in `wasmi`.
- **Imports as stops — not available.** `wasmtime` has no resumable call
  (`wasmi`'s `call_resumable`, §26.3). An import can only be a host function
  that runs to completion, so a page-function import would either call
  QuickJS from inside the compiled call — the unsafe surface §26.3 declined —
  or run every call on its own fiber stack (`async`), which is more
  stack-switching code and more `unsafe` than frot has anywhere.

#### Where the round's CPU goes

The captured stand-in (its HTML, four scripts and `argon2.wasm`) was
replayed from loopback as in §26.8, with a stub for the two `POST`s and a
script-free page behind it, so **all** the CPU is the round; no live request
was made. Stock `main` passes it (`challenge.rounds:1, passed:true`) in
**2.67–2.91 s of CPU** (user + system, median 2.76) across eight runs —
three of a stock release build, five of the instrumented copy below. To split it, a scratch
copy of frot was built with timers at the script-evaluation sites, the wasm
door (§26.2) and the call/resume syscalls (`perf` is not permitted on the
machine). Compile time was taken by a second, compile-only pass over every
source (`JS_EVAL_FLAG_COMPILE_ONLY`), in separate runs so it does not
inflate the others. That pass runs cold, before the real one, so its
figures are upper bounds: the jQuery bundle took 26–39 ms to compile alone
and 14–24 ms to compile *and* run afterwards. Each round hashed 31–37 times (resumes ÷ 6,163).

| where | CPU, median (range) | share |
|---|---|---|
| **WebAssembly inside `wasmi`** (fuel on, resumable calls) | 0.82 s (0.81–0.86) — 24.5 ms a hash, against 19.5 in the bare runner | **30 %** |
| **Crossings**: each of ~209,000 import stops — out of `wasmi`, into the prelude, the page's `copyWithin`, back | 0.43 s: 0.40 s on the JavaScript side (1.9 µs a stop; the page function itself is ~0.04 s of it, §24.2) and 0.03 s of Rust glue | **15 %** |
| **JavaScript outside WebAssembly** | ~1.5 s | **55 %** |
| — the Akamai sensor's top-level run | ~0.65 s (its eval is 0.69–0.70 s, compile ~0.04 s of that) | |
| — timer and event callbacks frot dispatches | ~0.26 s (12 calls of 9–31 ms) | |
| — frot's own prelude, 741 KB, evaluated three times | ~0.16–0.22 s, of which compiling it is at most ~0.15 s | |
| — compiling the page's scripts | at most ~0.07 s (jQuery bundle 26–39 ms, sensor 37–52 ms) | |
| — the rest (promise jobs, the code between the ~330 calls into the module, small scripts) | ~0.24 s | |
| HTML, network, process | ~0.01 s (the same replay without `--js`) | |

No WebAssembly ran inside a script's top-level evaluation (0.1 ms of door
time was), so the rows do not overlap.

#### The answer

**A compiler would save at most about 0.65 s of the round's 2.76 s — about
a quarter.** Cranelift with epoch interruption would turn the 0.82 s of
interpretation into ~0.16 s (0.12 s of running plus 0.04 s compiling);
Winch into ~0.19 s. The crossings stay: the import is a page function and
runs in QuickJS whichever engine calls it; a direct callback in place of
stops might save ~0.2 s more (§26.3), at the unsafe cost already declined.
**The round would still need about 2.1 s of CPU** — twice the ordinary
budget, so the challenge allowance (§26.7) stays.

The price is about **8 MiB more binary (≈ 18 MiB, past VISION's ceiling),
55 more crates, a C file, executable memory and process-wide signal
handlers**, a `wasmtime` pinned four major versions behind its newest (frot's
compiler pin), and redesigning
§26.3's stops around `async` fibers.

**The JavaScript side is the larger cost**: ~1.5 s against 0.82 s of
WebAssembly. Its single biggest item is the Akamai sensor running in an
interpreter (~0.65 s). The cheapest saving found is frot's own: its
741 KB prelude is parsed afresh three times per round (at most ~0.15 s
of compiling) — QuickJS can load precompiled bytecode — but that is a
separate question, not measured here. (Measured and built: §27.)

Not measured: the same split on the live listing page (§26.13: 4.1 s of
CPU in all); `wasmtime`'s Pulley interpreter; `wasmtime` linked into frot
itself (the 18 MiB is arithmetic).

## 27. The prelude as bytecode (`bl-e671`, 2026-12-24)

§26.14 found frot's own 741 KB prelude parsed from source for every
document `--js` opens — the top window and each frame's — three times in an
eBay challenge round. The owner approved measuring, and building if it was a
clear win, loading it as precompiled QuickJS bytecode instead. **Built.**

### 27.1 What happens, in order

1. **At build time**, `build.rs` includes `src/js/prelude.rs` (the one list
   of prelude files and their order), compiles the concatenated source with
   QuickJS *without running it* (`JS_Eval` with `JS_EVAL_FLAG_COMPILE_ONLY`),
   and writes the compiled function out with `JS_WriteObject` to
   `$OUT_DIR/prelude.bc`. The flags are the ones the source path used:
   strict global code, the file name `eval_script` (rquickjs's default), no
   backtrace barrier. Source text and debug information are kept.
2. **The binary embeds those bytes** (`include_bytes!`,
   `src/js/engine/bytecode.rs`). The source string is no longer in the binary.
3. **Each document**, top window (`Engine::eval_prelude`, host setup as
   before: outside the page bounds, microtasks drained after) or frame
   (`Realms::eval_prelude`, charged to the page as before, §14), reads the
   bytes back with `JS_ReadObject` in that realm and runs them with
   `JS_EvalFunction` — the call the source path made internally after parsing.

**Trusted input.** QuickJS does not verify bytecode; malformed bytes are
memory unsafety, not an error (quickjs.h: *"only enable JS_READ_OBJ_BYTECODE
on input from a trusted source"*). So the loader takes no bytes at all: its
one input is the binary's own constant. The bytecode is written by the same
engine that reads it — `build.rs` depends on `rquickjs` with the same version
and features as the crate, and `Cargo.lock` has one entry for both — and a
format-version skew is still caught, not trusted: `JS_ReadObject` checks the
version and throws, `JS_EvalFunction` answers the failed read with a
`TypeError`, and install panics. Endianness is handled by the format itself
(quickjs-ng made the swap flag obsolete). **No hidden state**: nothing is
cached on disk, nothing outlives a build or an invocation, and every document
still gets a fresh run of the whole prelude — nothing is shared between
documents.

### 27.2 Measured

Release profile, rustc 1.95.0, the same 16-thread laptop as §26.14, a trivial
page (`<p>hi</p>` and one inline script) from `file://`.

Split of the prelude's own run, timed inside frot with the C API (a throwaway
instrumented build; eight runs each, ranges):

| | load (parse or read) | execute | total per document |
|---|---|---|---|
| source (before) | 25.9–26.6 ms | 18.6–19.8 ms | ~45.7 ms |
| bytecode, full (built) | 3.7–4.1 ms | 19.5–20.0 ms | ~23.5 ms |
| bytecode, source stripped (not built, §27.4) | 2.4–2.9 ms | 19.9–21.9 ms | ~22.8 ms |

Parsing was 57 % of the prelude's cost; reading bytecode is about a seventh of
it. **The prelude's per-document cost falls ~49 %** (≈22 ms). Execution is
unchanged and is now 83 % of what remains.

Whole process, the trivial page, 40 runs, user + system CPU:

| | `--js` | without `--js` |
|---|---|---|
| before | 74 ms a run (66 user + 8 sys) | 4 ms |
| after | **44 ms a run (36 user + 8 sys)** | 4–5 ms |

That is −30 ms (−40 %) of CPU per `--js` invocation, more than the 22 ms the
split shows; the rest is inferred to be the parser's garbage no longer
allocated and collected. **Inferred, not measured:** the eBay round (§26.14)
opens three documents, so ≈66–90 ms of its ~2.76 s.

Isolated (scratch crate, the same engine): parsing the source 17.0 ms median,
reading full bytecode 1.65 ms, stripped 1.23 ms — the same ratio, lower in
absolute terms on an empty heap.

**Cost.**

- **Binary**: the bytecode is 1,529,768 B against 741,720 B of source (it
  keeps each nested function's own source text for `toString`, so nested
  text is stored more than once). Release gnu binary 10,775,608 →
  11,565,592 B (**+771 KiB**); the stripped static musl binary is
  11,732,376 B (11.2 MiB, inside the 5–15 MiB envelope).
- **Build**: a second compile of quickjs-ng's C, for the build host at
  build-override opt-level 0 — 6.4 s, in parallel with the rest of a clean
  build — plus rquickjs-core for the host (2.3 s) and the build script
  itself (0.3 s to compile, 0.09 s to run). A prelude edit costs the 0.09 s
  rerun (`rerun-if-changed` on `src/js/prelude.rs` and `src/js/prelude/`).
  The musl build needs nothing new: build scripts already require the host's
  C toolchain, and the build-dependency compiles with it. Verified:
  `cargo build --release --target x86_64-unknown-linux-musl` builds and the
  static binary's output matches.
- **Unsafe**: two FFI blocks — one in `build.rs` (compile and write), one in
  `bytecode.rs` (read and run).

**Identical behaviour.** The bytecode `build.rs` writes is byte-identical to
what frot's own runtime wrote from the same source mid-run (compiling does not
depend on the context's state). Every `tests/fixtures` HTML page under
`--js --out dom` and `--out text` (120 outputs) matched the old binary byte
for byte, as did a probe page reading prelude stack traces (line and column
numbers), every global function's `toString` length, and an `<iframe
srcdoc>` window's prelude. The existing test suite is the oracle at the gate.

### 27.3 What was weighed and not done

- **Running the prelude once per invocation and reusing it across a round's
  documents** — rejected without measuring: it would share mutable state
  between documents.
- **Lazy prelude sections** (compile only what a page touches) — not needed
  for the parse once it is bytecode (the read is ~4 ms). The remaining cost is
  *execution* (~20 ms: building every interface, prototype and brand), which
  laziness could cut further; that is a design change to the prelude's
  modules, a separate ball if wanted.
- **A runtime cache on disk** — forbidden (hidden state).

### 27.4 Open for the owner: strip the source from the bytecode?

`JS_WRITE_OBJ_STRIP_SOURCE` makes the bytecode 374,317 B instead of
1,529,768 — the binary would be **~359 KiB smaller than before this change**
instead of 771 KiB larger — and reads a little faster (2.4 ms against
3.8). The cost is behaviour: a prelude function the brand registry
(`brand.js`, identity.md §8) does not cover would answer `toString()` with
`function name() {\n    [native code]\n}` instead of its source. That is
arguably better for identity (it is what a browser's own functions say) but
it is not byte-identical, so it was not built. Recommendation: strip, as its
own ball with its own test diff.

## 28. `<select>` and `<option>` (`bl-425a`, 2026-12-24)

eBay's global header (§26.13) runs `e.options.length === 1 && e.add(new
Option(...))` on its category drop-down and threw on every listing page:
none of the select's collection members existed. **Built**, as Firefox
153.0esr answers, measured on the identity.md §3.19 rig: two probes over
`src/js/tests/select/`, `probe.js` (the four interfaces' shapes and each
member's behaviour, 82 answers) and `state.js` (selectedness through runs
of script writes, and which descendants a select lists, 49 answers). Every
answer is measured; none is derived from the standard alone.

### 28.1 What happens, in order

1. **The list of options is the arena's** (`src/dom/select/list.rs`,
   `Document::options`). Firefox 153 lists what HTML's current text lists —
   not only option children and optgroup children's options: every HTML
   `<option>` descendant of the select except one inside another select, a
   `<datalist>`, an `<hr>`, another option, or below two optgroups
   (measured: an option in a `<div>` in the select counts). The same rule
   answers `select.options`, `option.index`, `:checked`, the required-select
   check in `css/validity.rs` and `--out forms`, which now reports each
   option's `value` and `label` from the same functions the script surface
   reads (`option_value`, `option_label`, `option_text`: text with HTML and
   SVG `<script>` text left out, ASCII whitespace stripped and collapsed).
   So `<option label=L value=v> x  y </option>` reports `label` `L` (was
   `x  y`), an option's text-derived value collapses its whitespace and
   drops script text (`a b`, was `a\n b s`), and an option inside a
   `<datalist>` in the select is no longer reported.
2. **Selectedness is the arena's** (`src/dom/select/pick.rs`). An option's
   selectedness is what a script or its select last gave it
   (`Document::picked`, the dirty value `bl-ff74` introduced), else its
   `selected` attribute. A select no script has touched is answered without
   storing anything — the last option with `selected`, else (display size
   1: no `multiple`, no `size` above 1) the first that is not disabled —
   which is what the algorithm made of it while the parser built it.
3. **The first event that could change a select settles it**: what step 2
   answers is stored, and the select is marked settled (`Live::settled`,
   beside `picked`; cleared by a form's reset). From then on the stored
   state is the answer, so making the picked option disabled, or the select
   a list box, leaves it picked — as in Firefox, where the pick happened at
   parse time. Without this, a computed answer would move the pick.
4. **The arena's write paths run the algorithm** (`dom/mutate.rs`):
   `insert_child`, `detach`, `set_attr` and `remove_attr` each ask the
   select module before and after. A select runs "the selectedness setting
   algorithm" — of several selected options the last stays; of none, at
   display size 1, the first enabled one is picked — when its list gains an
   option, loses a selected one, an option's attribute or property selects
   or deselects it, or `multiple` comes or goes (going, Firefox keeps the
   *first* selected option, measured). An option the select deselects stops
   following its attribute, as Firefox marks every option it changes dirty.
5. **The script surface** (`src/js/prelude/select.js`) reads and writes
   through five syscalls: `__frot_options`, `__frot_selected`,
   `__frot_option_text`, `__frot_choose` (`selectedIndex`/`value` set: one
   option or none, and nothing else runs — measured: `selectedIndex = -1`
   leaves a drop-down empty, and it stays empty through a removal or a
   deselection, though HTML's text would re-pick) and the existing
   `__frot_picked` (`option.selected`). A select element and its
   `HTMLOptionsCollection` are the named-property objects of §25
   (`__frot_indexed`, dom.js): an index is answered at the read, so
   `select[0]`, `options[i]`, `options.length` and `item()` are the tree as
   it is now — the options collection is live, unlike frot's other
   collections (`bl-114d`). It is made once per select and kept in the
   select wrapper's slot, so `select.options === select.options`.
6. Member order is `nativebrand.js`'s one table (Firefox's order, listing
   members frot lacks so they land in place when built); the receiver check
   (§20) covers the new members as it does every other.

**Cost**: the release binary grows 31,584 B (11,568,904 → 11,600,488, the
new prelude module's bytecode with its source, and the arena code).

### 28.2 Declared differences (`src/js/tests/select.rs`)

- The constraint validation members, `showPicker`, `autocomplete` and
  `autofocus` were declared here as not built; §29 built them, and the
  rows went.
- **An options collection's indices are not own enumerable keys**
  (`Object.keys(select.options)` is `[]`, Firefox `["0","1","2"]`), and
  **assigning to an index does nothing** (`options[1] = opt`,
  `select[0] = opt`, `options[0] = null`; Firefox replaces, pads with empty
  options, or removes): §25's named-property object has no `set` or
  own-keys hook.
- **`selectedOptions` is a snapshot**, a new one at each read (`bl-114d`).
- Not measured, so not claimed: the order of events across a single
  mutation that both adds and removes a `selected` attribute before any
  read (a settled select sees each; an unsettled one only the net change),
  and `labels` for a detached select (connected labels only, as `label.form`
  in `form.js`).

## 29. Constraint validation (`bl-27b2`, 2026-12-24)

No form control had `checkValidity`, `reportValidity`,
`setCustomValidity`, `willValidate`, `validity` or `validationMessage`, no
select or input had `showPicker` or `autocomplete`, and no element had
`autofocus` (found by §28's probe). **Built**, as Firefox 153.0esr answers,
measured on the identity.md §3.19 rig with three probes over
`src/js/tests/validity/` — `flags.js` (each control's flags, candidacy,
message, `checkValidity`, `:invalid`/`:valid` and the `invalid` events it
heard: 138 answers), `message.js` (the messages and the flags at the edges:
94) and `api.js` (the members' shapes, the event, reports, forms,
`showPicker`, `autocomplete`, `autofocus`, the reflections validation
reads, form-associated elements: 162). Every answer is measured; frot
matches 391 of 394, and the three left are declared (§29.2).

### 29.1 What happens, in order

1. **The flags are the arena's one answer** (`src/css/validity.rs`,
   `flags`, `will_validate`, `validation_message`). `:valid`, `:invalid`,
   `:in-range` and `:out-of-range` already read this module; the script
   surface now reads the same functions through three syscalls
   (`__frot_validity`, `__frot_will_validate`,
   `__frot_validation_message`), so a selector and `validity.valid` cannot
   disagree. Nothing is cached: each read is the tree as it is now.
2. **A control's own flags**, as Firefox computes them (measured):
   - *valueMissing*: `required` and empty on a text-like input or a
     textarea — only while mutable (a disabled or `readonly` one has no
     flag); an unchecked checkbox, a named radio group with none checked, a
     file input (frot never has a file), a select on its placeholder or on
     nothing — these four disabled or not. Checkedness is the live one (a
     script's `checked = true` clears it; before, the attribute was read).
   - *typeMismatch* (`email`, `url`), *patternMismatch* (whole-value match
     with the `v` flag; a pattern that does not compile is ignored), all
     skipped for an empty value. An email domain that is not ASCII is
     checked as IDNA writes it (`a@bücher.test` is valid, as in Firefox).
   - *rangeUnderflow*/*rangeOverflow* on `number`, `range`, `date`, `time`,
     `datetime-local`. A `time` range with `max` before `min` wraps
     midnight, and a value outside it sets both flags; so does any value
     between a reversed `min`/`max` on the others. A `range` input's value
     is sanitized into its bounds and onto its step, so only `max` below
     `min` takes it out of range.
   - *stepMismatch*: `step` (else 1 for `number` and `date`, 60 seconds for
     `time` and `datetime-local`) from `min`, else the `value` attribute,
     else 0 (1970-01-01). A date's explicit step is now checked (it was a
     declared residual).
   - *tooLong*, *tooShort*, *badInput*: never — they need a user's edit,
     and frot has no user.
   - Firefox 153 has **no `month` or `week` input**: both are text
     (`input.type` reads `text`, and an unknown type too; it read the
     attribute as written).
   - A barred control keeps its flags (a disabled checkbox is still
     valueMissing); only its message, `checkValidity` and the selectors
     ignore them.
3. **Candidacy** (`willValidate`): an input but `hidden`, `reset`,
   `button` — **an image button is a candidate** (it was not; Chrome
   158's answer); a select; a textarea; a submit button; a form-associated
   custom element. Barred by `disabled` (a disabled fieldset's, outside its
   first legend), `readonly` on an input, textarea or form-associated
   element, or a `<datalist>` ancestor. A fieldset, output and object are
   never candidates.
4. **A script's flags are arena state** (`dom/live/internals.rs`,
   `Internals::flags`/`message`): `setCustomValidity(m)` stores the custom
   error (the message cut to 256 characters, as Firefox does; `""` clears
   it), and a form-associated element's `setValidity` stores its flags and
   message there too — the copy `internals.js` kept, with a second "is
   invalid" bit written through for the cascade, is gone. A custom error
   survives a move and a form reset and is not cloned (measured).
5. **The message** (`css/validity/message.rs`): a candidate with flags has
   its custom error's message, else Firefox's en-US text for the first of
   valueMissing, typeMismatch, patternMismatch, rangeOverflow,
   rangeUnderflow, stepMismatch — `Please fill out this field.` (`Please
   enter a number.`, `Please check this box if you want to proceed.`,
   `Please select one of these options.`, `Please select a file.`, `Please
   select an item in the list.`), `Please enter an email address.`,
   `Please enter a URL.`, `Please match the requested format[: title].`,
   `Please select a value that is no more|less than N.` (`no later|earlier
   than` for dates and times; `between A and B` for a wrapped time), and
   `Please select a valid value. The two nearest valid values are A and
   B.` or `The nearest valid value is A.` when the other lies outside
   `min`/`max`. Numbers print as decimals (`1000000000000000000000`),
   dates `MM/DD/YYYY` with the year unpadded (`01/01/99`), times `hh:mm AM`
   with seconds and milliseconds only when not zero (`10:00:30.500 AM`). A
   form-associated element's message is its internals', candidate or not.
6. **The script surface** (`src/js/prelude/validity.js`). `checkValidity`
   on an invalid candidate fires a trusted, cancelable, non-bubbling
   `invalid` and answers `false`; `reportValidity` does the same and then
   focuses the control unless a listener canceled the event. A form's pair
   runs this over every control it owns — inside it or not (`form=`) — in
   tree order, and a report focuses the first whose event was not canceled
   and that takes focus. `requestSubmit` runs the report unless the form
   has `novalidate` or the submitter `formnovalidate` (it validated
   regardless, without focusing). One `ValidityState` per element, kept in
   the element wrapper's slot. `showPicker` always throws — frot never has
   user activation: `InvalidStateError` for a disabled control or a
   readonly input whose type takes `readonly`, else `NotAllowedError`, each
   with Firefox's message. `autocomplete` reads Firefox's autofill tokens
   — `[section-*] [shipping|billing] [home|work|mobile] field [webauthn]`,
   or `on`/`off` alone — from Firefox's own field list (no `nickname`,
   `honorific-*`, `bday`, `tel-extension`, `impp` …), else `""`.
   `autofocus` is a boolean reflection on HTML, SVG and MathML elements.
   `required`, `readOnly`, `multiple`, `formNoValidate`, `pattern`, `min`,
   `max` and `step` became the plain reflections they are.
7. Member order is `nativebrand.js`'s table, now with Firefox's full lists
   for the input, textarea, button, output, fieldset and object
   interfaces; the receiver check (§20) covers the new members.

**Views that changed** (each toward Firefox 153): `:valid`/`:invalid`
for an image button (now a candidate), a `month`/`week` input (now text:
`<input type=month max=2020-05 value=2020-06>` was `:invalid
:out-of-range`, is `:valid`), a checkbox or radio a script checked, a date
off its explicit step, a `range` input whose `max` is below its `min`
(`:out-of-range`), an email with an IDNA domain; a textarea's `value`
setter writes its text (it wrote a `value` attribute nothing read); a
form's `checkValidity` no longer fires `invalid` at a fieldset (it asked
`:invalid`, which a fieldset holding an invalid control matches). The
fidelity corpus page `validity.html` (Chrome-recorded) carries seven
ledger rows for the image button and the two inputs.

### 29.2 Declared differences (`src/js/tests/validity.rs`)

- **Focus goes to a control that is not rendered** (`display:none`):
  frot's focus rule reads no style (`css/focus.rs` `focusable`), so a
  report focuses it where Firefox skips to the next (2 rows).
- **A textarea has no dirty value**: setting `value` sets its text, so
  `textContent` and `defaultValue` follow (Firefox keeps both), as an
  input's `value` writes its attribute (1 row).
- Not built, so not claimed: `maxLength`/`minLength` (their checks need a
  user edit anyway), `showPicker`'s `SecurityError` in a cross-origin
  frame, and the validation bubble itself — frot draws nothing.

