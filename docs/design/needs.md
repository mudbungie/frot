# Needs — capability-gap detection and honest reporting

Design landed 2026-07-19 (bl-6d75, bl-e22e; supersedes the bl-6bb5 element
guard). This is the working-out of VISION principle 5:

> When a page can't be rendered faithfully under the current capability
> recipe, return a clear, structured `needs-X` signal. Never silently
> produce a degraded result that looks complete.

## 1. The contract

`status:"needs"` with `needs:[...]` means: **this recipe cannot render this
page.** Each member names the missing capability. `js` and `css` are recipe
flags the caller can add; `human` is the capability past the end of the flag
list — no frot recipe will render this, so the honest advice is "escalate out
of frot".

> **`human` redefined 2026-07-22 (`bl-017a`) — the old wording was itself a false
> signal.** This paragraph previously read: *"`human` is the capability past the
> end of the flag list — **the page demands interactive verification that no frot
> recipe will ever provide**, so the honest advice is 'escalate out of frot'."*
> **The ball's argument is confirmed, with one correction.** For Amazon's AWS WAF
> challenge (§3, `identity.md` §3.9) *both halves of that sentence are false*: no
> interactive verification is demanded — a human browsing there passes it with
> zero involvement and never learns it happened — and a recipe change *does* help.
> Telling a caller "escalate to a person" about a gate a browser clears silently
> is exactly the class of defect VISION principle 5 forbids, one layer above the
> one `bl-7e34` just fixed.
>
> The correction to the framing: the *status* was never a lie — "this recipe
> cannot render this page" was true — the **taxonomy member** was. So `human` is
> not deleted or replaced; it is narrowed to what it can honestly carry:
>
> **`human` = no recipe frot offers renders this, *and frot has already tried the
> automatable route*.** It no longer asserts that a person is required before
> anything was attempted. Concretely (`challenge.md` §5.2): a declared challenge
> with `--js` **off** is `needs:["js"]`, because adding the flag genuinely helps;
> with `--js` on and the challenge unpassed it is `needs:["human"]` — the same
> spelling, now **earned**, with `challenge:{passed:false}` as the evidence. No
> new `needs` kind and no new envelope shape, the same result `bl-7e34` reached.
> *(Proposal awaiting Mark's sign-off; the shipped behaviour is the superseded
> wording until the challenge design lands.)*
>
> **Landed 2026-11-17 (`bl-15ff`; signed off by Mark the same day).** The
> narrowed meaning is now the shipped behaviour: a declared challenge without
> `--js` is `needs:["js"]`; `needs:["human"]` is reported only after the page's
> own script ran and did not earn the page. Both carry the envelope's
> `challenge` block (`challenge.md` §5.1).

`needs` is not an error. The transport succeeded and frot did its job; what
it refuses to do is present a placeholder as the page. Exit code stays 0,
the `http` block still reports the raw transport outcome.

## 2. Two detectors, one taxonomy

The 2026-07-19 field trial surfaced two false-`ok` classes with the same
shape — a body that is structurally present but carries no impression of
the real page:

- reddit's bot-challenge interstitial served at HTTP **200** (bl-6d75), and
- telegram's 49-empty-element SPA scaffold with zero text (bl-e22e).

They resolve to the same *reporting* (`status:"needs"`) but rest on facts
different in kind, and neither detector can substitute for the other:

| | fact | detector | signal |
|---|---|---|---|
| bl-6d75 | **transport**: the server declared the response a stand-in | response headers, pre-parse | `needs:["human"]` |
| bl-e22e | **document**: the post-recipe DOM carries nothing renderable | DOM walk, post-JS | `needs:["js"]` |

The reddit interstitial *has* text ("Reddit - Please wait for
verification"), so no content test catches it without a magic length
threshold — exactly the fragile string-adjacent classifier this design
refuses. The telegram scaffold sends no deferral header, so no transport
test catches it. One mechanism for both would have to be a body-shape
classifier of challenge pages, which is fragile. Two detectors, one
honest spelling family.

## 3. Transport: declared deferral → `needs:["human"]` (bl-6d75)

A challenge interstitial is not sniffed from body copy. It is recognized
only when **the server itself declares the response is not the resource** —
in a header of that response (the three below), or, since 2026-12-19
(`bl-5019`), by the redirect that led to it (§3.1):

- **`Retry-After` on a success (< 400) response.** RFC 9110 §10.2.3
  defines `Retry-After` for 503 and 3xx responses; on a 2xx it is the
  server saying "this body is a stand-in, come back". reddit's challenge
  answers `200` + `retry-after: 0` (observed 2026-07-19). Any value
  counts; the declaration is the header's presence.
- **`cf-mitigated: challenge`** — Cloudflare's documented marker for a
  challenge response, honored at any status < 400 (at ≥ 400 the existing
  error flip already reports honestly).
  > **Superseded 2026-11-20 (`bl-a7c5`).** A vendor declaration
  > (`cf-mitigated: challenge`, `x-amzn-waf-action: challenge`) is honored at
  > **any** status — Cloudflare serves its challenge at 403, and a browser runs
  > it regardless. `Retry-After` still declares only below 400. The rule and
  > every verdict corner: `challenge.md` §11.5.
- **`x-amzn-waf-action: challenge`** (added `bl-7e34`, 2026-07-22) — AWS
  WAF's documented marker, the same declaration in a different vendor's
  spelling. Measured on `www.amazon.com/`: HTTP **202** +
  `x-amzn-waf-action: challenge` + `server: CloudFront`, body an AWS WAF
  `challenge.js` loader (`window.gokuProps`) carrying no rendered text.
  Both vendors reuse their header for non-deferral actions (`block`,
  `count`, `captcha`), so **only the literal `challenge` value declares**;
  an unmeasured value is not given an invented verdict.

  This is the fix for the "Amazon 202 is mislabelled `needs:["js"]`" defect
  (`identity.md` §15 item 2). It needed **no new `needs` kind and no new
  envelope shape**: the premise that the 202 was an *undiagnosable* withheld
  body was simply wrong — the server declares the reason in a header, in
  exactly the shape §3 already recognizes. Before the fix the starvation
  detector (§4) saw a text-free body with scripts and said `needs:["js"]`,
  which is a lie — no recipe change renders a page the origin refused to
  serve. `human` subsumes, per the precedence rule below.

Semantics:

- **Fires pre-parse and view-independent**, mirroring the `status >= 400`
  flip beside it in `run.rs`: a `--out dom` of an interstitial is an
  impression of the placeholder presented as the page, so every view
  flips. No `out`, no `js` block — nothing ran.
- **A declared challenge's scripts are not executed.** `run.rs` returns at
  the declaration, pre-parse, so nothing on the challenge page runs.

  > **Amended 2026-07-22 (`bl-017a`) — `docs/design/challenge.md`, proposal
  > awaiting sign-off.** The bullet above is the shipped behaviour. Under that
  > design the sequence becomes: a declared challenge with `--js` off →
  > `needs:["js"]`; with `--js` on → the page's *own* challenge script runs in
  > the existing sandbox, and **iff it changed the request frot would now send**
  > (the per-invocation cookie jar differs — `bl-6dad`) the original navigation
  > is re-issued, at most `CHALLENGE_ROUNDS = 1` time. Success is `ok` plus an
  > additive `challenge` block; failure is `needs:["human"]` plus
  > `challenge:{passed:false}`.
  >
  > **This detector does not grow capabilities either way.** §3's job is
  > unchanged — recognize a *server's own declaration*, from headers, pre-parse.
  > What changes is only what `run.rs` does *with* that verdict. The declaration
  > remains the sole recognition mechanism, and no body-copy or vendor-algorithm
  > knowledge enters here or anywhere else. The jar-delta precondition means an
  > identical request is never re-sent (`challenge.md` §4.1).
  >
  > **As built 2026-11-17 (`bl-15ff`).** The two bullets above ("fires
  > pre-parse … No `out`, no `js` block — nothing ran" and "a declared
  > challenge's scripts are not executed") are **superseded** for `--js`: the
  > challenge document is parsed and its scripts run, so its `needs:["human"]`
  > carries a `js` block. They still describe the no-`--js` case exactly, whose
  > verdict is now `needs:["js"]`. Still true in both: every view flips, and no
  > `out` is ever produced from a challenge document. `needs::challenge` now
  > returns the **name** of the declaring header (for `challenge.declared`)
  > instead of a bool; what it recognises is unchanged. The precondition as
  > built compares the *request*, not the jar (`challenge.md` §4.1 note).
- **Precedence over starvation**: a challenge page may also be starved,
  but `needs:["js"]` would be a lie there — no recipe change helps a page
  the origin refused to serve. `human` subsumes.
  > **Superseded 2026-11-17 (`bl-15ff`).** `needs:["js"]` is now the *true*
  > verdict for a declared challenge fetched without `--js` — the recipe change
  > does help, because `--js` runs the challenge. The declaration still takes
  > precedence over the starvation heuristic: the verdict comes from the
  > header, never from the challenge body's text.

Why `needs:["human"]` and not `error.kind:"http.challenge"`:

- Nothing failed. The transport succeeded and a well-formed document
  arrived; an `error` envelope would misstate the operation.
- `error.kind` HTTP kinds mirror real status codes (`http.404`);
  `http.challenge` would break that convention for a response whose code
  was 200.
- The honest statement is "this recipe cannot render this page" — the
  `needs` contract verbatim. A challenge arriving at ≥ 400 keeps its
  existing honest spelling, `error.kind:"http.<code>"`. *(Superseded
  2026-11-20, `bl-a7c5`: a vendor-declared challenge at ≥ 400 is a `needs`
  verdict like any other declared challenge, with the status in `http.status`;
  only an undeclared ≥ 400 is `http.<code>`.)*

Accepted residuals, stated rather than papered over:

- A server that sends `Retry-After` with a genuine 2xx page is out of
  spec usage and gets flagged; false `needs` is the cheap direction
  (bl-6bb5's policy: false `ok` is worse, the primary consumer can always
  escalate and look).
- An undeclared 200-challenge with no deferral header falls through to
  the starvation detector if its body is starved, and otherwise passes as
  `ok`. That residual is the price of refusing a body-copy classifier.
  > **Narrowed 2026-12-19 (`bl-5019`, Mark's ruling: option c).** A stand-in
  > reached by a redirect that kept the return address is declared (§3.1) and
  > no longer passes as `ok`. What still passes: a stand-in served at the
  > asked URL itself with no declaring header, and every shape §3.1 lists
  > under "not caught".

**One capture, surfaced (`bl-acec`).** `challenge` reads
`FetchResult::headers`; the envelope's `http.headers`
(`src/envelope/http.rs`) exposes an allowlisted slice of *that same*
capture, so the evidence behind this signal is observable and the two
cannot disagree — the declaring header (`retry-after` / `cf-mitigated`) is
inside the allowlist, so it is always surfaced. The allowlist is bounded to
the headers a caller or `needs` uses to tell a bot-defence refusal from a
genuine response: `retry-after`, `cf-mitigated`, `server`, `x-datadome`,
`x-amzn-waf-action`, `content-type` (provenance: `identity.md` §3.7 —
reddit's `server: snooserv`, g2's `x-datadome: protected` + `server:
cloudflare`, Amazon's `x-amzn-waf-action: challenge`).
`set-cookie` (cookie jar's, `bl-6dad`) and volatile per-request headers
(`date`, request/trace ids) are excluded so goldens stay deterministic
(`identity.md` §12). This surfaces the evidence; it does not change the
`needs` verdict. The reclassification it unblocked landed separately
(`bl-7e34`): Amazon's 202 is now `needs:["human"]`, keyed on the
`x-amzn-waf-action` declaration above, not on `server: CloudFront` — a CDN
name is not a refusal, and keying off one would flag every genuine page
CloudFront serves.

### 3.1 A redirect that keeps the return address (`bl-5019`, 2026-12-19)

Ruled by Mark 2026-12-19 (`bl-5019` option c). Measured shape (`bl-c7ad`,
2026-12-18): `GET /itm/<id>` on eBay answers `307`, `location:
/splashui/challenge?ap=1&appName=orch&ru=<the item URL, encoded>&iid=…`; that
URL answers `200` "Checking your browser before you access eBay." with no
declaring header. frot reported it `status:"ok"`.

**The rule.** When a navigation comes to rest on a URL that holds, as a
query-parameter value, a URL it was asked for on the way there — the caller's
URL, or a URL that request was redirected through — the server has declared
the response a stand-in for that URL: it kept the return address. The
response takes the declared-challenge path unchanged
(`challenge.md` §12), with `challenge.declared: "location"`: without `--js`
`needs:["js"]`; with `--js` the page's scripts run and, if they earn the
round, the URL stood for is asked once more; an answer that is not a stand-in
again is the page (`passed:true`), otherwise `needs:["human"]`,
`passed:false`.

It is a transport fact like the three headers: two URLs compared, no body
copy, no site name (`src/needs/standin.rs`, `needs::stood_for`).

**Decided, with the reason for each.**

- **"Comes to rest" is after refreshes too.** A response that declares a
  zero-delay refresh is a redirect hop (`src/refresh.rs`), not a landing, so
  it is followed first and never judged. A cookie check that redirects out
  and refreshes straight back (`/a` → `302 /check?ret=/a` → refresh → `/a`)
  is therefore the page, as before, with no `challenge` block.
- **Below 400 only.** From 400 up the answer is already honest
  (`error.kind:"http.<code>"`, never `ok`), and no redirect-declared stand-in
  has been measured running a script there. A vendor header at 400 or above
  still declares (`challenge.md` §11.5).
- **Every redirect status counts — 301 and 308 too.** The ball offered
  narrowing to 302/303/307. Refused: "moved for good" describes the mapping,
  not what is served at the target; the false-`needs` shape below
  (`/new?from=<old>`) is as likely behind a 302, so narrowing would not
  remove it; and it would reopen false `ok` — the expensive direction — for
  every stand-in behind a 301. A refresh hop has no status at all.
- **A URL redirected through counts, not only the caller's.** The ball said
  "the caller's URL". But `http://` → `https://` → `www.` and then the gate
  keeps the *last* spelling as the return address; matching the caller's
  spelling alone would report `ok` for the same stand-in under a trivially
  different spelling of the URL. `FetchResult::via` carries the hops.
- **`declared` names a header of the response first.** If the stand-in also
  carries `retry-after`/`cf-mitigated`/`x-amzn-waf-action`, that is the name
  — it is in `http.headers` — and existing envelopes are unchanged.
  `location` is the name only when nothing on the response declares.

**How a value is read** — as the server that wrote it would read it back:

| question | answer | why |
|---|---|---|
| percent-decoding | once, as `application/x-www-form-urlencoded` | that is the server's own query parser |
| absolute value (`ru=https%3A%2F%2F…`) | compared as it stands | it names the URL outright |
| value starting `/` (`next=/itm/1`, `//host/p`) | resolved against the final URL | where the stand-in's server would send it |
| any other relative value (`q=shoes`) | never a URL | it is an ordinary value; resolving it would make every search term a path |
| scheme and host case, default port, empty path | one URL | the `url` parser's equality, the same one `challenge.md` §12.2 uses |
| fragment, on either side | ignored | no server ever sees one |
| trailing slash, changed or reordered query | a different URL | they are different resources |

**Not caught** (each is `ok` or the starvation verdict, as before):

- the return address encoded twice, or nested inside another parameter's URL
  (`/sso?to=%2Fgate%3Fru%3D…`); held in the path or the fragment; held as
  part of a value (`state=x|<url>`), base64, or a server-side session;
- a return address that is not the URL asked: a trailing slash added,
  tracking parameters added or dropped, a path-only value on a different
  host than the one asked;
- a caller's query the server did not encode (`ru=<url>?a=1&b=2` is cut at
  the `&`);
- a refresh hop followed by a redirect that keeps the refreshed-to URL (only
  the caller's URL and the current request's own redirects are compared);
- a stand-in served at the asked URL itself.

**Gets wrong — false `needs`, the accepted cheap direction** (the policy
quoted under "accepted residuals" above: false `ok` is worse): a redirect to
the real page that records where the visitor came from
(`/new?from=<old url>`, a locale redirect `/en/x?redirected_from=/x`). The
caller sees `url.requested` and `url.final` and can ask for `url.final`
directly, which no redirect answers.

Login walls (`/login?next=<url>`), consent and age gates
(`?continue=<url>`) have this shape and are stand-ins: `needs` is true for
them. None is measured; eBay is the one live shape.

Pinned: `src/needs/standin/tests.rs` (one fixture per row and per "not
caught" line), `src/run/standin_tests.rs` (the envelope for each way it
ends, offline).

## 4. Document: content starvation → `needs:["js"]` (bl-e22e)

Supersedes bl-6bb5's `no text AND ≤ 3 elements` guard. The element count
was a proxy for the real fact and the proxy leaked: a lone mount `<div>`
and telegram's 49-element scaffold are the *same fact* — nothing
renderable — differing only in how much furniture the shell ships. Test
the fact directly:

One walk over the body with chrome (`header`/`footer`/`nav`/`aside` — see
the scope rule below) and never-rendered subtrees
(`script`/`style`/`noscript`/`template`, plus anything this recipe does not
render) set aside collects two content signals:

- **text** — any non-whitespace text node;
- **label** — any element carrying a non-empty `alt` or `aria-label`:
  content a non-text view can express without text.

Starvation is **view-sensitive**, because views differ in what they can
carry:

- `text` is starved without **text** (`alt`/`aria-label` never reach the
  text view);
- `ax` / `links` / `forms` are starved without **text or label**.

Preconditions unchanged from bl-6bb5: scripts must be present, and the
check re-runs on the post-settle DOM under `--js`, so `needs:["js"]`
means "needs more JS than the shim gives" (VISION Phase 4). There is no
element count.

### 4.1 Non-rendered text is not content (`bl-eeb4`, 2026-08-11)

Two live shells returned `ok` on an empty mount because fallback copy no
browser paints was counted as body content: a deploy console's `<div hidden>`
holding "Opens in a new tab", and a task app's CSS-hidden "could not load the
required files" panel. Both are the false-`ok` direction §1 refuses, from one
missing invariant — the walk had no notion of *rendered*.

The invariant has one home and every consumer reads it there. The HTML UA
rule `[hidden] { display: none }` (author-overridable) now lives in the
cascade's UA-implicit `display` step (`layout.md` §2), which is what already
feeds `--css` text, the AX tree and geometry — so those three drop hidden
subtrees without knowing this rule exists. The starvation walk asks the same
question, against whatever oracle the **recipe** provides: under `--css` the
cascade (author rules, inline `style=`, and the UA rule folded into one
`display`); without it, the document's own `hidden` attribute, the only
visibility fact a recipe with no CSS has. The raw no-`css` views are
unchanged: `--css` still means "apply author CSS", and a `text` dump without
it stays a source-order dump.

**Chrome is scoped, not tag-named.** Excluding every `<header>`/`<footer>`
swallowed rendered apps: TodoMVC live renders `<section id=root><header><h1>
todos</h1>…</header></section>` and parks its `<main>`/`<footer>` behind
`hidden` until a todo exists, so with hidden text no longer propping it up the
page read as starved — a *false* `needs`, the very regression `bl-3a36`
fixed. HTML-AAM already draws the line: `<header>` is the page `banner` and
`<footer>` the `contentinfo` **only when no sectioning element**
(`article`/`aside`/`main`/`nav`/`section`) scopes it; a scoped one is that
section's own heading or byline, i.e. content. So `header`/`footer` are chrome
at page scope only, while `nav`/`aside` (landmarks wherever they sit) are
chrome unconditionally. The canvas-shell fixture — a body-level `<header>`
masthead over an empty `#root` — still flags, unchanged.

### 4.2 Concealed by a parent, not by itself (`bl-74a6`, 2026-08-11)

§4.1's oracle answers "is this node rendered", and `[hidden]` was only the
half of that question a node answers about *itself*. The other half is
structural: a `<details>` without `open` renders its first `<summary>` and
nothing else, so its disclosure body is copy no browser paints until someone
clicks — and frot never clicks (`js.md` §11, non-goals). Live repro
2026-08-11: the GOV.UK Design System's `/components/details/` page emitted
both closed disclosure bodies under `--css --out text`, and `--out bboxes`
emitted their paragraphs as zero-sized entries. A zero-sized entry is not an
omission: `bboxes` is defined as one entry per *rendered* element.

Same shape as §4.1, so the same two seams and no third: the fact has one home
(`dom::Document::concealed`), the cascade folds it into `display`
(`layout.md` §2) and every `--css` consumer inherits it, and this walk asks the
same question of whichever oracle the recipe has. Two differences from
`[hidden]` are load-bearing and both are properties of *where the skipped box
is*, not of this detector: it is **not author-overridable** (the box belongs to
the `<details>`), and it reaches **text nodes**, since `<details><summary>Q
</summary>A</details>` gives the `A` no element to hang the rule on. The walk's
render check therefore sits above the element/text split rather than inside the
element arm.

**A second parent rule, and the one line that separates them (`bl-0f83`).**
A `<video>`/`<audio>` renders *none* of its children: HTML defines its contents
as **fallback** for a user agent that does not implement the element, not as
copy shown when playback is idle or a source fails. Live repro 2026-08-11:
`https://www.w3.org/` under `--css --out text` emitted "Sorry, your browser
does not support embedded videos", and the AX tree exposed it too, while Chrome
at 1280×720 paints a 500×281 replaced box and exposes neither — unchanged with
JavaScript off. frot implements the element and presents a Firefox persona, so
emitting its fallback describes a different page.

It rides `dom::Document::concealed` beside the `<details>` rule, but the fact
itself lives in `tags::renders_children`, and that placement is the difference:
media fallback is a **content model** fact, not a UA *stylesheet* one, so no
cascade is needed to see it and `--css` is not what makes it true. It therefore
also holds in the raw views, which read it in the recipe-independent skips they
already keep for `<script>`. `[hidden]` is an attribute rule and stays
cascade-gated; this is what the markup means. The `<details>` half is document
*state* rather than a declaration, so it needs no cascade either, and every
content view now carries it in every recipe (`layout.md` §2.3 states all four
rules side by side).

The "holds in every recipe" claim was nonetheless false as first landed, in
three walks — see the `bl-0aaf`/`bl-d470` correction below.

**The audit of the rest of the class (`bl-e79a`).** `<object>`/`<canvas>`/
`<picture>` were left out of `bl-0f83` pending evidence. Measured 2026-08-11
against Chrome 139 headless at 1280×720, reading `body.innerText`,
`Range.getClientRects()` per text node, and `Accessibility.getFullAXTree`:

| markup | painted | in AX |
|---|---|---|
| `<canvas>x</canvas>` | no | **yes** (`StaticText "x"`) |
| `<iframe>x</iframe>` | no | no |
| `<object data=ok.png>x</object>` (loads) | no | no |
| `<object data=404.png>x</object>` | **yes** | **yes** |
| `<object data=ok.png type=unsupported>x</object>` | **yes** | **yes** |
| `<object>x</object>` (no `data`, no `type`) | **yes** | **yes** |
| `<object type=image/png>x</object>` (no `data`) | no | no |
| `<picture>x<img alt=a></picture>` | **yes** | **yes** |

Three different answers, so three outcomes:

- **`<canvas>` joins the set, but only for paint.** Its fallback content *is*
  its accessible sub-tree, so the page must lose it and the AX tree must keep
  it. One boolean could not say that, so `dom/conceal.rs` now answers two
  questions — `unpainted` (no box) and `concealed` (no box *and* no AX node),
  the strict subset the cascade folds into `display:none` (`layout.md` §2.1).
  Repro before the fix: `<canvas>Your browser does not support canvas.</canvas>`
  came out as body text under `--css --out text` and as a sized `bboxes` entry.
- **`<object>` is deliberately unchanged.** Chrome paints its fallback exactly
  when the resource does not become the element's box, which turns on the fetch
  result, the sniffed MIME type and plugin support. frot never fetches
  `<object data>`, so it cannot know which row it is looking at, and guessing an
  outcome would be inventing state. Leaving the fallback rendered reports the
  copy the document actually carries.
- **`<picture>` is deliberately unchanged** — not fallback at all. Its
  `<source>` children are void configuration and the `<img>` *is* the rendered
  element; text sitting directly inside a `<picture>` paints and is exposed like
  text in a `<span>`, which is already what frot does.

Two residuals of `bl-0f83` fell out of the same audit and are fixed here: the
inline collector measured a *text* node's width without asking whether it
rendered, and `views::bboxes`'s `text` field read direct text nodes raw — so a
`<video>`'s fallback prose still sized and captioned the replaced box. Both gates
now sit above the element/text split, where the `<details>` walk already put
theirs.

`needs` asks the *paint* question (`unpainted`), not the cascade's: a page whose
only body copy is canvas fallback paints nothing, so the `text` view honestly has
no impression, and `needs: js` is literally right — a canvas has no content
until a script draws one.

**The correction the claim needed (`bl-0aaf`, `bl-d470`).** "Holds in every
recipe" was a claim about the *views*, and a view is not a walk. Three walks
iterated `node.children` directly and each re-derived what was excluded:

- `ax::tree` asked `concealed`; `ax::name::contents` (accname §2F) did not, so
  `<a><video>Sorry, your browser does not support embedded videos</video></a>`
  came out as `link` named from the fallback prose without `--css` and `link`
  named `null` with it. The node was cut from the AX tree while its text still
  named the tree (`bl-0aaf`).
- `views::text` asked the fallback *tag* half and left the closed-`<details>`
  half to the cascade, so a disclosure emitted its body without `--css` and not
  with it (`bl-d470`).

In every case the cascade had been covering for the gap by spelling the same
fact a second time as `display:none`, which those walks did check — which is
why each looked recipe-dependent when nothing about it was.

That shape is what produced the bugs, so the fix is not more callers. Each
query gained an accessor — `Document::painted_children` for `unpainted`,
`Document::ax_children` for `concealed` — and every child traversal goes
through one, so the walks agree by construction rather than by remembering
(`layout.md` §2.2). Chrome 139 names that video link "Unable to play media." —
its own UA string for the player, never the fallback; frot invents no UA
strings, so `null` in both recipes is the honest answer. Chrome's
`body.innerText` for a closed disclosure is its summary alone. And the canvas
counterpart is the same machinery letting content *through*:
`<a><canvas>CANVAS_FALLBACK</canvas></a>` is named "CANVAS_FALLBACK" in Chrome
and in frot, in both recipes, because `ax_children` and `painted_children`
disagree there by design.

**The same seam pointing the other way, now closed (`bl-c0a4`).**
`views::text` skipped `<svg>` and `<math>` outright, but Chrome paints and
exposes their text: `<svg><a href=/x><text>SVG_LINK_TEXT</text></a></svg>`
yields a real client rect, an `innerText` line, and `link "SVG_LINK_TEXT"` in
the AX tree — and frot's own `ax` and `bboxes` views already agreed, so `text`
was the outlier among frot's own views. Omitting text a user *does* see is the
same VISION-5 violation as emitting text nobody sees, and the strongest evidence
for the fix was frot's own disagreement with itself.

The fix was subtraction plus what the subtraction exposed. The two entries went;
the elements Chrome measures at **zero rects and absent from `innerText`** got
their own entries, since the blanket skip had been covering for them: SVG
`<title>`/`<desc>`/`<metadata>` and MathML `<annotation>`/`<annotation-xml>`.
The `<title>` entry is one rule covering two things — the SVG tooltip and the
HTML `<head>` document title, which `--out text` had been emitting all along
and Chrome keeps out of `innerText` at every root.

Line structure came out of the same measurement rather than an assumption.
Chrome computes `display: block` for SVG `<text>` and `<foreignObject>` and
`display: block math` for every MathML element that carries text, while `<svg>`,
`<math>`, SVG `<a>` and `<tspan>` compute `inline`. So `<text>Jan</text>
<text>Feb</text>` is `"Jan\nFeb"` and `<text>A<tspan>B</tspan>C</text>` is
`"ABC"`. Those names went into `tags::BLOCK_TAGS` beside the HTML ones —
the same set the cascade reads for UA-implicit `display`, which is exactly what
Chrome is reporting — rather than into a second list that would drift from it.
`<foreignObject>` content needed nothing: it is ordinary HTML and reads as such
once the blanket skip is gone.

Two measured residuals, deliberately not modelled: SVG `<switch>` conditional
processing (Chrome renders the first child whose `systemLanguage`/`requiredX`
tests pass and gives the others zero rects; frot emits all of them), and
Chrome's MathML italic transform (`<mi>p</mi>` paints `𝑝`, U+1D45D) — frot
reports the source character, since inventing a glyph substitution is not
reading the document.

Accepted residuals:

- A zero-text image gallery (labeled images, scripts present) flags
  `needs-js` on the `text` view even though JS would not add text —
  persistent false `needs`, cheap direction, and the `ax` view reads it
  honestly via labels.
- A body of only unlabeled graphics flags on every content view. Such a
  page is equally invisible to the AX tree, so "no impression under this
  recipe" remains the honest report.

## 5. What this deliberately does not do

- No body string-matching ("Please wait…", vendor page titles). Copy
  changes per site and per locale; declarations and structure do not.
- No challenge solving, token computation, or form submission — the
  detector recognizes a declaration and reports it; it computes nothing.
  > **Amended 2026-07-22 (`bl-017a`), proposal awaiting sign-off.** Still true
  > **of this detector**. What moved is elsewhere — `run.rs` may now hand a
  > declared challenge to the *page's own* script rather than exiting pre-parse
  > (`challenge.md` §4.2). frot still performs **no token computation of its
  > own** and ships **no vendor algorithm**: the page computes its token, as it
  > does in a browser. The top-level navigation stays GET (`challenge.md`
  > §2–§3).
  >
  > **Landed 2026-11-17 (`bl-15ff`).** As amended. "No form submission" holds
  > as written and is pinned by test: the one request with a body frot can send
  > is a POST a page script issued itself through `fetch`/XHR.
- No text-length thresholds. A 37-character page and a 37-kilobyte page
  are both either declared stand-ins or they are not.
- No new flags. Both signals ride the existing `status`/`needs` shape;
  the envelope grows one enum member (`human`), nothing else.
