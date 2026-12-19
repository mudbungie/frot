# Frames — should an iframe's `src` be loaded?

**Status: DECIDED 2026-12-18 (§7), nothing built (`bl-3169`, 2026-11-29).** Mark
asked for a design pass, not a build. This file measures, attacks five
candidate rules, sizes the engine work and recommends. §7 is the list of
rulings asked for.

**The answer in four sentences.** Loading frames is *necessary but far from
sufficient* to pass Cloudflare's Turnstile, and the measurement says frot
should not be meeting Turnstile in the first place: on medium.com and
npmjs.com a real Firefox 153.0esr is **not challenged at all**, while frot is
challenged on most runs. On a page that challenges everyone, a real Firefox
passes unattended only when it has a display, and then on 2 runs of 5; the
same Firefox run headless failed 3 of 3. So the frame tells a headless Gecko
from a headed one, and frot is much further from a headed Gecko than that.
Recommended: keep "a frame never navigates" (`js.md` §14.2), spend the next
effort on *why frot is challenged* (`bl-b53e`), and if frames are built
later, build them behind `--frames` as images were built behind `--images`.

Terms, once:

- **frame** — the document inside an `<iframe>`.
- **cross-site** — the frame's registrable domain differs from the page's
  (`challenges.cloudflare.com` inside `medium.com`).
- **managed challenge** — Cloudflare's "Just a moment…" page: a 403 with
  `cf-mitigated: challenge`. It decides per visitor whether to pass silently
  or show a checkbox.
- **Turnstile** — the widget that page embeds: a cross-site iframe from
  `challenges.cloudflare.com`.
- **interactive** — the widget has decided to want a click. frot never clicks
  (`challenge.md` §6: "CAPTCHA and every interactive gate. Out of scope — no
  input-dispatch path exists.").

What frot does today (`js.md` §14.2, quoted): *"**A frame never navigates.**
frot fetches no framed document … An iframe with a `src` therefore stays on
its initial `about:blank` forever — which is precisely what Firefox shows a
script that reads it before the navigation completes."* An `<iframe srcdoc>`
is parsed and its scripts run (`js.md` §14.4); a `src` is never fetched.

All measurements: 2026-11-25 to 2026-11-29, one machine, one egress (not
verified to be the `identity.md` §3 reference egress), frot 0.0.7 (`85c9920`).
Instruments: headless Chrome 158 over CDP; the Firefox 153.0esr rig of
`identity.md` §3.19; a throwaway frot trace build. None of it is committed.

---

## 1. Measured: iframes on real pages

Headless Chrome 158 with an ordinary desktop Chrome user-agent string, fresh
profile, 1280×720, read 10 s after `load`. One run per page. "Parsed" counts
`<iframe>` tags in the HTML as served, outside `<script>`, `<noscript>` and
`<template>`. "Final" counts top-level iframes in the DOM, shadow roots
included. "Frame requests" are the requests made inside frames that frot
would also make if it loaded them (documents, scripts, `fetch`/XHR — not
images, CSS or fonts); bytes are compressed bytes on the wire. "Longest" is
the longest single frame, first request to last response, Chrome's real time.

| page | parsed | final | no `src` | `srcdoc` | same-origin `src` | cross-site `src` | frames inside frames | frame requests | bytes | longest |
|---|---|---|---|---|---|---|---|---|---|---|
| theguardian.com/international | 0 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | — |
| bbc.com/news | 0 | 2 | 2 | 0 | 0 | 0 | 2 | 1 | 141 | — |
| edition.cnn.com | 0 | 9 | 5 | 2 | 0 | 2 | 2 | 8 | 133 kB | 359 ms |
| nytimes.com | 0 | 5 | 2 | 0 | 0 | 3 | 0 | 17 | 757 kB | 633 ms |
| amazon.com | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 1 | 185 kB | 44 ms |
| allbirds.com (a Shopify shop) | 0 | 6 | 0 | 0 | 5 | 1 | 1 | 16 | 193 kB | 328 ms |
| MDN, the `<iframe>` reference | 2 | 6 | 0 | 1 | 0 | 5 | 5 | 14 | 388 kB | 443 ms |
| docs.python.org `json` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | — |
| react.dev/learn | 5 | 5 | 4 | 0 | 0 | 1 | 0 | 10 | 844 kB | 1133 ms |
| stackoverflow.com question | 0 | 1 | 1 | 0 | 0 | 0 | 5 | 0 | 0 | — |
| w3schools.com `html_youtube` | 0 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | — |
| en.wikipedia.org article | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | — |
| medium.com (served the real page) | 0 | 3 | 2 | 0 | 0 | 1 | 2 | 3 | 29 kB | 239 ms |
| npmjs.com/package/react (served the challenge) | 0 | 1 | 0 | 0 | 0 | 1 | 10 | 8 | 2.04 MB | 2021 ms |
| dailymail.co.uk | 0 | 5 | 4 | 0 | 0 | 1 | 12 | 14 | 456 kB | 464 ms |
| forbes.com | 0 | 12 | 6 | 0 | 0 | 6 | 7 | 18 | 105 kB | 429 ms |
| weather.com | 0 | 2 | 1 | 0 | 0 | 1 | 0 | 2 | 294 kB | 131 ms |
| **17 pages** | **7** | **62** | **31** | **3** | **5** | **23** | | | | |

(ebay.com answered Chrome an error page twice and is left out.)

What the 28 frames with a `src` are:

| class | count | where |
|---|---|---|
| bot scoring and challenges (reCAPTCHA, Turnstile) | 8 | forbes 6, medium 1, npm 1 |
| payments and sign-in (Stripe, Google Pay, Shop) | 4 | cnn 2, nytimes 1, allbirds 1 |
| ads and ad measurement | 4 | nytimes, amazon, dailymail, weather |
| the site's own hidden 0×0 sandboxed helper frames | 5 | allbirds |
| live code samples (sandboxed, random hosts) | 4 | MDN 3, react.dev 1 |
| embeds a reader would look at (a map, example.org) | 2 | MDN |
| the site's own static helper | 1 | nytimes |

Findings.

1. **No frame with a `src` exists at parse time.** The 7 parsed iframes are
   MDN's two (`src="about:blank"`, pointed elsewhere by script) and
   react.dev's five (no `src`; script gives one a `src`). All 28 frames that
   load a document were inserted or pointed by a script. So "load only
   script-inserted frames" and "load all frames" are the same rule on this
   corpus.
2. **Half of all iframes (31 of 62) have no `src`** — script scratch space,
   which frot already serves (`js.md` §14).
3. **Two of 28 frames hold something a reader would look at.** The rest are
   machinery: scoring, payment, ads, helpers.
4. **Cost where frames exist (12 of 17 pages):** 1–18 extra requests and up to 2 MB per page;
   the longest frame takes 44 ms–2 s of real time. frot's whole network
   allowance is 1 s (`NET_BUDGET_MS`) and its whole compute allowance 1 s of
   CPU (`EXEC_CPU_MS`), shared by everything in the invocation.
5. **frot is already out of budget on these pages.** `frot <url> --js`, one
   run each (ebay included): of the 16 pages frot was served, 8 ended `stopped:"budget"` or
   `stopped:"network"` before any frame was loaded (amazon, ebay, MDN,
   react.dev, stackoverflow, medium, dailymail, weather). allbirds and forbes
   answered frot a bare 403. A frame would spend from an allowance the page
   has already used up.
6. **frot's own script run reaches few of these frames.** In frot's post-JS
   DOM only 6 iframes carry a `src` (nytimes 1, MDN 2 `about:blank`, react.dev
   2, dailymail 1); Chrome's has 28. Most insertions sit behind scripts frot
   does not finish.
7. **A `loading=lazy` frame below the fold is not loaded** by Firefox (§2);
   a `display:none` frame is.

---

## 2. Measured: what Firefox does with a frame

Firefox 153.0esr rig, a local page on one loopback origin, frames on the same
origin and on a second loopback address (cross-site), probe run as a page
script.

**The request for a frame's document**, in wire order (HTTP/1.1; h2 adds
`TE: trailers` last):

```
Host, User-Agent, Accept, Accept-Language, Accept-Encoding,
[Sec-Fetch-Storage-Access: none]      cross-site only
Connection: keep-alive,
[Referer]                              full URL same-origin, origin only cross-site
Upgrade-Insecure-Requests: 1,
Sec-Fetch-Dest: iframe, Sec-Fetch-Mode: navigate,
Sec-Fetch-Site: same-origin | cross-site,
Priority: u=4
```

`Accept` is the navigation's (`text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8`).
There is no `Sec-Fetch-User`. Parsed and script-inserted frames send the same
set. On the real Turnstile frame no `Referer` is sent (the embedding page
forbids it).

| fact | Firefox |
|---|---|
| parent reads a cross-site frame's `contentDocument` | `null` |
| parent reads `contentWindow.document`, `.eval`, `.frameElement`, `String(contentWindow)`, or sets `contentWindow.foo` | throws `SecurityError` ("Permission denied to access property "document" on cross-origin object") |
| what a cross-site `contentWindow` does expose (own property names, exactly) | `window, self, location, closed, frames, length, top, opener, parent, close, focus, blur, postMessage, then` |
| what its `location` exposes | `href` (write-only: reading throws), `replace`, `then` |
| its prototype | `null` |
| `contentWindow.parent === window` | `true` |
| inside the frame: `top.location.href` | throws `SecurityError` |
| inside the frame: `location.ancestorOrigins` | `[the parent's origin]` |
| inside the frame: `document.referrer` | parent's full URL same-origin; parent's origin only, cross-site |
| frame → parent `postMessage`: what the parent's listener sees | `event.origin` = the frame's origin; `event.source` = the frame's window (cross-site: the restricted object above) |
| cookies set in a cross-site frame | visible to the frame; **not sent** when the same host is then visited as a top-level page — Firefox keeps a separate jar per top-level site |
| `<iframe sandbox="allow-scripts">`, same URL origin | scripts run, but the parent sees it as cross-site (every row above applies) and its messages never matched an origin |
| response has `X-Frame-Options: DENY` or CSP `frame-ancestors 'none'` | the document is not shown; the iframe's `load` event **still fires**; `contentDocument` is `null` |
| `loading=lazy`, 5000 px below the fold | not requested; stays `about:blank` |
| `style="display:none"` | requested and run as normal |
| `load` order observed | same-origin frames first, then cross-site ones |

Not measured: parent → frame `postMessage` with a non-matching target origin
(the probe's echo never returned; the rule is the HTML standard's — the
message is dropped).

---

## 3. Measured: Turnstile

### 3.1 Who is challenged at all

| client | medium.com | npmjs.com/package/react |
|---|---|---|
| Firefox 153.0esr, headless | **200, the real page**, 2 recorded runs of 2 (one undriven, one under Marionette; a third run recorded nothing). No challenge page, no Turnstile frame. A small Cloudflare script (`/cdn-cgi/challenge-platform/…/scripts/precursor/…/main.js`) runs inside the real page, POSTs once, and a `cf_clearance` cookie is set | **200, the real page** ("react - npm"), 2 undriven runs of 2. No `cf_clearance` was set or needed |
| headless Chrome 158, ordinary user-agent string | 200, the real page, 1 run | 403 challenge, 1 run; not passed in 10 s |
| headless Chrome 158, default (`HeadlessChrome`) user-agent | 403 challenge, not passed in 10 s | 403 challenge, 3 runs of 3; not passed in 10–30 s |
| frot 0.0.7 `--js` | 403 challenge → `needs:["human"]` on **2 of 4** runs; 200 on the other 2 | 403 challenge on **5 of 5** runs; 4 ended `needs:["human"]`, 1 ended `ok`, `challenge:{rounds:1, passed:true}` — why that one passed was not traced |

**frot is challenged where the browser it imitates is not.** Same machine,
same egress, same hours. Cloudflare decides from the first request — before
any script runs — so the difference is in what frot's first request looks
like. `identity.md` already declares one such difference: frot's TLS
fingerprint is `t13d1011h2_…`, *"deliberately not the pin's `t13d1617h2_…`"*.
Which signal decides is **not measured**; `bl-b53e` asks for it.

> **Measured 2026-11-29 (`bl-b53e`, `identity.md` §3.23).** The TLS
> ClientHello first: frot's stock-rustls ClientHello is challenged on
> npmjs.com even under Firefox's exact HTTP/2 preface (4 of 4), while
> Firefox's ClientHello is never challenged whatever HTTP/2 follows it
> (0 of 32). With two stock-rustls ClientHello changes *and* Firefox's
> HTTP/2 preface, a throwaway frot was challenged 1 of 8. `Accept-Encoding`
> moved nothing. Options and a recommendation are in that section.

### 3.2 Does a real Firefox pass the frame unattended?

A page that challenges every visitor (`nopecha.com/demo/cloudflare`; its
frame announces `"mode":"managed"`), Firefox 153.0esr, fresh profile each
run, 45 s, nobody touching it. Passed means a `cf_clearance` cookie and the
real page.

| Firefox run as | passed |
|---|---|
| headless | **0 of 3** |
| headless, driven by Marionette (`navigator.webdriver` true) | 0 of 1 |
| with a display (a virtual one), nothing clicking | **2 of 5** (runs 1 and 4; the five runs were minutes apart from one egress, which may itself have lowered the later ones) |
| frot 0.0.7 | 0 of 1 (`needs:["human"]`, `rounds:0`) |

So: a managed challenge *can* pass with no click in a real, displayed
Firefox — and does not always. The identical binary without a display never
passed (0 of 4, counting the Marionette run). The frame separates the two, on the same network, within seconds.

### 3.3 What the frame does

Traced in headless Chrome (default user-agent) on npmjs.com with every listed API wrapped (the
wrapped and unwrapped runs behaved the same). Firefox's request sequence on
the always-challenged page was the same shape and sizes.

In order:

1. The challenge page loads Turnstile's `api.js` (28 kB) and appends
   `<iframe src="https://challenges.cloudflare.com/cdn-cgi/challenge-platform/h/g/turnstile/f/av0/rch/<id>/<sitekey>/light/fbE/new/normal?lang=auto" sandbox="allow-same-origin allow-scripts allow-popups" allow="cross-origin-isolated; fullscreen; autoplay; …">`
   into a closed shadow root. Box: 300×65.
2. The frame document: 222 kB compressed, one inline script of 638 kB (an
   obfuscated interpreter; its strings are encrypted, so reading it shows only
   `window.parent.postMessage({source:'cloudflare-challenge', widgetId, event:…}, '*')`
   and a `message` listener). Response headers include a CSP with
   `sandbox allow-same-origin allow-scripts allow-popups allow-forms`,
   `trusted-types … ; require-trusted-types-for 'script'`, `worker-src blob:`,
   `frame-src 'self' blob:`, plus `cross-origin-embedder-policy: require-corp`
   and `origin-agent-cluster: ?1`.
3. **Messages, both ways, all to `'*'`.** Frame → page: `init` (with
   `mode:"managed"`), `requestExtraParams`, `translationInit`, then `food`
   every 900 ms. Page → frame: `init`, an extra-parameters message carrying
   the page's own resource-timing entry for `api.js` and JavaScript stack
   traces, then `meow` every 900 ms. Each side checks `event.origin` and
   `event.source`.
4. **Its own frames and workers.** 8 child frames (7 `about:blank`, 1
   `about:srcdoc`) and **5 `Worker`s** started from `blob:` URLs.
5. **Network.** `POST …/fo/…` → 1.6 MB of further code; a `fetch` to a second
   Cloudflare host (no response recorded); a `fetch` of `…/pat/…` → 401
   (a Private Access Token offer); an image; `POST …/fo/…` → 208 kB. About
   2.0 MB compressed inside the frame, on top of ~430 kB for the challenge
   page itself.
6. **Fingerprints, counted in one run:** `canvas.getContext` 4 (2D and
   `webgl2`), `toDataURL` 1, `getImageData` 2, `measureText` 70, WebGL
   `getParameter` 36 / `getExtension` 5 (`WEBGL_debug_renderer_info` among
   them) / `readPixels` 3, `new OffscreenCanvas` 14, `new OfflineAudioContext`
   3, `new RTCPeerConnection` 1 (it listens for `icecandidate`),
   `crypto.subtle.digest` 14, `permissions.query` 4, `matchMedia` 16, `new
   BroadcastChannel` 1, `document.hasFocus` 1, 53 different `navigator`
   properties (`webdriver`, `hardwareConcurrency`, `plugins`, `userActivation`
   …), `performance.now` 537 times, and a listener on
   `__playwright_global_listeners_check__` (an automation probe).
7. **Input.** Listeners for `pointermove`, `mousemove`, `pointerdown`,
   `click`, `keydown`, `touchstart`, `pointerover`, `wheel`, `mousedown`.
8. **Verdict.** 2.4 s after the frame started, headless Chrome was told
   `interactiveBegin` — the checkbox. Nothing further happens without a click.

### 3.4 How far frot gets, and the walls after frame loading

The frame's document, fetched by frot with the frame request's headers set by
hand (`-H`; `Sec-Fetch-User` could not be removed): **200, served**. Run as a
top-level page in the trace build (so with no parent to talk to): one script,
one counted error, 425 ms wall. It read `trustedTypes` (absent in frot;
Firefox has it), `OffscreenCanvas`, `RTCPeerConnection` and `WebSocket` (all
absent in frot; Firefox has the first two), listened for `message`, opened an
`about:blank` frame, built a `PerformanceObserver`, and stopped. No POST.

If frame loading were built, the walls in the order the frame would meet them:

| wall | frot today | size |
|---|---|---|
| a real cross-site window: restricted object, `postMessage` with true origins and `source` | absent | §5, medium |
| `trustedTypes` (the frame's CSP requires it) | absent | small |
| 8 child frames | built (`js.md` §14), ~20 ms of CPU each: ~160 ms of the 1 s | — |
| ~2.4 MB of obfuscated code in an interpreter with no JIT | Chrome with a JIT took 2 s of real time | **expected to exhaust `EXEC_CPU_MS`; not measured** |
| the `POST` body size against `REQ_BODY_BYTES` (64 KiB) | not measured | — |
| **5 Workers that must actually run** | `Worker` exists and never runs (`identity.md` §11: "a constructed Worker … simply never delivers a message") | **large** — a third kind of global, `blob:` URLs, messaging |
| `OffscreenCanvas` ×14, WebGL2 `readPixels`, 2D pixels and text metrics | absent / digest-derived, not rendered (`identity.md` §11) | large, and the values must match a real Gecko on real hardware |
| `RTCPeerConnection` gathering ICE candidates | absent | large |
| whatever tells a headless Firefox from a displayed one | unknown | unknown |
| the checkbox | never (`challenge.md` §6) | out of scope |

**Honest estimate.** Frame loading alone: zero chance — the frame would stall
at workers or run out of CPU. Frame loading plus every wall above: still
unlikely, because a *real* Gecko without a display fails, and frot's canvas,
WebGL and audio values are derived, not rendered. The likely end state after
all that work is `interactiveBegin`, which frot reports as `needs:["human"]`
— what it reports today.

---

## 4. The candidate rules, attacked

Common to every rule that loads anything: frames die with the engine, so
statelessness holds; budgets are the invocation's one pair and are never
raised (`challenge.md` §7); frame content stays out of every view, `--out dom`
included, as now (`js.md` §14.3: *"Frame documents live in their own arenas
and never enter the page document"*). The last point decides most of this:
**a loaded frame cannot change an impression directly.** It can only change
what the *page's* script does next.

| rule | cost on ordinary pages | principled? | verdict |
|---|---|---|---|
| **(a) never** — today | none | Yes: a frame that has not navigated yet is a real browser state. Its failure is honest: a page waiting on a frame ends `needs:["human"]` on a challenge and is otherwise unaffected | **keep for now** |
| **(b) all frames** | On 12 of 17 pages: 1–18 requests, up to 2 MB, into budgets 8 of 16 pages have already exhausted. It contacts ad, payment and bot-scoring hosts — the same cost that made images opt-in (VISION: images are "off by default because, measured, loading images changed no `text` or `ax` impression while costing requests, budget and beacons") | Yes — it is what a browser does | Wrong default: cost on every page, no impression changed |
| **(c) only script-inserted frames** | The same as (b): all 28 measured frames are script-inserted or script-pointed | No. A browser makes no such distinction, and it saves nothing | reject |
| **(d) only during a declared-challenge round** | none | Half. It keys on the server's own declaration, as the round trip does, so it is not a vendor classifier (`needs.md` §5, `challenge.md` §6 hold). But it makes the engine behave differently by page kind — the special case `AGENTS.md` warns of — and its only customer is Turnstile, where §3 says it does not get through | reject: a mode switch bought for a wall it does not clear |
| **(e) behind a flag** (`--frames`, requires `--js`) | none unless asked | Yes: a capability flag is VISION's model, and `--images` is the precedent for "a browser does it, it costs requests, it changes no impression" | **the right shape if built** — a CLI change, so Mark's call |

Under (b) or (e): a `loading=lazy` frame is not loaded (Firefox does not load
it until scrolled to, and frot does not scroll); `sandbox` without
`allow-scripts` loads the document and runs nothing; a refused frame
(`X-Frame-Options`, `frame-ancestors`) is fetched, discarded, and still fires
`load` — all as measured in §2.

---

## 5. What a cross-site frame needs in the engine

A second realm per frame exists (`js.md` §14). Sizes are estimates.

| piece | what | size |
|---|---|---|
| the request | a new fetch `Intent` deriving §2's header set in `fetch::request::derive_headers`, pinned in the recorder like the other intents | small |
| navigation | fetch → parse → the frame's document replaced → its scripts run → `DOMContentLoaded`/`load` in the frame → `load` on the iframe. The `srcdoc` path (`js.md` §14.4) already does all but the fetch | small–medium |
| a frame's own environment | today a frame *shares* the page's origin, cookie view and storage (`js.md` §14.2 step 4). A loaded frame needs its own URL, origin, `document.referrer`, `location.ancestorOrigins`, `localStorage`/`sessionStorage` | medium |
| origin isolation | the parent must hold §2's restricted object instead of the frame's real global, and the frame the same for `parent`/`top`; `contentDocument` `null`; `SecurityError` everywhere else. Both realms share one heap, so this is fidelity, **not a security boundary** — say so | medium |
| `postMessage` with origins | `message.js` delivers already; add the target-origin check, the sender's real `origin`, and `source` as the restricted object | small |
| cookie partitioning | **no mechanism needed.** Firefox keys third-party cookies by the top-level site. One frot invocation has exactly one top-level site, so there is exactly one partition: the per-invocation jar already is it. Only the `Sec-Fetch-Storage-Access: none` header is new | none |
| `sandbox` | the attribute and the response's CSP `sandbox`: no `allow-scripts` → run nothing; no `allow-same-origin` → an opaque origin | small–medium |
| `X-Frame-Options`, CSP `frame-ancestors` | two response headers; refuse the document, fire `load` | small |
| `load` for every frame | also closes `js.md` §14.4's first residual ("No `load` event") | small |
| nesting | frames in frames (Turnstile: 8). Needs a depth bound; each realm costs ~20 ms CPU | small |
| Workers that run | not a frame feature, but Turnstile needs it | large, separate |

Frame loading itself — everything but Workers — is roughly four medium balls.

---

## 6. Recommendation

**Do not build frame loading now.** Staged; each stage stands alone.

- **Stage 0 — find out why frot is challenged (`bl-b53e`).** Firefox gets
  medium.com and npmjs.com with no challenge; frot does not. Measure which
  request signal decides. This moves no boundary, costs no new request class,
  and is the only path on which the real browser itself succeeds. Test: the
  challenge rate on the two sites, frot against the rig, same hour.
- **Stage 1 — only if Mark wants frames for their own sake: `--frames`,
  same-origin.** The request intent, navigation, the frame's own environment,
  `load`, `sandbox`, the refusal headers, the lazy rule. Test: local fixtures
  against §2's table. Value: pages whose own helper frames gate their content.
- **Stage 2 — cross-site.** The restricted window object and `postMessage`
  origins. Test: two loopback origins, against §2. Value: pages that wait on a
  message from a payment, consent or scoring frame.
- **Stage 3 — not recommended.** Workers, `OffscreenCanvas`, WebRTC and
  rendered canvas/WebGL, to chase Turnstile. Each is a general Web API and
  could be filed on its own merits; none should be built *for* Turnstile.

**What this does not solve.**

- Turnstile, with or without frames (§3.4).
- Any interactive gate.
- Budgets: a frame spends the page's one allowance; nothing is raised.
- Frame content in the output. A browser's accessibility tree includes
  same-origin frame content; frot's views would still show none.
- Why one npm run in five passed its challenge with no frame at all.
- The two embeds a reader would actually look at (§1): loading them changes
  no view either.

---

## 7. Rulings — all four accepted (Mark, 2026-12-18, `bl-3620`)

Mark's answer to the four questions below, as recommended: *"yeah."*

1. **Keep "a frame never navigates" for now?** Recommended: yes. **Ruled:
   yes** — `js.md` §14.2 stands; frot fetches no framed document.
2. **Do Stage 0 first?** Recommended: yes (`bl-b53e`). **Ruled: yes.** Stage
   0 has since reported: the deciding signal is the TLS ClientHello
   (`identity.md` §3.23), and the byte-exact ClientHello of `identity.md`
   §16 is the work it led to.
3. **If frames are ever built, which rule?** Recommended: (e) `--frames`,
   never by default, never switched on by a declared challenge. **Ruled:
   (e)** — a `--frames` capability flag that requires `--js`.
4. **Do frames stay out of every view if built?** Recommended: yes, until a
   page is measured where a reader's content lives only in a frame. **Ruled:
   yes.**

Nothing is built by this ruling. Stage 1 (§6) stays unfiled until Mark asks
for frames for their own sake.
