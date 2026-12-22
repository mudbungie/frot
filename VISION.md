# Vision

## The problem

There is a gap between `curl` (raw bytes, no semantics) and a full headless browser (Chromium, hundreds of MB, slow start, stateful, fragile). Harnesses live in this gap. They need to look at web pages programmatically — fetch a doc, read its structure, find a link, extract a table, see what an accessibility tree would expose — without standing up a browser pool.

The available options force a binary choice: too little (curl + regex, hope the page is SSR'd, brittle), or too much (Playwright, browser pool, container). Nothing sits cleanly in the middle as a small, fast, stateless tool that produces *machine-readable impressions* of the web.

## The name

`frottage` is an impression technique: press a surface against paper, rub graphite or charcoal across it, and capture the topology — outlines, raised features, structure — **without altering the original**. Archaeologists use it for inscriptions. Artists use it for surface texture. The metaphor maps to this tool with uncanny precision:

- No interaction with the origin beyond reading. When JS is enabled, it runs against our local DOM copy; we don't submit forms or fire mutating requests back.
- Output is a *structural impression* (DOM, text, AX tree, optionally geometry), not a faithful pixel render.
- The technique is fast, deterministic, and non-destructive.

The name scales with scope. Even when JS is in play, we're still taking an impression of what the page becomes — not driving it.

## Principles

1. **Stateless per process.** A single invocation is `(url, flags) → one output`. State *within* a call (redirects, JS event loop, etc.) is fine; nothing persists across calls. Calls are cacheable, reproducible, parallelizable.
2. **Single static binary.** No container, no runtime deps, no Chromium install. Drop on a machine, run.
3. **Minimal footprint.** Optimize for binary size, startup time, and memory floor. The interesting envelope is "smaller than a curl wrapper, more useful than one."
4. **Machine-first output.** Every output format is designed to be parsed, not displayed. AX tree is a first-class citizen, not an afterthought.
5. **Honest capability signals.** When a page can't be rendered faithfully under the current capability recipe, return a clear, structured `needs-X` signal. Never silently produce a degraded result that looks complete. Honesty covers transport facts too: the HTTP outcome (a 404, a 500, a bot-challenge 403) is part of the impression and must be surfaced in the envelope, never swallowed. A flag that is accepted must do what it says or be rejected.

   **Clarification (Mark, 2026-07-20) — principle 5 governs the *delivered impression*, not the *wire persona*.** This principle is about being honest to the user about **what happened**: the `--out *` payload, `needs`, and the `http` block must truthfully report the impression frot obtained. It does **not** constrain the browser identity frot presents on the wire to obtain that impression (capability masquerade — `docs/design/identity.md` §10). One engineering constraint stands, distinct from honesty: a masqueraded value must be a **deterministic, profile-derived function**, never random or incoherent, because an incoherent fabricated value is a louder tell than absence.
6. **Elegance over completeness.** It's better to do less, well, with a clean boundary, than to half-implement the whole web. Where compromise is forced, push back.
7. **Testability is non-negotiable.** Every capability ships with golden-fixture tests against pinned real-world pages. If it can't be tested, it isn't built.

## The model

frot is composed of two orthogonal axes:

- **Capability flags** describe *what to do* before producing output. They are transformations on the document:
  - `--css` — parse and apply stylesheets, annotating the DOM with computed styles. Visibility (`display:none`, `visibility:hidden`) and generated content propagate to all subsequent outputs. Pre-interaction chrome — hover/click-gated dropdowns, mega-menus, language switchers — is therefore expected to be absent from `--out text`/`--out ax` under `--css`, permanently and regardless of `--js`: frot never synthesizes interaction (see non-goals below). See `docs/design/css.md` Finding 2 for the traced field-trial evidence.
  - `--js` — execute scripts against the current DOM. JS mutates the DOM the way it does in a real engine, within bounded, stateless execution semantics.
- **The output flag** picks *what to return*. Exactly one of: `dom`, `text`, `ax`, `links`, `forms`, `bboxes`, `meta`.

```
frot <url> [--css] [--js] [--js-errors] [--images] --out <view>
```

The caller composes a recipe of capabilities; frot returns one output reflecting the document under that recipe. Internally, capabilities are composable functions over a shared artifact (DOM + side tables); they are not a strict pipeline. JS can run without CSS, and the DOM that downstream readers see is the DOM as the chosen capabilities have left it.

Layout (block / inline / flex) is a *derivation*, not a capability. There is no `--layout` flag. Layout runs implicitly when something needs geometry — an output like `bboxes`, or a JS script reading `offsetWidth`. Outside that, it is skipped entirely.

When the recipe is insufficient — e.g. the page is an empty SPA shell and `--js` is off — frot emits a structured `needs-X` signal rather than a misleadingly thin output.

## The scope arc

frot is built in phases. Each phase delivers a usable tool; later phases extend the capability envelope without changing the interface.

### Phase 0 — Fetch + parse + envelope — **landed**

- HTTP client with sane defaults (redirects, content-encoding, character set detection). **Landed as HTTP/1.1-only via `ureq`; replaced in Phase 5** by an HTTP/2 client (hyper + `rustls 0.23`/`aws-lc-rs`, h1.1 fallback by ALPN) so the ALPN now offers `h2, http/1.1` and h2 is selected. *(History: h1-only was first recorded as "a residual soft tell", then corrected 2026-07-20 to the dominant tell — a Firefox-shaped ClientHello that refuses h2 is a combination no real Firefox produces, and JA4 embeds ALPN (`…h2` vs `…h1`) so an h1-only client cannot match a Firefox JA4 by construction. Phase 5 fixed it — `docs/design/identity.md` §7/§3.8.)*
- HTML5 parsing (via `html5ever`).
- CLI surface and the machine-first output envelope. Outputs at this phase: `dom`, `text` (raw, source-order, no visibility filter), `links`, `forms`, `meta`.
- Browser-identity masquerade: a Firefox User-Agent and a Firefox-leaning TLS ClientHello behind `src/fetch/firefox_tls.rs`. **Landed on the `craftls` fork (`FIREFOX_105`); replaced in Phase 5 (`bl-abca`, Option C)** by stock `rustls 0.23` + `aws-lc-rs` deriving its shape from the one Firefox-140-esr profile — no ClientHello-crafting fork. *(History: the StackOverflow 403 this cleared no longer reproduces (HTTP 200, 3/3 runs, measured egress), so the masquerade's access value was unproven and `craftls` — sole release 2024-01-16, rustls 0.22, no CVE path — was a live security liability. Phase 5 retired it; the capstone `bl-d66b` confirmed the swap keeps every gate result unchanged while restoring `cargo update` CVE reach — §6.3/§3.8.)*
- Browser-identity scope (`docs/design/identity.md` §10): matching what the server requires is in scope, **including by masquerading a capability frot does not physically have** — canvas/WebGL/audio/font fingerprint simulation included, as a coherent, profile-derived value (`bl-bd4e` tracks what is still unbuilt). A signal frot cannot yet interpret or produce is a *filed gap*, not a permanent non-goal.
- The envelope shape, the `needs-X` signal shape, and the error taxonomy are load-bearing and do not change in later phases.

### Phase 1 — Semantic impression — **landed**

- AX tree from semantic HTML + ARIA, computed without styling. The headline output: `--out ax`.
- The `needs-X` taxonomy lands here; `needs-js` is its first inhabitant — a heuristic signal that the page is an SPA shell and the impression under the current recipe is empty.

### Phase 2 — CSS application — **landed**

- `--css` capability flag.
- Parse and apply CSS for visibility and content semantics: `display:none`, `visibility:hidden`, pseudo-content. Implemented as a small dependency-free subset engine rather than pulling in `cssparser`/`selectors` — the binary-size and dependency-discipline constraints outweighed full CSS fidelity for a narrow visibility/content need. External `<link>` stylesheets, and the sheets they `@import`, are fetched best-effort (failures skipped); `@media` width/screen queries are evaluated against the fixed 1280×720 viewport (the same evaluator JS `matchMedia` uses — mobile-first pages render as a desktop browser would); `@supports` is out of scope; layout (and thus list-marker generation) defers to Phase 3.
- Subsequent outputs (text, AX) reflect what's *visible*, not what's in the markup.

### Phase 2.5 — Impression fidelity — **landed**

Debt surfaced by the 2026-07 arch pass; it precedes new capability because it is the honesty principle catching up with the shipped surface:

- Surface the HTTP outcome in the envelope (additive `http` block). Today a 404/500/bot-challenge body is reported as an `ok` impression. *(Extended in Phase 5, `bl-acec`: `http.headers` surfaces a bounded allowlist of decision-relevant response headers — `retry-after`, `cf-mitigated`, `server`, `x-datadome`, `content-type` — so the evidence behind a `needs`/error signal is observable, not discarded. `set-cookie` and volatiles stay out.)*
- Reject `--js` with a usage error until Phase 4 implements it; today it parses and silently does nothing.
- Accessible-name computation restricted to `nameFrom: contents` roles. Today container roles (`table`, `rowgroup`, …) are named from their full subtree text, so ancestor names repeat all descendant content — bloat for the AX view's primary consumer.
- Layout tables demoted to `presentation` in the AX tree (a DOM-based heuristic, as browsers do): a caption-less, header-less table used for layout should contribute content, not `table`/`row`/`cell` structure noise.

The live decomposition of this stage (and everything else) is the `bl` backlog, not this file.

### Phase 3 — Layout (on-demand) — **landed**

- Block flow, inline flow, basic flex. Enough to compute reading order and reasonable bounding boxes for elements.
- New output: `--out bboxes`, in visual reading order (flex `order` / `flex-direction: *-reverse` applied). `--out ax` stays in DOM order and builds no layout. (Superseded 2026-11-20, bl-7430: this bullet first said AX reading order is refined against layout under `--css`. Chrome's own AX tree keeps DOM order under flex reordering — measured, Chrome 156 — and frot matches Chrome.)
- Triggered implicitly by output demand or by JS reading geometry; not a flag.

### Phase 4 — JavaScript — **landed**

- `--js` capability flag. Page scripts run against the *real* arena (not a shimmed copy) through a narrow host-syscall table plus a JS prelude — the one capability that mutates the DOM, run first so the rest of the pipeline consumes the post-JS document. Design: `docs/design/js.md`.
- Bounded execution as promised: a virtual-clock event loop under a single wall-clock deadline (1 s, covering script *and* network time), no timers firing past load (a 10 s virtual horizon self-terminates `setInterval`/`requestAnimationFrame`), a 64 MiB engine heap, no persistence (`localStorage`/`sessionStorage`/`cookie` in-memory + born-empty, `indexedDB` a coherent but stateless masquerade — present so feature detection passes, with no backing store, so an `open()` never completes), and `fetch`/XHR served GET-only once-then-frozen.
- Engine chosen at first claim: **`rquickjs`** (Rust bindings to the maintained quickjs-ng fork) over Boa — Boa cannot *bound* untrusted execution (no interrupt hook, no memory limit), which was disqualifying. Vendored C via `cc`, static musl holds, +1.18 MiB. The engine sits behind a swappable seam (`src/js/engine.rs`); Boa remains the documented fallback.
- Sites that exceed the shim get `needs-js`, same as before — the post-JS document is re-tested, so `needs-js` now means "needs more JS than the shim gives." The boundary moved; it did not disappear. Partial runs are additionally reported through an envelope `js:{scripts, errors, settled, stopped?}` block — `stopped` naming which §5 bound ended an unsettled run, `"budget"` (compute) or `"network"`; `--js-errors` (requires `--js`) adds a bounded `messages:[{kind, text}]` array — the *what* behind the count, opt-in and additive.
- **ES modules ship (`bl-1b98`).** A `type="module"` script evaluates as a real module: `import` specifiers resolve against the importing module's URL and load through the same once-then-frozen subfetch cache, top-level `await`/dynamic `import()` settle inside the same §5 bounds (`EXEC_CPU_MS` compute, `NET_BUDGET_MS` network). Bare specifiers have no import map, so they are unresolvable (a counted error) as in a browser without one. It rides `rquickjs`'s `loader` feature — the one new dependency (`relative-path`), approved 2026-07-10.
- **Images are fetched only on request (`bl-49f1`, Mark's ruling 2026-11-24).** By default no image request ever leaves frot: every `<img>` behaves as in a Firefox with images blocked, except a `data:` image it can size (`js.md` §7 "Images"). `--images` (requires `--js`) sends each image request a Firefox would start — parsed and script-created alike, so tracking pixels are sent — with Firefox's image headers, under the same network budget, and fires `load` with the real size or `error`. Off by default because, measured, loading images changed no `text` or `ax` impression while costing requests, budget and beacons.
- **Non-goals held honest (`docs/design/js.md` §11).** No interaction (no synthetic clicks/input/scroll — the only events dispatched are the `DOMContentLoaded`/`load` lifecycle pair), no navigation, no persistence, no iframes/workers/canvas rendering.

  *Amended 2026-12-21 (`bl-2b33`, `docs/design/js.md` §26; ruled by Mark: "WASM: Build it. It's a requirement, and the goal of frot is to fully emulate a web-browser.").* "No WASM" stood in the line above until this date. `WebAssembly` is built on a pure-Rust interpreter (`wasmi`: no C, no JIT) behind Firefox 153's JavaScript API, metered by the same CPU deadline and charged to the same 64 MiB cap as page scripts. It is an interpreter, about fifteen times slower than native code: a module that needs more than the budget is an honest budget stop, not a hang.

  *Amended 2026-11-22 (`bl-54ac`, `docs/design/js.md` §14; design pass approved by Mark).* A connected iframe has a script-visible window — a second realm on the same engine with its own `about:blank` document, spending the same bounds. No framed document is fetched and frame content never reaches the output.

  *Amended 2026-11-17 (`bl-c262`, `bl-08d8`).* "No navigation" means no **script- or human-chosen** navigation. A zero-delay refresh declared by the response as fetched — `<meta http-equiv=refresh>` in its markup or, since `bl-e52a`, a `Refresh:` header — is followed like the HTTP redirect it stands in for — it is what the browser does unattended, the boundary this document draws — under the redirect hop budget, with `url.final` reporting the landing. Delayed refreshes, `location`, `history` and script-inserted refreshes are still not followed.

  *Amended 2026-11-17 (`bl-15ff`, `docs/design/challenge.md`; signed off by Mark, "build the round trips").* Two non-goals moved, both by the same boundary — frot does what the browser does unattended, not what the human does. **"No navigation"** now also admits one re-issue of the caller's own URL after a server-declared challenge whose script changed the request (at most `CHALLENGE_ROUNDS = 1`). **GET-only** now admits one exception: a `POST` with a text body (≤ 64 KiB) that a page's own script issued through `fetch`/XHR. frot still originates nothing: no form is submitted, no input event is dispatched, the navigation is always a GET, and no Rust code outside the JS subfetch path can construct a non-GET request. CAPTCHAs and interactive gates stay out.

### Phase 5 — Network identity — **landed** (`docs/design/identity.md`)

Not new capability: the honesty principle catching up with the transport, the way Phase 2.5 caught up with the output. The 2026-07-19 same-egress measurement found frot's identity was **incoherent** — a Firefox-121 UA over a 2022-era ClientHello that refuses h2, a Chrome-shaped `Accept`, header casing that changes with the URL scheme, and one TCP connection per request with no reuse. Every one of those is now gone (capstone re-measurement, `bl-d66b`, 2026-07-21, §3.8): h2 negotiated, a coherent Firefox-140-esr UA/`navigator`/`Accept`, one request serializer (scheme-independent casing), and one reused connection per page. The honest verdict is stated plainly below.

- **One `BrowserProfile` constant is the single source of truth.** TLS, ALPN, HTTP version, headers, cookies, `navigator`, and clocks all *derive* from it. Every fact has one definition site; the fingerprint hashes are computed, never stored.
- **The persona is pinned to Firefox `153.0esr`** (Mozilla tarball, not the Ubuntu snap) — an ESR line so the fingerprint holds still for its support window, re-captured whenever the line it pins goes end-of-life.
- **One invariant carries most of the design: never advertise what you cannot speak.** ALPN ⊆ protocols implemented, `Accept-Encoding` ⊆ encodings decodable, every advertised group genuinely negotiable. That is what makes the client coherent rather than a costume, and it removes the "should we offer h2?" question — the profile declares h2, so the transport must speak it or the build fails.
- **Retired `craftls` for `rustls 0.23 + aws-lc-rs` and added real `h2` — LANDED (`bl-abca`, Option C, Mark's ruling 2026-07-21).** The transport is now hyper (`hyper-util` + `hyper-rustls`, aws-lc-rs, h1+h2) driven by a per-invocation `tokio` runtime + `block_on`; `ureq` is gone. This discharges the security argument §6.3 calls load-bearing: a rustls CVE now reaches frot by `cargo update` (the dead 0.22 fork gave it no path). The "blocking I/O, no async" decision is superseded to *external-contract-blocking, async-permitted-internally* (Mark: async internally is fine, returns must be posix-compliant/lifecycle-deterministic) — the public fetch API stays blocking, no work escapes the call. As-built static-musl size is **7.63 MiB** (up ~0.4 MiB for the hyper/tokio/h2 stack; the earlier −32 KiB estimate was a seam-swap-only figure that predated adding the h2 client), inside the 5–15 MiB envelope. `Accept-Encoding` stays `gzip, br` (zstd/deflate decoders remain a declared residual, I2). The pure-Rust `ring` + `libcrux-ml-kem` path is preserved as the size-optimized fallback.
- **The falsification rule fired, and the ceiling is reported rather than dressed up.** No route delivers a byte-exact Firefox inside frot's constraints: every stack that reproduces the measured profile is built on BoringSSL (C++), and `musl-tools` ships no C++ compiler. Under Option C, stock rustls's own ClientHello shape (10 ciphers, 11 extensions, ≤2 key shares) and the `h2` crate's `m,s,a,p` pseudo-order are **declared residuals**, not silent misses — so frot's JA4 is `t13d1011h2_…`, deliberately not the pin's `t13d1617h2_…`. The goal is **coherent, current, and maintained — explicitly not byte-identical.**

  *Amended 2026-12-01 (`bl-29b5`, `docs/design/identity.md` §16; Mark's ruling on `bl-c4c8`: "I think we just gotta do the fork of the library.") — ruled; built 2026-12-21, below.* Cloudflare was measured challenging stock rustls's ClientHello on sight (`identity.md` §3.23), so the TLS ClientHello is to be Firefox 153 ESR's byte for byte, from a rustls fork frot owns. "No route delivers a byte-exact Firefox" was wrong for the ClientHello: it takes no BoringSSL and no C++, only a patch to rustls (168 lines in the prototype). The invariant two bullets up gets a short list of exceptions — offers Firefox makes that rustls cannot perform, which end the handshake with a named error if a server takes one — ruled by Mark 2026-12-18 (`bl-97c8`). The HTTP/2 preface stays a declared residual.

  **Built 2026-12-21 (`bl-b225`).** frot runs on `frot-rustls` (crates.io; rustls 0.23.49 plus one patch) and its ClientHello equals a recorded Firefox 153.0esr hello byte for byte, held by a test in the gate; JA4 is the pin's `t13d1617h2_…`. The static-musl binary grew 57,344 bytes (9,528,728 → 9,586,072). Four offers have nothing behind them — 7 legacy cipher suites, 2 FFDHE groups, 2 SHA-1 signature schemes, delegated credentials — and a server that picks one ends the fetch with a `fetch.tls` error naming it; none of 100 surveyed sites does. The cost is the one Option C avoided: a rustls security fix now reaches frot by rebasing the fork, not by `cargo update`. **Measured the same day (`bl-e5c7`, `identity.md` §3.24):** on the two sites that challenged frot for its ClientHello, the build before the switch was challenged 13/16 (medium.com) and 16/16 (npmjs.com); the build after it 0/32 and 3/32; the real Firefox, in the same rounds, 0/33 and 4/31. frot is now challenged about as often as Firefox is from that egress — not never.
- **The capstone measured the payoff, and it is a null on access — recorded, not buried (`bl-d66b`, §3.8/§14).** After every sibling landed, the field corpus is outcome-identical to the pre-phase baseline: no gate that failed now succeeds, none that succeeded now fails (StackOverflow still does not reproduce its gate; Amazon still answers 202 — since
`bl-7e34`/2026-07-22 known to be an AWS WAF **declared challenge**, not a soft
block, and now correctly reported `needs:["human"]`). The phase earns its keep on **coherence** (the incoherences above are gone) and **security maintenance** (§6.3).

  **Scope of that null, narrowed 2026-07-22 (`bl-017a`).** It is a null **for identity work** and stays true as written: no persona or transport improvement changed an access outcome, and none will — Amazon's gate never reads the fingerprint, it poses a challenge at the transport (§3.9). The declared-challenge round trip `bl-017a` proposes (`docs/design/challenge.md`) is **unmeasured**, and its own capstone owes the measurement — recording a null as loudly as a win, as this one did (`identity.md` §14 item 1).

  **Measured 2026-11-17 (`bl-15ff`) — also a null on access.** The round trip is built (Mark, 2026-11-17: *"build the round trips"*): frot runs a declared challenge's own script and re-issues the navigation once if that script changed the request. On Amazon it changes nothing yet — `needs:["human"]`, `challenge:{declared:"x-amzn-waf-action", rounds:0, passed:false}`, three runs of three. The AWS WAF script cannot finish inside frot's JS environment: it stops at `crypto.subtle` (AES-GCM), which frot does not have (`bl-0647`), so no token is minted and no second navigation is issued. The mechanism is proven against synthetic challenges only; no live target has been passed (`challenge.md` §11.3, `identity.md` §3.18). **Re-measured 2026-11-17 (`bl-0647`) — still a null, one gap on:** `crypto.subtle` is now a real (partial) implementation, the script's AES-GCM key import and encryption succeed, and it stops at `FormData` (`bl-6eb9`) and `document.scripts` (`bl-c296`); `rounds:0` still (`challenge.md` §11.4). **Passed 2026-11-17 (`bl-6eb9`):** with `FormData` too, the script completes, writes its token cookie, and frot's single re-issue returns Amazon's home page — `status:"ok"`, `challenge:{rounds:1, passed:true}`, 4 runs of 5, one egress. The first live target the round trip has passed; no budget was raised and nothing was clicked or solved. Final tally that day (`bl-78c5`): 15 runs, all 11 declared challenges passed, 4 runs answered with an undeclared, textless 200 (`bl-eed9`).

### Phase 6+ — TBD

If Phase 4 holds, push toward more Web APIs. If it doesn't, accept the ceiling and ship a clean tool that defers to a real browser for the long tail.

*2026-11-17 (`bl-15ff`).* The first post-Phase-5 work is in: the **declared-challenge round trip** (`docs/design/challenge.md`) — the mechanism behind *"the content at this url, as a human browser would get it; it's okay to do multiple round trips to get there"* (Mark, 2026-07-22). Its live measurement is a null, and the null points straight back at this section's first sentence: Amazon's challenge script needs Web APIs frot lacks — `crypto.subtle` first (`bl-0647`), then `TextEncoder` (`bl-53b7`), `requestIdleCallback` (`bl-b584`), `Blob` (`bl-78c5`), `FormData` (`bl-6eb9`). Those are measured gaps, not a roadmap.

## What this is not

- Not a browser. Not a competitor to Playwright or Browserless.
- Not a screenshot tool. Pixels are not the output.
- Not a business. This is a harness component, shared for portability.

## The non-goals discipline

Resist three temptations specifically:

- **Don't add conditionals to the parameter schema.** The moment frot needs to express "click X if Y is present," it becomes a browser-automation DSL, badly. The escape hatch for that case is *a different tool*, not a feature.
- **Don't grow a session model.** Statelessness is load-bearing. If a workflow needs sessions, the harness composes calls; frot does not maintain them.

  *Clarified 2026-07-22 (`bl-017a`) — not amended.* The proposed challenge round trip (`docs/design/challenge.md` §4) issues a second navigation **inside one invocation**, which is the same category principle 1 already permits explicitly (*"state within a call — redirects, JS event loop — is fine"*) and the same category the per-invocation cookie jar already occupies (`bl-6dad`). It introduces **no new persistence surface**: no disk, no flag, no `--cookie-jar`, nothing a second invocation can observe. A session model would be state *across* calls; this is a bounded hop *within* one, ceilinged at `CHALLENGE_ROUNDS = 1`. The temptation this bullet guards against is unchanged and still refused. *(Built 2026-11-17, `bl-15ff`, exactly so: one `FetchSession`, one cookie jar, one `Navigation` re-issued at most once, all dropped at exit.)*
- **Don't optimize for the long tail of broken sites.** Coverage of the easy 70% with a tiny binary is worth more than 95% with a heavy one.

## What success looks like

A 5–15 MB static binary that returns a faithful structural impression of a web page in single-digit milliseconds at the lower capability tiers (sub-second once JS is in play), exposes a clean AX-tree output that LLM agents prefer over raw DOM, fails honestly when the page demands more, and has a roadmap that can be ignored without the tool feeling incomplete.

**Carve-out, 2026-07-22 (`bl-017a`; arithmetic restated for the split budget, `bl-8dc0`) — the challenge path is not sub-second, by the server's design.** Proof-of-work is *deliberately* CPU-expensive; a target that poses one is buying time on purpose. On that path the honest ceiling is **one navigation + one bounded JS run + one navigation**, bounded by `CHALLENGE_ROUNDS = 1`. That JS run is bounded by **two** limits in two units, not one: `EXEC_CPU_MS = 1 s` of **CPU** time for frot's own compute, and `NET_BUDGET_MS = 1 s` of **wall** time for any network the challenge script drives. So the ceiling reads *up to ~1 s of CPU **plus** up to ~1 s of network wall, plus the two navigations' round trips* — not one shared second. The CPU unit **strengthens** this carve-out rather than loosening it: a PoW gate that passed on a fast box and failed on a slow one is exactly the host-load dependence `bl-8dc0` removed, so the verdict is now the same on an idle laptop and on a saturated CI box. Two things this carve-out does **not** license: neither bound is ever raised to make a gate pass (a PoW that outruns the compute budget is an honest stop — `challenge:{passed:false}`, with `js:{settled:false, stopped:"budget"}` naming why), and the ordinary path pays nothing — a page with no declared challenge is byte-identical and timing-unchanged.

*Amended 2026-12-21 (`bl-cd37`, `docs/design/js.md` §26.7) — a declared challenge has its own allowance.* ASSUMED, not ruled: the coordinator read Mark's WebAssembly ruling of 2026-12-21 ("WASM: Build it. It's a requirement, and the goal of frot is to fully emulate a web-browser.") as also choosing this; it landed alone as `bl-cd37` so that reverting that one commit restores the text and behaviour it replaced. What changed: a document that a response header or a redirect declared a challenge now runs its scripts on **5 s of CPU and 3 s of network** (`CHALLENGE_CPU_MS`, `CHALLENGE_NET_MS`) instead of the ordinary 1 s + 1 s, and the page behind it starts with the ordinary 1 s + 1 s whole instead of the challenge's remainder. Why: the measured proof of work (eBay's Argon2 round, in WebAssembly) costs about 2.6 s of CPU on the reference machine, so under 1 s it could never be answered, and the sentence "neither bound is ever raised to make a gate pass" above is, for a *declared* challenge only, no longer true. What did not change: both allowances are still fixed constants and still bounds (a proof of work that outruns 5 s is the same honest stop); a page nothing declared a challenge — including one whose own script asks to reload — keeps the ordinary budget, byte-identical and timing-unchanged; no page can talk itself into the larger allowance, because the declaration is a header or the resting URL, known before any script runs. Worst case for an invocation that meets a declared challenge: about 10 s (5 + 3 for the round, 1 + 1 for the page), against about 2 s before.

*As built 2026-11-17 (`bl-15ff`).* The ceiling is literal for the **whole invocation**, not per document: when a challenge is passed, the page behind it runs its own scripts on what the challenge left of the same `EXEC_CPU_MS` and `NET_BUDGET_MS` — never a second allowance (`challenge.md` §7 note). *(Since `bl-cd37`, above, this holds for a reload round a script asked for; a declared challenge no longer draws on the page's budget.)* All three guarantees above are pinned by test (`src/run/roundtrip_guard_tests.rs`).
