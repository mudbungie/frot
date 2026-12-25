# frot

[![CI](https://github.com/mudbungie/frot/actions/workflows/ci.yml/badge.svg)](https://github.com/mudbungie/frot/actions/workflows/ci.yml)

<!-- The first sentence below is Cargo.toml `description`, verbatim — that field
     is the tagline's single home; tests/binary.rs pins the match. -->
Take an impression of a web page — structure, text, accessibility tree — running its scripts only when you ask, and never driving it. Like a gravestone rubbing for the web.

`frot` is the curl that renders: a stateless, single-binary CLI (~7 MB, no runtime deps — the embedded JS engine and a browser-matching TLS stack are compiled in unconditionally) that sits in the gap between `curl` and a headless browser. You give it a URL, a capability recipe, and one output view; it gives you back a machine-parseable JSON envelope. Built for harnesses that need to look at pages programmatically without standing up a browser pool.

## Usage

```
frot <url> [-H "Name: value"] [--css] [--js] [--js-errors] [--images] --out <dom|text|ax|links|forms|bboxes|meta>
```

```console
$ frot https://example.com --out text
{"frot":"0","url":{"requested":"https://example.com","final":"https://example.com/"},"view":"text","status":"ok","out":"Example Domain\nExample Domain\nThis domain is for use in documentation..."}

$ frot https://a-spa-shell.example --out text
{"frot":"0","url":{...},"view":"text","status":"needs","needs":["js"]}
```

Exit codes: `0` for an `ok` or `needs` envelope, `1` for an `error` envelope (still JSON on stdout), `2` for a usage error (no envelope; message on stderr), `3` when the envelope could not be written to stdout (product lost; diagnostic on stderr) — and a broken pipe kills frot with SIGPIPE, so a pipeline consumer sees the usual 141. This sentence derives from the authoritative CLI contract — `docs/design/posix.md`, the POSIX profile stating exactly what frot claims (and does not) about argv syntax, streams, exit statuses, signals, and lifecycle; `scripts/posix-suite.sh` gates it (`make posix`).

The URL may also be `file://` — take an impression of a document you already have (a saved page, a crawl artifact, a cached fetch) without refetching it. Relative hrefs resolve against the file URL; under `--css` a local page may fetch its remote stylesheets, but a remote page can never read a `file:` one. Note that `file://` reaches local disk: validate schemes yourself before passing untrusted URLs, same as with curl.

## Output views

Each invocation returns exactly one view, selected with `--out`:

- `dom` — the parsed document tree, as JSON nodes (`element`, `text`, `comment`, `doctype`)
- `text` — readable content in source order; whitespace collapsed, `<pre>` preserved
- `links` — every `<a>`, `<area>`, and `<link>`, with absolute hrefs and `rel` tokens
- `forms` — `<form>` actions, methods, enctypes, and structured field lists (a form's fields are the controls it owns: a `form=` attribute moves a control to the form it names)
- `meta` — `<title>`, `<html lang>`, charset, canonical link, and `<meta>` entries
- `ax` — accessibility tree (roles, accessible names, levels)
- `bboxes` — per-element geometry: a flat array in reading order, one entry per rendered element (`{i, tag, rect:{x,y,w,h}, text}`), laid out at a fixed 1280px viewport

Every run emits the same envelope shape — `frot`, `url`, `view`, `status`, plus `out` (for `ok`), `needs` (for `needs`), or `error` (for `error`). Fields are only ever added, never renamed.

## Capability flags

The capability recipe is orthogonal to the view: it picks what to do to the document before producing output.

- `--css` — parse `<style>`, inline `style=`, and external `<link rel=stylesheet>` CSS; `display:none` and inherited `visibility` filter the `text` and `ax` views, `::before`/`::after` generated content is folded into them, and `text-transform` sets the case their text is in
- `--js` — execute the page's scripts in an embedded engine (`rquickjs`/quickjs-ng) against the *real* DOM, then let the rest of the pipeline consume the post-JS document. Execution is bounded: a virtual-clock event loop (timers/`requestAnimationFrame` self-terminate at a 10 s virtual horizon — no timers past load), two separate bounds — 1 s of **CPU** time for script execution (`EXEC_CPU_MS`, enforced at the engine interrupt) and 1 s of **wall** time for network (`NET_BUDGET_MS`, enforced at the subfetch seam) — and a 64 MiB engine heap. Network reads (`fetch`/`XMLHttpRequest`) are GETs served once-then-frozen, under the `--css` same-origin header rules; the one other request a page script can make is a `POST` with a text body up to 64 KiB (never cached) — every other method is refused, and frot itself only ever issues GETs. No interaction (no synthetic clicks/input), no script-chosen navigation, no persistence — see the non-goals below. **ES-module `import` resolution is built** (`bl-1b98`): a `type="module"` script — inline or external — evaluates as a real module; relative/absolute-URL `import` specifiers resolve and load through the same once-then-frozen subfetch cache, top-level `await` and dynamic `import()` settle inside those same bounds. Bare specifiers (`import x from 'react'`) have no import map, so they are unresolvable exactly as in a browser without one — Firefox's `TypeError`, a counted error, the page still yielding the honest `needs-js` signal.
- `--js-errors` — requires `--js`; adds a bounded `js.messages` array (`[{kind, text}]`, first 32) to the `js` block, the *what* behind the `js.errors` count. Three classes carry a message — `throw` (a script/module exception: a classic or inserted script's top level, a module's, its dependency's, a rejected top-level `await`, or a module graph that failed to load), `report` (`reportError`/`window.onerror`/a dispatched window `'error'`, an unhandled promise rejection, and a listener's or timer callback's throw — the channel a caught React render crash uses, so a dead app's messages are visible not just counted), and `subfetch` (a failed external `<script src>`, named by its spec). Every uncaught exception reaches the page's window as Firefox 153 reports it — an `error` event and `window.onerror` — and one a handler cancels (`onerror` returning `true`) is not counted; a module import that failed to fetch fires `error` at its `<script>` instead (`docs/design/js.md` §10). An unhandled promise rejection fires `unhandledrejection` at the window (and `rejectionhandled` if a handler comes later), as Firefox 153 does; one nothing cancels (`preventDefault`) is a `report` reading `Uncaught (in promise) <reason>`. Refused navigations stay count-only. Bare (without `--js`) it is a usage error. The `js.errors` count is emitted with or without the flag.
- `--images` — requires `--js`; actually fetch images. Off by default: no image request is sent, and every `<img>` fires `error` as in a Firefox with images blocked (a `data:` image still loads with its real size). With it, frot requests every image a Firefox would start loading — parsed `<img>` and script-created ones — with Firefox's image request headers, cookies and referrer, reads each response whole, and fires `load` with the real `naturalWidth`/`naturalHeight` (PNG, GIF, JPEG, WebP, AVIF, BMP, ICO, SVG) or `error`, so a script awaiting an image proceeds as it would in a browser. `loading=lazy` images are requested only within Firefox's 600 px of the 1280×720 viewport. Images share the 1 s network budget; they never run before the page's scripts are fetched, and an image cut off by the budget fails and the run reports `stopped:"network"`. **This sends tracking hits:** `new Image().src = url` is how pages send telemetry, and with `--images` frot sends those requests — to ad and analytics hosts, with the per-invocation cookies — exactly as a browser would. Bare (without `--js`) it is a usage error.
- `-H "Name: value"` / `--header` — send a request header, repeatable, curl-style. A caller-supplied `User-Agent` replaces the default. Headers ride `--css` stylesheet subfetches only when the sheet shares the page's origin — credentials never leak cross-origin. Cookies are a *per-invocation* jar, not a session: it starts empty, is seeded by the `Set-Cookie` of the page's own responses (redirect hops included) so one page's requests are coherent, and is discarded when the call ends — nothing is serialized, no browser profile is read, there is no `--cookie-jar` flag. A caller `-H Cookie` overrides that computed line same-origin only, and is never stored (`docs/design/identity.md` §9).

When a page can't be rendered faithfully under the current recipe — e.g. an empty SPA shell with `--js` off — frot emits a `needs` envelope rather than a silently degraded `out`.

**Bot challenges.** When a server answers with a *declared* challenge instead of the page (`cf-mitigated: challenge` or `x-amzn-waf-action: challenge` at any HTTP status, or `retry-after` on a success response), frot never reports the stand-in as the page, and the envelope gains a `challenge` block: `"challenge":{"declared":"x-amzn-waf-action","rounds":1,"passed":true}`. Without `--js` the answer is `needs:["js"]`. With `--js` frot does what a browser does unattended: it runs the challenge page's own script (which may `fetch`/XHR, including a `POST` with a text body up to 64 KiB), and if that script changed the request — typically by minting a cookie — it requests your URL once more (`rounds:1`) and gives you what comes back. If the script changes nothing, or the answer is still a challenge, you get `needs:["human"]` with `passed:false`. frot never clicks, types, submits a form, or solves a CAPTCHA. A declared challenge's script runs on its own fixed allowance — 5 s of CPU and 3 s of network, because a proof of work is CPU the server bought on purpose — and the page behind it on the ordinary 1 s + 1 s; a page that declares nothing never gets more than the ordinary budget (2026-12-21, `docs/design/js.md` §26.7). `declared` is the response header that declared it; `rounds` is the number of extra navigations (0 or 1); `passed` is whether the last one came back as something other than a challenge. **Measured 2026-11-17: this gets Amazon's home page** — `frot https://www.amazon.com/ --js --out text` returned `status:"ok"` with `challenge:{"declared":"x-amzn-waf-action","rounds":1,"passed":true}` on 11 runs of 15, from one network location — every time Amazon declared its challenge, frot passed it; the other 4 runs got a different response that declares nothing and has no text, reported as `needs:["js"]` (`docs/design/challenge.md` §11.4 has the run-by-run history, including the nulls before it). It took a real `crypto.subtle` (SHA digests, AES-GCM, HMAC — the API has since grown to the elliptic-curve and RSA algorithms, `docs/design/identity.md` §3.19) and `FormData`. reddit and Cloudflare's 403 challenge are not passed. A page whose own script asks to reload itself (`location.reload()`, or a `location` write of its own URL) after changing the request gets the same one round even though no header declared anything; the block then omits `declared`: `"challenge":{"rounds":1,"passed":true}`. **A redirect can declare a stand-in too** (2026-12-19): when your URL is redirected to a URL that holds it as a query-parameter value (`/login?next=/your/path`, `/challenge?ru=https%3A%2F%2F…`), the server kept the return address, so what it served there is not your page. That takes the same path with `"declared":"location"` — the one value of `declared` that is the redirect's header rather than the response's, so it is not in `http.headers`; compare `url.requested` with `url.final`. Without `--js` you get `needs:["js"]`; with it the stand-in's script runs and, if it changed the request, your URL is requested once more. A redirect to the real page that merely records where you came from (`/new?from=<old url>`) is reported `needs` too — ask for `url.final` directly. eBay item pages are the measured case: now `needs:["js"]` / `needs:["human"]` instead of `status:"ok"` on "Checking your browser"; **measured 2026-12-21, one run: with `--js` the listing comes back** — `status:"ok"`, `challenge:{"declared":"location","rounds":1,"passed":true}`, 11 k characters of listing text (title, price, condition); the stand-in is an Argon2 proof of work in WebAssembly, which frot now runs on the challenge allowance. **Measured 2026-12-24, 11 spaced runs from main: 10 returned the listing**; the eleventh had the proof accepted and the re-issued request refused `403` by eBay's CDN (`error.kind:"http.403"` — `challenge.passed` still reads `true`, since a bare 403 declares no challenge). The listing page's own scripts settle inside the ordinary 1 s on 7 loads in 10 and stop on `budget` otherwise; the text is there either way (`docs/design/js.md` §26.13). Exact matching rules and what is not caught: `docs/design/needs.md` §3.1. Pages that neither declare a challenge nor earn a reload are unaffected, byte for byte.

The `--css` engine is a deliberately small, dependency-free subset (type/`.class`/`#id`/`*`/attribute selectors, descendant and child combinators, `::before`/`::after`). External stylesheets are fetched best-effort — a failed fetch is skipped, not fatal. `@media` width/screen queries are evaluated against the fixed 1280×720 viewport (`@supports` is not); the CSS engine computes visibility, generated content and `text-transform` only — geometry is a separate on-demand layout derivation (Phase 3, `bboxes`).

## Where it stands

Phases 0–5 (plus the Phase 2.5 impression-fidelity pass) have landed and are verified against real pages: fetch (HTTP/2 with HTTP/1.1 fallback by ALPN, redirects and zero-delay refreshes (`Refresh` header or `<meta>`), gzip/brotli, charset detection) + HTML5 parse; all seven views, `bboxes` included; the `needs-X` taxonomy with the SPA-shell `needs-js` heuristic; the `--css` capability; Phase 3's on-demand layout; Phase 4's bounded `--js`; and Phase 5's coherent Firefox-140-esr network identity (one browser persona derives TLS, ALPN/h2, headers, cookies, `navigator` and clocks — `docs/design/identity.md`). Sub-second on real pages; the static binary is ~7.6 MB (the JS engine and TLS/h2 stack are compiled in unconditionally). The identity is **coherent, not byte-exact**: the capstone field trial (`bl-d66b`, 2026-07-21) confirmed it removes the wire self-contradictions a WAF fingerprints, but measured **no** access-gate change — the justification is coherence and TLS security maintenance.

Phase 2.5 (impression fidelity — the honest-capability-signals principle catching up with the shipped surface) closed the gaps the 2026-07 arch pass found:

- **HTTP status and headers are in the envelope.** Every network response carries an `http` block (`"http":{"status":200,"headers":[{"name":"server","value":"…"}]}`); a non-2xx response (status ≥ 400) flips the envelope to `status:"error"` (exit 1) with `error.kind:"http.<code>"` (unless it declares a bot challenge — see above — in which case it is a `needs` verdict with the status still in `http.status`) — so a 404/500/bot-challenge page is no longer reported as a successful impression. `http.headers` is a bounded, decision-relevant allowlist (`retry-after`, `cf-mitigated`, `server`, `x-datadome`, `content-type`) in wire order — the evidence that tells a bot-defence refusal from a genuine response; `set-cookie` and volatile per-request headers are never surfaced. (`file://` reads have no HTTP response, so no `http` block.)
- **A body frot cannot parse is not an impression.** The response's declared `Content-Type` decides *before* the parse whether the body is a document at all: text (`text/*`, `+xml`/`+json`, `xml`/`json`/`javascript`) is parsed; an image, PDF, font, or `application/octet-stream` is `status:"error"` with `error.kind:"parse"` (exit 1, `http` block intact, no `out`) instead of an element tree fabricated out of binary. frot never sniffs the bytes and never reads the URL extension — it behaves as if every response carried `X-Content-Type-Options: nosniff` — and a response that declares nothing (or declares nonsense) is still parsed.
- **Unimplemented surface fails honestly.** Accepted-but-unbuilt flags are rejected as usage errors (exit 2, message on stderr) naming the phase that delivers them, never silently accepted — this gated `--js` until Phase 4 built it, and `--out bboxes` until Phase 3 made it a real view (both below).
- **AX names are role-correct.** Name-from-content is restricted to WAI-ARIA `nameFrom:contents` roles (`link`, `heading`, `button`, `cell`, …, plus `term`, which Chrome names from contents though ARIA does not); container roles (`table`, `rowgroup`, `list`, …) are no longer named from their full subtree text. A `row` is named from its cells only in a `grid`/`treegrid`, as in Chrome; a plain table's row has no name.
- **Layout tables collapse in `ax`.** A `<table>` Chrome would not call a data table is demoted to `presentation`, so table-layout sites (e.g. Hacker News) surface content without `table`/`row`/`cell` scaffolding noise. It stays a table with a `role`, a non-empty `summary` or `rules`, or a `<caption>`/`<thead>`/`<tfoot>`/`<colgroup>`/`<col>`; past one cell, also with 20 rows, a `<th>`, a cell `headers`/`scope`/`abbr`/`axis`, or (two cells) a non-zero `border`. `aria-label` is no signal: Chrome leaves a labelled layout table out (`src/ax/tree.rs`).

Phase 3 (on-demand layout) added element geometry with no new flag:

- **`--out bboxes` is a real view.** It returns a flat array in reading order, one entry per rendered element — `{ "i": <source-order index>, "tag", "rect": {"x","y","w","h"}, "text": <the element's direct text | null> }`. `display:none` elements are omitted, and so is a `display:contents` element (its children are not); `visibility:hidden` are kept. `i` is source order, so it is non-monotonic wherever flex `order`/`flex-direction: *-reverse` shuffles reading order.
- **Layout is on-demand, not a flag.** `bboxes` always builds it, and is where flex `order`/`*-reverse` surface as visual reading order. Every other view skips layout entirely — `--out ax` included: like Chrome's AX tree, it stays in DOM order.
- **Viewport is 1280px, hard-coded** (no `--viewport`/`--width` knob).

Phase 4 (bounded `--js`) added the one capability that mutates the DOM:

- **Scripts run against the real arena, not a mirror.** JS holds opaque node handles; every read/write goes through a narrow (~20-op) host syscall table to the *same* `Document` every other view reads (single source of truth). `--js` runs first — before needs detection, CSS, layout, and the view — so the whole pipeline consumes the post-JS document exactly as it consumes a static one.
- **Engine: `rquickjs` (quickjs-ng), vendored C via `cc`** — no cmake/bindgen/system dep; the static musl binary holds. It runs real framework bundles (React 17 UMD + `ReactDOM.render`, Vue 3 global build, jQuery 3.7.1 settle end-to-end with zero errors).
- **Bounded and honest.** A budget-killed or partial run is reported: the envelope gains a `js` block, emitted only under `--js` — `"js":{"scripts":<executed>,"errors":<throws + unhandled rejections + refused fetches>,"settled":<loop reached quiescence within its bounds>}`. An unsettled run also names the bound that ended it — `"stopped":"budget"` (the compute budget was spent: the page is heavier than frot underwrites, so the answer is a real browser) or `"stopped":"network"` (the network deadline passed and a fetch was refused: the transport was slow, not the page). Present only when `settled` is `false`; a settled run has no bound to name. `--js-errors` adds a bounded `messages` array of `{kind, text}` detail behind that count (opt-in, additive). Post-JS the `needs-js` heuristic re-runs: a page still a shell after JS gets `needs-js` (now "needs more JS than the shim gives"). Script throws are normal web weather and do not flip `status`; only the needs detector and the transport/parse error taxonomy do.

Web components (`docs/design/js.md` §15): templates own their contents, `customElements` defines and upgrades custom elements (`class … extends HTMLElement`, lifecycle callbacks, customized built-ins), elements host shadow roots (`attachShadow`, and declarative `<template shadowrootmode>` at parse time, with or without `--js`), and every view but `dom` and `meta` reads the flat tree — shadow content where the host's children were, slotted children at their slots — as a browser renders it. Shadow styles are scoped (`:host`, `::slotted()`, adopted constructed sheets); `--out dom` writes a shadow root as the host's first child, a `template` element with `shadowrootmode`. An ordinary `<template>`'s contents are written as its `children`, as HTML serialization writes them; no other view reads them. Events stop at a shadow root and are not retargeted, and `ElementInternals` is not built (filed).

Known limitations — honest signals, not silent failures:

- **`--js` runs page scripts, ES modules included.** A `type="module"` script evaluates as a real module: relative/absolute-URL `import`s resolve and load through the once-then-frozen subfetch cache (same GET, same-origin-header, deadline/byte-pool policy as `fetch`/XHR — there is no request-count cap; work is bounded by the 1 s CPU compute budget, the 1 s wall network deadline, and a pooled 64 MiB of response bytes), and top-level `await`/dynamic `import()` settle inside those bounds. Bare specifiers have no import map, so they are unresolvable (a counted `js.errors` failure), like a browser without one — module resolution rides `rquickjs`'s `loader` feature (the `relative-path` dep it adds). `--js` is also deliberately non-interactive: no synthetic clicks/input/scroll, no script-chosen navigation (`location`/`history` writes are counted no-ops; a zero-delay `<meta http-equiv=refresh>` in the fetched markup is followed like a redirect, before any script runs, and the refreshing page's scripts are not executed), no persistence across calls (`localStorage`/`sessionStorage` are in-memory and born empty; `document.cookie` reads and writes the one per-invocation jar above — so it is *not* empty, it already holds whatever the page's own responses set, and a script's write is visible to later eligible requests, all of it dropped with the process; `indexedDB` is a coherent but stateless masquerade — present for feature detection, but with no backing store an `open()` never completes), no iframes/workers/canvas rendering. **WebAssembly runs** (2026-12-21): `WebAssembly` is Firefox 153's JavaScript API over a pure-Rust interpreter, metered by the same 1 s CPU budget and 64 MiB cap as the page's scripts — about fifteen times slower than native code, so a module that needs more is a budget stop (`stopped`), not a hang. Not built: SIMD, threads/shared memory, exception handling, GC types — a module using one does not validate, as in a browser without that feature (`docs/design/js.md` §26.6).
- **Layout is an approximation, not pixel truth.** Geometry is a structural estimate: fixed font metrics (16px font, 8px average glyph advance, 20px line-height, greedy word-wrap), the fixed 1280px viewport, and block + inline + basic flex only. Grid, floats, `position:absolute/fixed/sticky/relative` offsets, and table-layout are coerced to in-flow block/inline; box-model widths/margins/padding and flex wrap/grow/shrink and precise justify/align/gap are out (`@media` width/screen queries *are* evaluated, against the fixed viewport). There is **no `needs:["layout"]` signal** — the published approximation contract (`docs/design/layout.md` §6) is the honesty mechanism.

Next: Phase 6+ is TBD (VISION.md) — push toward more Web APIs if Phase 4 holds, or accept the ceiling and defer the long tail to a real browser.

Docs: `VISION.md` is the why and the roadmap; `ARCHITECTURE.md` is the as-built how (pipeline, contracts, decision log).

## Building

```
make install-hooks   # seat the pre-commit hook (.githooks/pre-commit)
make check           # the complete gate: size, leak-scan, fmt-check, lint, posix, cov
make setup           # install cargo-llvm-cov, needed only to run `make cov` locally
make build
make test
make fidelity-record # re-record the browser captures (needs a local Chrome and Node >= 22)
```

### The fidelity oracle

`cargo test` includes `tests/fidelity.rs`: frot's `text`, `ax`, `links`,
`forms` and `bboxes` views compared against what a real Chrome answered about
the same bytes (`docs/design/fidelity.md`). Chrome is not needed to run it —
its answers are checked in beside each page in `tests/fixtures/fidelity/`,
stamped with the Chrome version and date — and the comparison is exact:
each channel is projected onto what frot claims to produce (text → token
sequence; ax → roled, named structure; bboxes → box or no box, never a
coordinate) and must then be equal. Every remaining difference is a row in
`tests/fidelity/ledger.rs`, either a reasoned residual or an open defect by
ball id, and a row whose difference disappears fails too.

Real pages live in `tests/fixtures/fidelity/saved/`, each with its stylesheets
in a directory of its own name and its licence in `tests/fixtures/NOTICE.md`.

To add a page: write `tests/fixtures/fidelity/<name>.html` (self-contained —
the recorder refuses a page that asks for bytes outside that directory), run
`make fidelity-record`, then `cargo test --test fidelity` and disposition each
delta it prints. A page without a capture fails the suite; it never skips.

## CI/CD

GitHub Actions runs the same `make` targets as the gate (`make check`, which
the pre-commit hook has the noodlezoo builder run on the staged tree — see
AGENTS.md "The gate"), so nothing lands ungated even if the hook is skipped or
absent. No step is re-typed in a workflow; the Makefile is the one definition.

- **`.github/workflows/ci.yml`** (pull requests, and called by the release
  workflow on every push to main) — two jobs. `gates` runs `make check` (the
  line cap, the leak scan, `cargo fmt --check`, clippy `-D warnings`, the POSIX
  suite, 100% line + region coverage) and `make package` (`cargo package
  --locked`, which builds the `.crate` and compiles it from its own contents,
  then the leak scan over the files inside it; it never publishes). `artifact` runs `make posix-musl`: it builds
  the static `x86_64-unknown-linux-musl` binary, strips it, asserts the 5-15 MiB
  envelope (`scripts/check-size.sh`), runs the POSIX suite against the stripped
  file, and keeps that file as a workflow artifact.
- **The leak scan** (`make leak-scan`, a step of `make check`) is the
  disclosure gate. `scripts/leak-rules.sh` is the table of what may not be
  published — routable IPv4/IPv6 addresses, ASNs, coordinates, credentials,
  home-directory paths, emails, transcripts. Its self-test is the negative
  control: every rule must flag every line of its fixture
  (`scripts/leak-fixtures/`), and a doc carrying an address fixture must fail
  the scan.
- **`.github/workflows/release-plz.yml`** — the release pipeline, one run per
  push to main:
  1. `ci` — the whole of `ci.yml`, inside this run.
  2. The release PR — release-plz opens or refreshes a single PR that bumps
     the version and stages the `CHANGELOG.md` entry, and the workflow
     dispatches `ci.yml` on that PR's branch; the verdict lands on the PR as
     the commit status `CI`.
     **Merging that PR is the human control point.**
  3. Release, only if `ci` is green and only from the commit it judged — tag
     `v<version>`, the GitHub Release, `cargo publish` to crates.io.
  4. The binary — the `frot-x86_64-unknown-linux-musl` file `ci` built and
     tested in step 1 is attached to the Release. It is never rebuilt.

  crates.io auth is the `CARGO_REGISTRY_TOKEN` repo secret while it exists;
  the release job also holds `id-token: write`, so once a trusted publisher is
  registered for `release-plz.yml` at
  <https://crates.io/crates/frot/settings>, deleting the secret switches the
  pipeline to short-lived OIDC tokens with no edit.

`rust-toolchain.toml` pins the compiler (and the `llvm-tools-preview` component
and musl target) so local and CI agree.

## License

Dual-licensed under **MIT OR Apache-2.0**, at your option — the declaration
`Cargo.toml` carries and the one published with the crate.

The full terms are in the repository root and ship in the published package:
[`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
