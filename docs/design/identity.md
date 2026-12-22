# Network identity — one profile, derived everywhere

Living design for `bl-abe5`. Authority for the eight implementation siblings
(`bl-5191`, `bl-20ec`, `bl-abca`, `bl-6dad`, `bl-3972`, `bl-e707`, `bl-08f6`,
`bl-d66b`). Where this doc and the code disagree, fix whichever is wrong and say
so here — `~/AGENTS.md`: *never assume any doc is correct*.

## The one-sentence shape

Every fact a server can observe about who frot is — TLS ClientHello, ALPN, HTTP
version, header names/order/values, cookies, `navigator`, clocks — is **derived
from one `BrowserProfile` constant**, and frot **genuinely negotiates everything
it advertises**. It is not, and under frot's hard constraints cannot be,
byte-identical to Firefox.

> **Superseded 2026-12-01 (`bl-29b5`, §16); built 2026-12-21 (`bl-b225`).**
> Mark, on `bl-c4c8`: *"I think we just gotta do the fork of the library."*
> frot's TLS ClientHello is Firefox 153 ESR's byte for byte, from `frot-rustls`,
> its own fork of rustls. "Cannot be byte-identical" was wrong for the
> ClientHello. "Genuinely negotiates everything it advertises" has a short,
> fail-closed list of exceptions (§16.5). The sentence above still describes
> everything after the ClientHello: the HTTP/2 preface and header order are
> hyper's, not Firefox's (§7, §11).

---

## 1. The falsification rule — and that it has fired

> **Ruling changed 2026-12-01 (`bl-29b5`, §16). What follows is the 2026-07
> position, kept as history; three of its claims no longer hold.**
>
> - *"no route delivers a byte-exact Firefox inside those constraints"* —
>   false for the ClientHello. The spike weighed BoringSSL stacks and counted
>   a rustls fork as unaffordable; it did not try one. Tried on 2026-12-01:
>   168 added lines in 9 files of rustls 0.23.42 give a first ClientHello
>   equal to Firefox 153.0esr's in every byte but the random ones (§16.3).
>   Static musl holds — it is rustls and aws-lc, as today.
> - *"owning **two** forks indefinitely"* — one. §3.23 measured that
>   Firefox's ClientHello passes with frot's own HTTP/2 (0 of 16), so the
>   `h2` fork is not needed for this goal (§16.8).
> - *"It is **explicitly not byte-identical to Firefox.**"* — overturned by
>   Mark on `bl-c4c8`: *"I think we just gotta do the fork of the library."*
>   Why: §3.23 found the price of "coherent, not identical" — Cloudflare
>   challenges stock rustls's ClientHello on sight (npmjs.com 24 of 28), and
>   only Firefox's own was never challenged.
>
> What this section got right and §16 keeps: the fork is a standing
> maintenance cost (§16.6), and coherence still matters — which is why
> offering what frot cannot perform is put to Mark as its own decision
> (§16.5) rather than slipped in.
>
> The "honest caveat" at the end of this section named a musl C++ toolchain
> as the follow-up that would reopen the question. It was reopened by a
> measurement instead, and closed without C++.

> **Rule.** If an exact, attainable browser profile cannot fit frot's hard
> constraints (static musl, security maintenance, the 5–15 MiB envelope,
> representative testability), report the ceiling rather than ship another
> contradictory costume.

**It fired.** The measured spike (`bl-0356` transport spike, 2026-07-19) proves
no route delivers a byte-exact Firefox inside those constraints.

- **The ceiling is the static-musl constraint** — specifically **the absence of a
  musl-targeting C++ toolchain**. Every stack that reproduces the measured
  Firefox profile today (`wreq`, `warpsock`, `curl-impersonate`) is built on
  **BoringSSL, which is C++**. `musl-tools` ships `musl-gcc` only; `boring-sys2`
  fails with `ToolNotFound: x86_64-linux-musl-g++` (`dpkg -L musl-tools | grep
  bin/` → `musl-gcc`, `musl-ldd`, no C++ compiler).
- **Size was never the binding constraint.** The spike put the selected route at
  +284 KiB stripped musl; the 2026-07-20 whole-binary rebuild puts it **32 KiB
  *below* today** (§6.1 config (b)), and even `wreq` would land at ≈8.46 MiB,
  inside the envelope. The constraint that binds is the toolchain.
- **The pure-Rust ceiling is real and independent.** `rustls` emits **at most two
  key shares** where Firefox emits **three** (4588, 29, 23). The `h2` crate's
  `Pseudo` struct is hardcoded `m,s,a,p` and exposes no client API for the
  HEADERS `PRIORITY` flag, so Firefox's `m,p,a,s` and weight-42 priority need a
  fork. Byte-exact Firefox in pure Rust means owning **two** forks indefinitely —
  which is exactly how frot acquired `craftls`.
- **The ESR escape hatch is closed.** Every live ESR line postdates both the PQ
  key share (Firefox 132, Nov 2024) and zstd `Accept-Encoding` (Firefox 126).
  Measured on both pins: 140.12.0esr and 153.0esr send X25519MLKEM768 **first**
  in `supported_groups` and `key_share`, and send `zstd`. The only PQ-free Firefox is ≤131, i.e. EOL
  115esr. Pinning ESR does not avoid X25519MLKEM768 and never could.

**Therefore the goal of this design is stated as a first-class commitment, not an
apology:**

> frot's network identity is **coherent, current, and maintained** — a client
> that genuinely negotiates what it advertises, with no dead dependencies and no
> internal contradictions. It is **explicitly not byte-identical to Firefox.**

The rationale is that coherence is the property that is actually *achievable* and
*testable*, and incoherence is what is actually *cheap to detect*. A defence that
sees a Firefox-153esr ClientHello followed by a Chrome-shaped `Accept` header, or
by a refusal to speak h2, does not need a hash database — it needs one `if`.
Removing every such `if` is a finite, verifiable job. Matching a hash is not.

**Honest caveat.** This is a **host-configuration ceiling, not a law**. A musl C++
cross-toolchain (musl-cross-make, or an Alpine build container) would likely let
`wreq` link statically; that was not proven, so `wreq`'s static-musl status is
**"not verified", not "impossible"**. Proving it is the single highest-value
follow-up and would reopen §6. If the project ever decides fingerprint exactness
outranks static musl and blocking I/O, `wreq` is the correct answer — that is a
VISION-level trade, not an implementation detail.

---

## 2. The persona

**Pinned: Mozilla Firefox `153.0esr`, the official Mozilla `linux-x86_64` en-US
tarball build.**

Captured 2026-08-11 from a real binary driven through Gecko's own network stack
(necko/NSS) via Marionette — not curl, not a library. `application.ini` `Version`
`153.0`, `BuildID` `20260716160951`, `SourceStamp`
`abd1fe67f4c3b677caecb582d55601a7b1191dc4`, `SourceRepository`
`releases/mozilla-esr153`; tarball SHA-256 checked against Mozilla's published
`SHA256SUMS`. The full re-capture is §3.10.

**Why the 140esr pin ended (`bl-3595`, 2026-08-11).** Two facts, both off
Mozilla's calendar rather than off this document:

- **ESR 153 branched 2026-07-21.** The old argument for 140 opened with "140.x is
  the sole ESR line (`FIREFOX_ESR_NEXT` empty)" — that premise expired the day
  153 branched, and the const repeated it as its own justification.
- **ESR 140's line ends 2026-09-29** (endoflife.date/firefox; Mozilla's train
  schedule at whattrainisitnow.com reads "ESR 140 branch is EOL October 13").
  The const's `eol` said `2027-06-01`: eight months of snooze, so the I8
  tripwire would have fired long after the line stopped taking security fixes.

ESR 115 still ships beside 153, but only for Windows 7–8.1 and macOS 10.12–10.14
(to March 2027). It is not a Linux desktop line and not a pin candidate.

**Why an ESR line at all** is unchanged, and stronger than it was: the rapid
train now ships every two weeks (154 on 2026-08-18, 155 on 2026-09-01, 156 on
2026-09-15), and every move invalidates every golden capture. An ESR line holds
its fingerprint still for its support window.

**What the re-pin cost on the wire: one cipher.** Measured 140.12.0esr →
153.0esr, every §4.1 field re-captured, only three moved:

| field | 140.12.0esr | **153.0esr** |
|---|---|---|
| `ciphers` | 17, `0xc009` at index 10 | **16 — `0xc009` (`ECDHE_ECDSA_AES_128_CBC_SHA`) dropped**, the rest identical in wire order |
| JA4 | `t13d1717h2_5b57614c22b0_3cbfd9057e0d` | **`t13d1617h2_86a278354501_3cbfd9057e0d`** — cipher hash and count only |
| `Accept-Language` | `en-US,en;q=0.5` | **`en-US,en;q=0.9`** (the 152-era q-value, now the ESR's) |

Everything else re-measured *identical*: the 17 extensions and their wire order
(ECH 65037 last, `compress_certificate` 27 present with zlib/brotli/zstd),
`supported_groups` `4588,29,23,24,25,256,257`, the three key shares, the 11
signature algorithms in order, ALPN `h2, http/1.1`, `record_size_limit` 16385,
every h2 fact (`1:65536;2:0;4:131072;5:16384 | 12517377 | 0 | m,p,a,s`, first
stream id 3, HEADERS `PRIORITY` weight 42), `Accept`, `Accept-Encoding`,
`navigator.buildID` `20181001000000`, `productSub`, `platform`, GREASE absent.
The akamai-h2 fingerprint is byte-for-byte the 140esr one.

**Mozilla tarball, not the Ubuntu snap — deliberately.** The 152 capture showed
`Mozilla/5.0 (X11; **Ubuntu**; Linux x86_64; rv:152.0) …`; the `Ubuntu` token is
a *distro artifact* (the snap patches `general.useragent.vendor`), not a version
difference. The 153esr tarball omits it (measured: `Mozilla/5.0 (X11; Linux
x86_64; rv:153.0) Gecko/20100101 Firefox/153.0`). frot pins the tarball persona
because the TLS/h2 bytes it reproduces are the tarball's: copying a snap UA onto
tarball-shaped everything-else is precisely the incoherence this phase exists to
delete.

**Update cadence, and what `eol` now means.** The profile is pinned to an ESR
*line* and re-captured on each new ESR major. **Mozilla has published no EOL for
ESR 153** (endoflife.date carries the cycle with `eol: false`; the train
schedule states an EOL for the 140 branch and none for 153). So `eol` is not a
guess at the line's death and never an extrapolation from "roughly a year": it
is **the last 153.x release Mozilla has actually scheduled — 153.27 on
2027-09-07** — i.e. the horizon of published knowledge. Past that date nobody
here knows whether the line is still maintained, which is exactly when a human
must re-read the calendar, and **a test fails once `eol` passes** (I8,
`tests/hygiene/persona.rs`) — with no config knob and no calendar to remember.

*Renewed 2026-11-17 (`bl-d8f1`).* The pin first read 153.11 on 2027-01-26, the
end of the calendar as published on 2026-08-11. Re-read on 2026-11-17:

- `https://product-details.mozilla.org/1.0/firefox_versions.json` —
  `"FIREFOX_ESR": "153.7.0esr"`, `"FIREFOX_ESR_NEXT": ""`: 153 is still the
  current line and no newer ESR has branched.
- `https://whattrainisitnow.com/api/firefox/calendar/future/` (the JSON behind
  `https://whattrainisitnow.com/calendar/`) — the `esr` column runs
  `"153.8 + 115.46.0"` (2026-11-24) through `"153.27 + 175.5"` (release 180,
  `"release_date":"2027-09-07"`); the next row, release 181 on 2027-09-21,
  reads `"175.6"` alone. ESR 175 first appears as `"153.22 + 175.0"` on
  2027-06-29.
- No source states an EOL for 153 in words (endoflife.date still carries
  `"cycle":"153" … "eol":false`); the date is the last row of the calendar that
  names a 153.x release, nothing more.

So the next re-pin is to **ESR 175**, measurable from 2027-06-29, with ten weeks
of overlap before this pin trips. Nothing else in the persona is dated by this
calendar: the UA is derived from `version_major` alone as `rv:<major>.0` /
`Firefox/<major>.0` (§4.2), so the dot releases the calendar counts (153.8,
153.9, …) have no field to land in. Whether a 153.x dot release moves a
*measured* fact (TLS, h2) is not known from the calendar and was not re-measured
here.

The rule this replaces the old note with: *the date is copied from something
Mozilla published, or the pin does not move.*

---

## 3. Evidence matrix

All rows measured 2026-07-19 from **the reference egress**, so client identity is
separated from IP reputation. frot binary: worktree `bl-0356` @ `4aac8b2`,
`cargo build --release`.

> **The reference egress** is one fixed residential IPv4 on a US consumer ISP,
> used unchanged for every measurement in this document and in `challenge.md`.
> The literal address and its ISP/city are deliberately **not recorded here**:
> they identify a private home network, and they buy no reproducibility, since
> nobody else can measure from that line anyway. What the evidence rests on is
> not *which* address it was but that it was the **same** one across every row —
> each later section states that it re-verified sameness against §3.1.

### 3.1 Same-egress fingerprint comparison

| field | frot (today) | **Firefox 140.12.0esr** *(the pin at the time; §3.10 re-measures the 153esr pin)* | Firefox 152.0.5 | curl 8.18.0 |
|---|---|---|---|---|
| negotiated version | HTTP/1.1 | **h2** | h2 | h2 |
| ALPN offered | `["http/1.1"]` | **`["h2","http/1.1"]`** | `["h2","http/1.1"]` | `["h2","http/1.1"]` |
| JA4 | `t13d1714h1_5b57614c22b0_abe81bfac2ff` | **`t13d1717h2_5b57614c22b0_3cbfd9057e0d`** | `t13d1617h2_86a278354501_3cbfd9057e0d` | `t13d3013h2_1d37bd780c83_8537cf56674e` |
| JA3 hash | `4b88cf1ba40252bd8c9ef14e9a4e2614` | `6f7889b9fb1a62a9577e685c1fcfa919` | `6447ab086255d194909d4013b1a89e87` | `32e4b8812cda0c0d50783b438492a769` |
| peetprint hash | `95696730db99c3472a5d74e2dce36e28` | `89d89662b21018947a9a46658c4f5ede` | `fd4547eeb41f073156b7bc8125a79a3c` | `02df6b5136d60208cb9c138793f899ba` |
| akamai (h2) hash | **none — no h2** | `6ea73faa8fc5aac76bded7bd238f6433` | `6ea73faa8fc5aac76bded7bd238f6433` | `55cb2bd667724e6d46cc3c8dd15d50de` |
| akamai text | — | `1:65536;2:0;4:131072;5:16384\|12517377\|0\|m,p,a,s` | *identical to 140esr* | `3:100;4:65536;2:0\|1048510465\|0\|m,s,a,p` |
| cipher count / set | 17 — **already 140esr's set** | 17 | 16 (no `0xc009`) | 30 |
| TLS extensions | 14 | **17** | 17 (same list+order as 140esr) | 13 |
| key shares | 1 | **3** (4588, 29, 23) | 3 | — |
| X25519MLKEM768 (4588) | absent | **present, first** | present, first | absent |
| ECH (0xfe0d) | absent | **present, last** | present, last | absent |
| GREASE | — | **absent** | absent | — |
| advertised UA | Firefox **121.0** | Firefox **140.0** | Firefox 152.0 (`Ubuntu` token) | `curl/8.18.0` |

**Cross-validated**: peet.ws and browserleaks.com independently reported the same
`ja3_hash`/`ja4`/`ja4_r` for 140esr on separate connections; a second full run
reproduced every hash and the entire header list exactly.

**Normalized out of every comparison above** (per-connection random, not
identity): `client_random`, `session_id`, `key_share` payload bytes, ECH payload.

### 3.2 The measured gap, frot → 140esr

| layer | delta | cost |
|---|---|---|
| ciphers | **none** — set already matches (wire order unverified) | 0 |
| TLS extensions | missing `session_ticket(35)`, `signed_certificate_timestamp(18)`, `compress_certificate(27)`, `encrypted_client_hello(65037)`; sends extra `padding(21)` | craft-layer port |
| extension **order** | frot's 14 are a **correct prefix** of Firefox's 17 — same relative order | 0 |
| `supported_groups` | frot lacks 4588; needs `4588,29,23,24,25,256,257` | provider change |
| `key_share` | 1 share vs 3 | **partially blocked** — rustls emits ≤2 (§6) |
| signature algorithms | **identical, in order** *(craftls era; stock rustls differs — §3.23.3, 2026-11-29)* | 0 |
| ALPN / h2 | h1-only vs `h2,http/1.1` + full h2 frame profile | §7 |
| headers | 9 measured mismatches (§3.3) | `bl-20ec` |

### 3.3 Header mismatches (measured, HTTP/1.1, directly comparable)

| # | aspect | frot | Firefox 140esr |
|---|---|---|---|
| 1 | first header | `Accept-Encoding` | `Host` |
| 2 | `Host`/`User-Agent` order | UA before Host | Host before UA |
| 3 | `Accept-Encoding` position | 1st | 5th |
| 4 | `Accept-Encoding` value | `gzip, br` | `gzip, deflate, br, zstd` |
| 5 | `Accept` value | contains **`image/avif,image/webp`** | `…xml;q=0.9,*/*;q=0.8` |
| 6 | `Accept-Language` | `en-US,en;q=0.5` | `en-US,en;q=0.5` — **matches** |
| 7 | `Connection` | absent | `keep-alive` |
| 8 | `Priority` | absent | `u=0, i` |
| 9 | `TE` (h2 only) | n/a | `trailers`, last |

Row 5 is the sharpest: **`image/avif,image/webp` is Chrome-shaped**, on a
client claiming to be Firefox. That is an internal contradiction independent of
any version question, and it is exactly the class of tell §1 says is cheap to
detect and finite to fix.

### 3.4 Header casing is scheme-dependent — measured

frot presents **two different header identities depending on URL scheme**:

| scheme | casing | path |
|---|---|---|
| `https://` | **Title-Case** (Firefox-like) | through `FirefoxTlsConnector::transmit_output` |
| `http://` | **lowercase** (bot tell) | bypasses the connector entirely |

Confirmed by a controlled same-run A/B against a local TLS server with a
throwaway CA (`frot-https-head.md`): both heads are byte-identical after
case-folding and port normalization — *the only difference is casing*.

This is not cosmetic. It is the design failure this phase exists to remove:
**identity is applied by the transport seam instead of derived from one
profile**, so it silently varies with an unrelated axis. `bl-20ec` dissolves it
by construction — one profile owns the ordered request description and hands it
to both the h1 and h2 serializers, so there is no second place for casing to be
decided. (Note the irony: the *correct* case is the one WAFs see, which is why
the defect could sit undetected.)

### 3.5 Connection behaviour

`strace -f -e trace=connect`, counting port-443 connects:

| run | requests | connections | same IP? |
|---|---|---|---|
| `react.dev --css` | 2 | 2 | no (2 A records) |
| `en.wikipedia.org --css` | 3 | **3** | **yes** — conclusive |

**frot opens one TCP connection per HTTP request and reuses none.** A real
browser multiplexes these onto one h2 connection. Root cause: `fetch_within()`
builds a fresh `ureq::Agent` per URL (`bl-5191`). Consequence beyond latency:
**the TLS fingerprint is presented N+1 times per page**, and a client that never
resumes a session is itself anomalous. `connections.md` calls this "the single
most browser-unlike behaviour measured."

**Resolved, with one bounded remainder (`bl-5191`, then `bl-fa12` 2026-07-24).**
The per-invocation `FetchSession` pool made this **1** connection for
`wiki --css` (§3.8), and h2 multiplexes a whole wave onto that one. The
remainder is h1-only: `hyper_util` checks an HTTP/1.1 connection back in from a
spawned task, so a saturated host can make a sequential same-origin pair open
two sockets (§11, measured `bl-df88`). §6.5 decides to declare that rather than
own the pool — including why the *"presented N+1 times"* clause above no longer
bites on it: rustls resumption is on by default and the `ClientConfig` is
per-invocation, so the re-dial is an abbreviated handshake, as a browser's
second connection is.

### 3.6 Field corpus (`--out text`, no `-H`, median of 3 runs)

| site | frot status | protocol | verdict | curl status |
|---|---|---|---|---|
| stackoverflow.com/questions | **200** | HTTP/1.1 | **real content, 11783 B** | 200 |
| www.amazon.com/ | **202** | HTTP/1.1 | **empty — soft block, no `out` key** | 503 block page |
| en.wikipedia.org/wiki/Main_Page | 200 | HTTP/1.1 | real content | 200 |
| lobste.rs/ | 200 | HTTP/1.1 | real content | 200 |
| news.ycombinator.com/ | 200 | HTTP/1.1 | real content | 200 |
| react.dev/ | 200 | HTTP/1.1 | real content | 200 |

**Two corrections to the premises this epic was filed on:**

1. **`stackoverflow.com/questions` no longer reproduces.** It returned HTTP 200
   with real content on all 3 runs. The TLS/header-casing gate that motivated
   `firefox_tls.rs` — and which `ARCHITECTURE.md` still cites as proven — **is
   not firing from this egress IP today.** It may have been fixed, may be
   IP/reputation-scoped, or may never have been reproducible. Recorded as *not
   currently reproducing*. **No part of this design may be justified by it
   without re-isolating it first.**
2. **Amazon's 202 soft block does still reproduce**, and frot **mislabels it
   `needs:["js"]`**. Verbatim: `{…"status":"needs","needs":["js"],"http":{"status":202}}`
   with no `out` key at all. The body is empty because Amazon *withheld* it, not
   because the page needs JS. This is a `needs.md` defect, not an identity one —
   see §15.
   > **Corrected 2026-07-22 (`bl-7e34`, §3.9).** "Withheld, cause unknown" was
   > wrong. The 202 carries **`x-amzn-waf-action: challenge`** — AWS WAF
   > *declaring* a challenge, the same transport fact as reddit's `retry-after`
   > in a different vendor's spelling. It is a **declared challenge (§3.7), not
   > a soft block**, and is now reported `needs:["human"]` pre-parse.

### 3.7 Negative controls — declared challenges (one request each, never executed)

| site | frot envelope | HTTP | declaring header |
|---|---|---|---|
| reddit.com | `needs:["human"]` — **correct** | 200 | `retry-after: 0`, `server: snooserv` |
| g2.com | `error{kind:"http.403"}` | 403 | `x-datadome: protected`, `server: cloudflare` |
| www.amazon.com/ (added `bl-7e34`, 2026-07-22) | `needs:["human"]` — **correct since `bl-7e34`** | 202 | `x-amzn-waf-action: challenge`, `server: CloudFront` |

> **Superseded 2026-11-17 (`bl-15ff`, `challenge.md` as built).** "One request
> each, never executed" is no longer the rule for a declared challenge. Without
> `--js` reddit and Amazon now report `needs:["js"]` (one request, nothing run)
> plus a `challenge` block; with `--js` the page's own script runs, and both
> still end at `needs:["human"]` after **one** request because neither script
> changes the request (§3.18). g2's row is unchanged — a 403 is the error path.

Both are the same real-world condition — *a bot defence refused us* — and a
consumer must handle **two envelope shapes** to detect it. A 403 challenge was
**indistinguishable from a genuine 403**, because the distinguishing signal
lives in response headers and frot's envelope discarded them. **Resolved
(`bl-acec`, 2026-07-20):** the `http` block is now `{status, headers}`, and the
allowlist surfaces exactly these markers (`server`, `x-datadome`,
`retry-after`, `cf-mitigated`), so g2's bot-defence 403 carries
`x-datadome: protected` / `server: cloudflare` where a genuine origin 403 does
not — the two are now distinguishable in one envelope shape. The *reporting*
still differs (one `needs`, one `error`); only the evidence gap is closed. See
§15.

### 3.8 Post-transport capstone re-measurement (`bl-d66b`, 2026-07-21)

Measured after **every** identity sibling landed — `bl-abca` (Option C: stock
`rustls 0.23` + `aws-lc-rs` + real h2), `bl-20ec` (one request serializer),
`bl-5191` (per-invocation session), `bl-3972`/capability balls (JS persona,
incl. `bl-8733` audio), `bl-e707` (clocks) — from the **same reference egress**
as §3.1 (§3, verified identical), release binary from the
`bl-d66b` worktree, `cargo build --release`. Wire persona read black-box through
`tls.peet.ws/api/all` (the §3.1 tool). This is the §14 falsifier run.

**Transport, frot then → now (same oracle, same egress):**

| field | frot 2026-07-19 (pre-transport) | **frot 2026-07-21 (as-built)** | Firefox 140.12.0esr (the pin then) |
|---|---|---|---|
| negotiated version | HTTP/1.1 | **h2** | h2 |
| ALPN | `["http/1.1"]` | **`["h2","http/1.1"]`** (h2 selected) | `["h2","http/1.1"]` |
| JA4 | `t13d1714h1_5b57614c22b0_abe81bfac2ff` | **`t13d1011h2_61a7ad8aa9b6_f9531d972513`** | `t13d1717h2_5b57614c22b0_3cbfd9057e0d` |
| cipher count | 17 | **10** | 17 |
| TLS extension count | 14 | **11** | 17 |
| key shares | 1 | **≤2** | 3 |
| advertised UA | Firefox 121.0 | **Firefox 140.0** | Firefox 140.0 |
| `Accept` value | `…image/avif,image/webp…` (Chrome-shaped) | **`text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8`** | *identical* |
| `Accept-Encoding` | `gzip, br` | **`gzip, br`** (declared residual, §14 item 6) | `gzip, deflate, br, zstd` |
| header casing | scheme-dependent (§3.4) | **one serializer, scheme-independent** | — |
| `sec-fetch-*` / `priority` / `te` | absent | **present** (`u=0, i` / `trailers`) | present |
| h2 SETTINGS | none (no h2) | `2:0;4:131072;5:16384;6:16384` (declared residual, §11 — see note below) | `1:65536;2:0;4:131072;5:16384` |
| h2 pseudo-order | none | **`m,s,a,p`** (declared residual, §7 stage C) | `m,p,a,s` |
| connections / page (`wiki --css`) | **3** (§3.5) | **1** (session pool reuse, `bl-5191`) | 1 (h2 mux) |
| stripped static-musl size | 7.25 MiB | **7.63 MiB** (hyper+tokio+h2 net +~0.4 MiB) | — |

**h2 SETTINGS follow-up (`bl-f312`, 2026-07-22).** The SETTINGS row above was
recorded honestly but left *undeclared* — §14 named only pseudo-order/PRIORITY,
so the set mismatch was a §12 drift by this doc's own rule. It is now confirmed,
partly fixed and fully declared. Re-measured offline through the production
transport (`src/fetch/transport/h2_preface.rs`, an ALPN-`h2` throwaway-CA origin
reading frot's raw preface — no network, so it runs in CI): the wire is exactly
`2:0; 4:131072; 5:16384; 6:16384`, reproducing the live `tls.peet.ws` capture.
**Fixed:** the connection WINDOW_UPDATE increment was 12451842, not the 12517377
the profile declared and Firefox sends — hyper's
`http2_initial_connection_window_size` is a *target* window, from which `h2`
subtracts the RFC 9113 default 65535 to get the increment, so frot was off by
that much in the akamai-h2 fingerprint's second field. `transport.rs` now targets
increment + 65535 and the wire increment matches Firefox exactly. **Declared:**
ids 1 and 6 are blocked by `hyper-util` and are now §11 residuals asserted in the
oracle. **Reconciled:** `profile.rs` no longer claims the whole SETTINGS set is
enforced — each `H2Profile` field's doc now says which of enforced /
oracle-enforced / declared-residual it is.

**JS persona coherence (live, `--js`, `js.errors:0 settled:true`):**
`navigator.userAgent` = the *same* `…rv:140.0…Firefox/140.0` string as the wire
UA header (no version contradiction, the §3.3/§3.5-era tell), `platform`
`Linux x86_64`, `language` `en-US` (matches `Accept-Language`),
`hardwareConcurrency` 8; `canvas.toDataURL()` a real PNG, `WebGLRenderingContext`
and `OfflineAudioContext` both `function`, `webkitAudioContext` `undefined`
(coherent — Firefox has no alias). The deterministic half of this is asserted in
CI (`src/js/tests/persona_gold.rs`, cross-invocation stable).

**The §14 verdict — measured, not dressed up.**

1. **Coherence: achieved.** The pre-phase capture's dominant tells are gone —
   the h1-under-a-Firefox-UA contradiction (h2 now), the Chrome-shaped `Accept`,
   the scheme-dependent header casing, the Firefox-121/140-cipher mismatch, and
   the one-connection-per-request anomaly (3→1). frot now presents *one*
   internally consistent Firefox-ESR identity across TLS, ALPN, HTTP/2,
   headers, and `navigator`. This is the win the epic was actually premised on
   (§6.3/§14) and it is real.
2. **Byte-exact fingerprint: not achieved, by design (Option C).** JA4 is
   `t13d1011h2_…`, **not** the pin's `t13d1617h2_…`: stock rustls emits 10
   ciphers (not 17), 11 extensions (not 17), ≤2 key shares (not 3); the `h2`
   crate emits `m,s,a,p` (not `m,p,a,s`); `Accept-Encoding` stays `gzip, br`.
   Every one of these is a **declared residual** (§6.4/§7/§11/§14), asserted in
   the §12 oracle — never a silent miss. Consistent with §1's "coherent, current,
   maintained — explicitly **not** byte-identical."
3. **Access outcomes: NULL — no gate changed.** The field corpus is
   **byte-for-outcome identical** to the pre-transport §3.6/§3.7 baseline:
   controls (wikipedia/lobste.rs/HN/react.dev) still `ok` with real content;
   StackOverflow still `200` real content (its gate **still does not reproduce**
   from this IP — do not cite it); Amazon still `202` soft-block (still
   mislabelled `needs:["js"]` — the `needs.md`/§15 defect, unchanged and now
   carrying `server: CloudFront`); reddit still `needs:["human"]`, g2 still
   `error{http.403}` carrying `x-datadome: protected`. **No target that failed
   before now succeeds, and none that succeeded now fails.** This is the
   publishable null §14 item 1 predicted. The justification standing on measured
   ground is **coherence + security maintenance (§6.3)**, not access improvement.
4. **Controls and gates intact.** All 757 tests pass, 100% line+region coverage,
   clippy clean, static-musl links (`static-pie`, `ldd` = not a dynamic
   executable) and fetches live over h2; size 7.63 MiB, inside the 5–15 MiB
   envelope. No artificial delays, no bypass, no per-site shim was added to force
   a result — the harness reports the null honestly (`examples/ab_harness.rs`).

**Residual failure classification (by evidence, per the stop rule).** The
soft-2xx and challenge cases that remain are not client-profile failures: Amazon
202 is a *withheld body* the server chose (a `needs`-labelling defect, §15
item 2, owned elsewhere), reddit/g2 are *declared challenges* frot correctly
stops before (§3.7, `needs:["human"]`/`error` honesty preserved). The residuals
*inside* the fingerprint a serious defence hashes (cipher breadth, extension
set, key shares, pseudo-order) are the Option-C ceiling (§6.4) — a rustls-fork
cost §6.3 declines to pay for an unproven access gain. IP/ASN reputation (§14
item 2) is untested here and out of scope.

### 3.9 Amazon re-measured under the full persona (`bl-7e34`, 2026-07-22)

**Question asked.** Every capability ball `bl-bd4e` found Amazon's 202 page
probing has since landed (canvas `bl-05e6`, WebGL `bl-f624`, audio `bl-8733`,
crypto `bl-cf3a`, screen `bl-1cb7`, Worker `bl-342a`, `navigator.webdriver =
false`). §3.8's capstone measured the 202 with `--out text` and no `--js`, so it
never exercised the masquerade against the fingerprinter. **Does Amazon still
202 now that the persona answers its probes coherently?**

**Method.** The reference egress (§3) — the same address as §3.1/§3.8,
verified. Release binary from the `bl-7e34` worktree.
`frot https://www.amazon.com/ --js --out text` ×3 and `--out dom` ×1, then the
same request replayed through `curl` with frot's exact header set (read back
from `httpbin.org/headers`) to see the response headers frot's allowlist did
not yet surface.

**Result — yes, still 202, and the cause is now named by the server itself.**
All 3 `--js` runs: `status:"needs"`, `needs:["js"]`, `http.status: 202`,
`server: CloudFront`, `js:{scripts:3, errors:2, settled:true}`. The header
replay is decisive:

```
HTTP/2 202
x-amzn-waf-action: challenge
access-control-expose-headers: x-amzn-waf-action
server: CloudFront
content-length: 2007
```

and the 2007-byte body is an **AWS WAF challenge page**: `window.gokuProps`
(`key`/`iv`/`context`) plus `<script src=".../token.awswaf.com/…/challenge.js">`.

**Three premises die here.**

1. **The body is not withheld.** frot receives a real 2007-byte document. It
   reported `needs:["js"]` because that document has scripts and no rendered
   text — the §4 starvation heuristic doing exactly what it says. The header,
   not the body, was the missing evidence.
2. **It is not a "soft block" of unknown cause.** It is a **declared
   challenge**, the §3.7 category, and belongs in `needs.md` §3's existing
   mechanism. Fixed there — no new `needs` kind, no third envelope shape
   (§15 item 3 unaffected).
3. **`server: CloudFront` is not the separating signal**, contrary to this
   ball's filing premise. CloudFront fronts an enormous amount of genuine
   content; keying on it would flag all of it. The vendor **action** header is
   the signal, and it is structural, not textual (§3.6 Trap #1 respected).

**What actually blocks access — classified by evidence, per the §14 stop
rule.** Not an absent capability surface: the masquerade never got to speak,
because Amazon's WAF issues the challenge **at the transport, before any
fingerprint is read** — the 202 is the *first* response to a bare navigation.
The gate is a **JS proof-of-work / token challenge**: `challenge.js` computes a
token from `gokuProps` and posts it to `token.awswaf.com` to mint an
`aws-waf-token` cookie the retry then carries. Getting past it requires
**executing the challenge and submitting the result**, then re-issuing the
request — none of which `run.rs` does today (`docs/design/challenge.md`).

**So: there is no capability gap to file for Amazon.** No masquerade
improvement opens this gate, because the gate is not asking the client what it
can do — it is asking it to perform work and POST the answer. `needs:["human"]`
is the honest terminal verdict, and frot now reaches it **without executing the
challenge at all** (pre-parse flip: 3 fewer script executions and 2 fewer JS
errors than before this ball). §14 item 1's "null on access" verdict stands unchanged and
is, for this target, now *explained* rather than merely observed.

**Followed up.** Mark's directive filing this ball was *"ultimately, we need
to be able to get around it."* The design answering it is
`docs/design/challenge.md` (`bl-017a`).

> **Superseded in part 2026-11-17 (`bl-15ff`).** That design is built, and two
> sentences above are no longer true. *"none of which `run.rs` does today"*:
> it now runs the challenge page's script, lets it POST, and re-issues the
> navigation if the request changed. *"So: there is no capability gap to file
> for Amazon"*: measured false in §3.18 — with the challenge actually executed,
> it stops for want of `crypto.subtle` and four smaller Web APIs. The verdict
> `needs:["human"]` under `--js` still stands; it is now reached *after* the
> script ran, not before.

---

### 3.10 Re-pin re-measurement: 140.12.0esr → 153.0esr (`bl-3595`, 2026-08-11)

The ESR line frot pinned reaches end-of-life 2026-09-29 and its successor had
already branched (§2), so the persona was re-captured from scratch. **Nothing in
§4.1 was carried forward on faith: every field below was re-measured**, and the
fields that did not move say so because they were read again, not because they
were left alone.

**Method — identical to §3.1, deliberately.** The official Mozilla
`linux-x86_64` en-US **tarball** `firefox-153.0esr.tar.xz`, SHA-256 verified
against Mozilla's published `SHA256SUMS`, never the distro snap (§2). Run
headless from a profile under `$HOME` (a snap's private `/tmp` silently ignores
a `--profile` there; the tarball has no such trap, and `$HOME` keeps the two
captures comparable), driven over the Marionette wire protocol, so the bytes come
from Gecko's own necko/NSS. Read black-box through **`tls.peet.ws/api/all`** and
**`tls.browserleaks.com/json`** — the same two services that cross-validated the
140esr capture — from the same reference egress as §3.1 (§3, verified
unchanged). Two independent services, two rounds each; every value below was
reported identically by both.

`application.ini`: `Version` `153.0`, `BuildID` `20260716160951`, `SourceStamp`
`abd1fe67f4c3b677caecb582d55601a7b1191dc4`, `SourceRepository`
`releases/mozilla-esr153`.

**What moved:**

| field | 140.12.0esr | 153.0esr |
|---|---|---|
| `ciphers` | 17, `0xc009` at index 10 | **16 — `0xc009` dropped**, rest identical in wire order |
| JA4 | `t13d1717h2_5b57614c22b0_3cbfd9057e0d` | **`t13d1617h2_86a278354501_3cbfd9057e0d`** |
| `Accept-Language` | `en-US,en;q=0.5` | **`en-US,en;q=0.9`** |
| UA / `rv:` | `140.0` | **`153.0`** (no `Ubuntu` token — tarball, §2) |

**What did not move — re-read, not assumed:** the 17 ClientHello extensions *and
their wire order* (`0,23,65281,10,11,35,16,5,34,18,51,43,13,45,28,27,65037`, ECH
last); `compress_certificate` = zlib(1), brotli(2), zstd(3); `record_size_limit`
= `0x4001`; `supported_groups` `4588,29,23,24,25,256,257`; three key shares
(4588, 29, 23); the 11 signature algorithms in order; ALPN `h2, http/1.1`; no
GREASE; SETTINGS `1:65536;2:0;4:131072;5:16384`; connection WINDOW_UPDATE
`12517377`; first client stream id 3; HEADERS `PRIORITY` weight 42, depends-on 0,
non-exclusive, on the **navigation** (a `fetch`/XHR on the same connection
carries weight 22 — a request-class fact, not a line change); pseudo-header order
`m,p,a,s`; akamai text and hash byte-for-byte the 140esr ones; `Accept` for a
document; `Accept-Encoding: gzip, deflate, br, zstd`; `navigator.buildID`
`20181001000000`; `productSub`; `platform`/`oscpu`.

One corroboration worth naming: the JA4 measured here for 153esr is
*character-identical* to the one §3.1 measured for rapid-release **152.0.5** on
2026-07-19 — the cipher change frot is absorbing is the one 152 already made, now
arriving on the ESR line. Two captures, three weeks and two Firefox channels
apart, agreeing.

**The oracle checked itself.** `ja4.rs` computes the persona's JA4 from the §4.1
lists alone; on the new lists it produces `t13d1617h2_86a278354501_3cbfd9057e0d`
— **character-identical to what both services independently reported for the
real binary**, JA4_r included. That is the §12 property working in the direction
it is meant to: the declaration and the wire were derived from different things
and agreed anyway. (`ja4_ro` differs from browserleaks' rendering in one respect
— browserleaks keeps `server_name` in its unsorted list where frot drops SNI and
ALPN from both raw forms, per JA4's own exclusion rule. peet.ws agrees with
frot. Pre-existing, not a re-pin effect.)

**What this re-capture did *not* re-measure** — the audio-DSP constants
(`fetch/audio.rs`), the WebGL vendor/renderer strings (`fetch/webgl.rs`), and the
wider `navigator`/DOM surface of §8. **Closed by `bl-b128` the same day: §3.11
re-reads all three from the running binary** and finds, among other things, that
two of the WebGL strings had never matched any Firefox at all.

One thing the re-capture *did* surface as a defect rather than a drift:
`navigator.appVersion` reads `5.0 (X11)` on both ESR lines, where §4.2 derives it
as the UA minus its `Mozilla/` prefix. That derivation rule has been wrong since
it was written, and §8's own measured table said so. Filed as **`bl-6491`**;
not fixed here, because it is a `src/js/` change and not a pin fact.

---

### 3.11 Non-transport surfaces re-read, and a 140esr/153esr A/B (`bl-b128`, 2026-08-11)

§3.10 re-measured the transport but left the audio, WebGL and `navigator`
surfaces as 140esr captures under a 153esr pin. This closes that, the same way:
values read from the running binary, nothing carried forward on faith.

**Method.** The `bl-3595` rig, run twice over — Mozilla's `linux-x86_64` tarballs
for **both** `153.0esr` and `140.12.0esr`, each SHA-256 verified against Mozilla's
published `SHA256SUMS`, headless with a profile under `$HOME`, driven over the
Marionette wire protocol. Same box, same Mesa, same session, two runs per binary.
WebGL was read twice: once as the box reports it (a real AMD GPU) and once with
Mesa forced to llvmpipe (`LIBGL_ALWAYS_SOFTWARE=1`), which is the configuration
the persona actually describes. Audio was read with autoplay unblocked so the
context reached `state: "running"` with a live output stream, rather than the
`suspended` context a fresh page gets.

**Running both ESR lines on one box is what makes this an A/B**: a difference is
then a Gecko difference, not a driver or hardware difference.

**Finding 1 — almost nothing changed between the lines.** Every `navigator`/DOM
fact in §8 is identical on 140.12.0esr and 153.0esr except the UA string itself.
Every Web Audio fact is identical. Every WebGL string, limit and extension is
identical but **one**:

| fact | 140.12.0esr | 153.0esr |
|---|---|---|
| `ALIASED_LINE_WIDTH_RANGE` | `[1, 255]` | **`[1, 1]`** — line width clamped |

Two runs of each binary, stable. That is the whole 140→153 delta outside the
transport (§3.10's one cipher and one `q`-value).

**Finding 2 — the stored values were wrong for *both* lines.** The re-read did
not find drift; it found values that never matched any Firefox, because
`webgl.rs` was built "against browserleaks/webgl behaviour + Mesa docs" rather
than from a binary. Corrected, all measured:

| fact | stored (unmeasured) | measured, both lines |
|---|---|---|
| `getParameter(RENDERER)` | `"Mozilla"` (assumed masked like VENDOR) | **`"llvmpipe, or similar"`** — Gecko generalizes it |
| `UNMASKED_RENDERER_WEBGL` | `"llvmpipe (LLVM 19.1.7, 256 bits)"` | **`"llvmpipe, or similar"`** — same string as `RENDERER`; no driver/LLVM version reaches content |
| ASTC compressed textures | absent ("llvmpipe does not support it") | **present** on both contexts |
| `STENCIL_BITS` | 8 | **0** |
| `MAX_TEXTURE_IMAGE_UNITS` / `..._VERTEX_...` | 16 / 16 | **32 / 32** |
| `MAX_COMBINED_TEXTURE_IMAGE_UNITS` | 48 | **160** |
| `MAX_SAMPLES` (WebGL1) | 4 | **not exposed at all** — WebGL2-only, moved |
| `MAX_*_UNIFORM_BLOCKS` / `MAX_UNIFORM_BUFFER_BINDINGS` | 14 / 84 | **15 / 120** |
| `AudioContext.baseLatency` | `128/44100` (a render quantum) | **`0`** on Linux with audio flowing |

Gecko generalizing the renderer is a gift to this persona: the string it now
reports carries no Mesa or LLVM version, so the const no longer has to track "one
real Mesa generation" for internal consistency — there is no version in it to
contradict. The masked/unmasked renderer pair collapsed to **one** field.

**Finding 3 — two audio facts are device entropy and are now labelled as pinned,
not measured.** `sampleRate` follows the output device (48000 on this box, both
lines; there is no "Firefox default" to read) and `outputLatency` moved run to
run on one box (33.6–43.3 ms across four runs). Neither can honestly be called a
measurement, and a value that varies cannot be pinned to itself, so both are
**pinned low-entropy constants** — the same treatment §8 gives
`hardwareConcurrency` and screen geometry — with `outputLatency` pinned to
1536 frames (34.8 ms), a value inside the band a real client was seen to report.
`audio_seed` is frot's own and corresponds to nothing a browser exposes.

**What is still not measured.** The `getShaderPrecisionFormat` triples and the
2D-canvas/WebGL/audio *render* outputs remain declared §11 residuals: frot runs
no GL and no DSP, so its pixels and samples are digest expansions by design, and
there is no oracle for an arbitrary scene or graph. Those are residuals, not
unread facts. Everything in `webgl.rs` and `audio.rs` that a browser *reports*
now traces to a read.

---

### 3.12 The capability surfaces audited against the binary (`bl-1ab7`, 2026-08-11)

§3.11 found that `webgl.rs` had never been read off a Firefox. The Phase 5
capability set was built by the same method in sibling balls, so the prior was
that more of it was folklore. It was. Same rig: Mozilla's `linux-x86_64`
`153.0esr` tarball, SHA-256 verified, profile under `$HOME`, Marionette, Mesa
forced to llvmpipe; permission states re-read on **two freshly created profiles**
because a reused profile can remember a grant.

**Every surface below is now `read` or `pinned`, never both** — the §8 rule,
extended. `read` = taken from the running binary. `pinned` = a deliberate
constant, because the real value is host/device entropy.

| surface | verdict | provenance |
|---|---|---|
| `Function.prototype.toString` native format | **was right**, `function name() {\n    [native code]\n}` — confirmed character-for-character | read |
| …but accessor rendering | **wrong**: frot emitted `function get width()`; Firefox renders `function width()` while `.name` stays `get width`. Every branded getter was a tell | read |
| `PermissionName` enum (9 names) | **was right**, and now verified against 153esr rather than 140esr WebIDL | read |
| permission states | **wrong**: `screen-wake-lock` resolves **`granted`**, not `prompt`. "No name defaults granted un-prompted" was a belief | read (2 fresh profiles) |
| `Permissions.query` rejection texts | 1 of 4 right. Firefox does **not** prefix the enum and missing-member messages with `Permissions.query:` | read |
| `Illegal constructor.` | **wrong**: the message ends in a period | read |
| `crypto.getRandomValues` errors | **both wrong**: frot paraphrased the spec; Gecko has its own wording for the type and quota failures | read |
| `randomUUID` v4 shape, `getRandomValues` identity/return | **was right** | read |
| `IDBFactory` proto (`open`/`deleteDatabase`/`databases`/`cmp`), `cmp` result, request `readyState`/`source` | **was right** | read |
| `IDBFactory.open` version errors | **wrong**: three distinct WebIDL failures (non-finite, negative, zero), each with its own message; `1.5` is **not** an error — it coerces to 1, where frot rejected it | read |
| `DataError` / pending-`result` `InvalidStateError` texts | **wrong**: Gecko's generic wording, not the spec prose | read |
| `Screen.prototype` | **incomplete**: Gecko still ships `mozLockOrientation`, `mozUnlockOrientation`, `mozOrientation`, `onmozorientationchange`, `top`, `left`. frot published none | read |
| `ScreenOrientation.prototype` | **incomplete**: `lock`/`unlock`/`onchange` absent; `lock()` rejects `SecurityError: The operation is insecure.` outside fullscreen | read |
| `Intl` constructor enumerability | **wrong**: `Object.keys(Intl)` is `[]` on Firefox (12 non-enumerable constructors); frot's one was enumerable | read |
| `Intl.DateTimeFormat` tag | **wrong**: `[object Intl.DateTimeFormat]`, not `[object Object]` | read |
| `resolvedOptions()` shape, `gregory`, `latn` | **was right** | read |
| screen geometry 1280×720, DPR 1 | unchanged — the capture box's 1366×768 is a headless default (§8; *screen 1920×1080 since `bl-ca20`*) | **pinned** |
| `Intl` `timeZone: UTC` | unchanged — a host zone leaks entropy and varies output (§9) | **pinned** |
| canvas `10px sans-serif`, 300×150, PNG data-URL prefix, `[object TextMetrics]` | **was right** | read |

**What the corrections have in common.** Not one was stale. Every one was a
value invented at implementation time from the spec, from MDN, or from a
reasonable-sounding guess, and then asserted in a test — which froze the guess
and made it look verified. The spec is what a browser is *supposed* to do; a
fingerprinter reads what it *does*. Where those differ, frot was reproducing the
document instead of the browser.

**Left undone, filed rather than guessed at:** the canvas 2D gaps
(`getContextAttributes`, the `imageSmoothingQuality` frot exposes and Firefox does
not, five context properties, five `TextMetrics` fields) — `bl-d22f`, deferred
because `canvas.js` is at the 300-line cap and needs splitting first; the
structural shapes (`Worker.prototype` flattening EventTarget, `IDBKeyRange`'s
missing statics, and `crypto.subtle`, which `crypto.js` calls a §11 residual
though §11 has no such row — **that last clause is wrong; see §3.14**) — `bl-6438`; and `innerHeight === outerHeight`, a
window with no browser chrome, which is a deliberate model choice worth deciding
explicitly — `bl-9663` *(done 2026-11-23: §8, "Screen geometry")*. All three carry their measurements, so whoever takes them
starts from a read rather than a rebuild of the rig. The canvas one is now
written — §3.13.

---

### 3.13 The canvas 2D surface closed against those measurements (`bl-d22f`, 2026-08-12)

§3.12's canvas gaps, written. No rig was rebuilt and nothing was re-measured:
every value below is the reading `bl-1ab7` took off Firefox 153.0esr, so the
provenance of each is **read**, on that ball's lines.

| surface | what changed | provenance |
|---|---|---|
| `ctx.getContextAttributes()` | **added**: `{alpha: true, colorSpace: "srgb", desynchronized: false, willReadFrequently: false}`, that key order. It did not exist — a page calling it got a `TypeError` where every real browser answers | read |
| `ctx.imageSmoothingQuality` | **removed**: `'imageSmoothingQuality' in ctx` is FALSE on Firefox — Gecko does not implement it, and frot published it at a spec-derived `'low'` | read |
| `letterSpacing` `"0px"`, `wordSpacing` `"0px"`, `fontKerning` `"auto"`, `fontStretch` `"normal"`, `textRendering` `"auto"` | **added**, with the measured defaults | read |
| `TextMetrics` field set | **added** the five absent of twelve — `emHeightAscent`, `emHeightDescent`, `hangingBaseline`, `alphabeticBaseline`, `ideographicBaseline` — exactly what a font-metrics fingerprinter reads | read |
| `TextMetrics` field *placement* | **corrected**: the twelve are enumerable ACCESSORS on `TextMetrics.prototype`, in the measured order, and an instance owns nothing. frot defined seven own value properties, so `JSON.stringify(m)` dumped them where a real one gives `{}` | read (implied by §3.12's prototype-order reading) |

**Removing a capability is a coherence fix, not a regression.** The
`imageSmoothingQuality` deletion is the same class of correction as §3.11's
renderer string: frot presenting something the browser it claims to be does not
have. Coherence is bidirectional, and this was the only surface yet found where
frot over-claimed by *presence* rather than by value.

**What was deliberately NOT written.** The twelve `TextMetrics` magnitudes stay a
declared §11 residual — frot rasterises no glyph, so each is a slice of the same
seeded digest the bitmap expands from (`canvasexp.js` states this once for both).
Only the *field set and its order* are read; a font-plausible number would be
fiction with a straight face, and the tell being closed is the missing key.
Likewise `getContext('2d', {alpha: false})`: frot ignores the options argument, so
`getContextAttributes()` reports the measured defaults and does not echo a
requested attribute. Whether Gecko echoes one was never measured, so it is not
modelled — filed as unread rather than guessed.

**Structure.** `canvas.js` was at exactly the 300-line cap, which is why §3.12
deferred this. It split on the subject seam the residual already names: the
CONTEXT (state properties, draw API, digest fold, element bridge) stayed in
`canvas.js`, and the two DIGEST EXPANSIONS a page reads back — the bitmap and the
twelve metrics, plus the `ImageData` they arrive in — moved to `canvasexp.js`,
where the one §11 residual covering both is stated once. Prelude CPU cost of the
addition, measured over 300 release runs per binary: **+0.09 ms per run**, inside
the run-to-run noise (±0.06 ms) and against a §5 guard of 500 ms.


### 3.14 The structural shapes closed, and one false alarm (`bl-6438`, 2026-08-12)

§3.12's three structural gaps. Two were real and are written; the third was not a
gap at all. As in §3.13, no rig was rebuilt — every reading below is `bl-1ab7`'s,
off Firefox 153.0esr.

| surface | what changed | provenance |
|---|---|---|
| `Worker.prototype` | **corrected**: it owned eight properties and had no `EventTarget` in its chain. Firefox's owns exactly `["terminate","postMessage","onmessage","onmessageerror","onerror","constructor"]` and inherits from `EventTarget.prototype`. frot now matches that list, that order, and that link | read |
| `EventTarget` | **restructured**: its three methods moved from per-instance copies onto `EventTarget.prototype`, so it is one INTERFACE the event-bearing masquerades inherit (`Worker`, `SharedWorker`, `MessagePort`, `PermissionStatus`, `Notification`, `IDBRequest`, `AbortSignal`) rather than a constructor stamping three functions onto each object | read (via the Worker chain) |
| `IDBKeyRange` | **implemented**: statics `only`/`lowerBound`/`upperBound`/`bound` and a prototype of `includes`/`lower`/`upper`/`lowerOpen`/`upperOpen`, both enumerating in Firefox's measured order. It was presence-only, so `IDBKeyRange.bound(1, 2)` threw where Firefox returns an `[object IDBKeyRange]` | read (the two enumerations) |
| `crypto.subtle` | **no code change — the ball's premise was false.** §11 has carried a `crypto.subtle (WebCrypto)` row since 2026-07-21 (`04cee6a`), so `crypto.js`'s comment was honest. What misled the audit is that a bare "(§11)" appears in `crypto.js` AND in js.md, where §11 is *Non-goals* and has no such row. Both citations now name the document, and the §11 row gained the measurements | verified, no change |

**Why one shared EventTarget rather than six fixed prototypes.** The flattening
was not six bugs; it was one missing interface, copied. `worker.js`, `idb.js` and
`permissions.js` each carried a private `eventTarget(proto)` helper stamping three
no-op methods on. They now inherit the one interface, which also means a page's
own `dispatchEvent` on a worker or a permission status behaves as a real
`EventTarget`'s does — the no-op copies swallowed even the listeners a page
registered and dispatched itself. The registry and the interface moved out of
`loop.js` into `events.js`: `loop.js` owns WHEN the host fires (the §4.4/§5
lifecycle) and reaches the registry through one exported dispatch, which also
brought `loop.js` back under the 300-line cap it had drifted over. The fourth
private copy of the `onEvent` accessor maker — the one `bl-1ab7` missed in
`idb.js` — is deleted with them.

**What was deliberately NOT written.**

- **Only `Worker.prototype`'s own-property list was measured**, so only it was
  reordered (Gecko's WebIDL codegen puts `constructor` last; a JS function's
  `prototype` is born owning it first). `MessagePort`, `SharedWorker`,
  `PermissionStatus`, `Notification` and `IDBRequest` keep `constructor` first,
  because generalizing one reading across five unread prototypes is exactly the
  move §3.12 found had produced every wrong value in the tree. Filed: `bl-706b`.
- **`IDBKeyRange`'s range semantics** — what `lowerBound(5)` sets `upperOpen` to,
  what `bound(2, 1)` throws — are the spec algorithm, not a reading: only the two
  enumerations were measured. The `DataError` text is the one Gecko string
  `bl-1ab7` read; the WebIDL arity `TypeError` follows the template read off
  `IDBFactory.open`, with the per-method string unread. The statics' `.length`
  values follow WebIDL's rule (optional arguments excluded) and were not measured.
  Filed with `bl-706b`.
- **`crypto.subtle` is still absent.** Whether to publish a `SubtleCrypto` is a
  capability decision, not a correction, and it interacts with `isSecureContext`,
  which frot does not define at all (`crypto.subtle` is `[SecureContext]`, so a
  real Firefox on an `http:` page has none either). Filed with the measurements
  and the options: `bl-b0f8`.
  > **Decided 2026-11-17 (`bl-b0f8`): publish it, as a real implementation.**
  > `isSecureContext` is defined (§3.19); `SubtleCrypto` lands in `bl-0647`.

Prelude CPU cost of all of the above: **none measurable**. Over six interleaved
rounds of 300 release runs per binary, the new prelude came in ~0.7 ms per run
BELOW the old one (lower in five of six rounds) — three duplicated helpers and a
per-instance method stamp are gone — against a §5 guard of 500 ms.

---

### 3.15 Interface prototypes and IDBKeyRange, read off the binary (`bl-706b`, 2026-08-11)

§3.14 reordered `Worker.prototype` — the one prototype anyone had measured — and
deliberately left the other interfaces alone rather than generalize from a sample
of one. This reads them. Same rig: SHA-256-verified `153.0esr` tarball, profile
under `$HOME`, Marionette, Mesa forced to llvmpipe.

**`constructor` is last on all 41 interface prototypes read.** Not 40 of 41 —
all of them, across DOM, indexedDB, Web Audio, WebGL, workers, permissions and
events. A JS function's `prototype` is born owning `constructor` FIRST, so every
frot interface advertised its implementation language. The order Gecko's WebIDL
codegen produces is **operations, then attributes, then `constructor`**, and it
is not the order any spec text lists members in — `Worker`'s `terminate` precedes
`postMessage`, `IDBRequest` leads with `result`/`error` and ends its attributes
with `readyState`, `DOMTokenList` puts `replace` before `toggle` and `toString`
after `forEach`.

**The fix is one registry, not eighteen call sites.** `iface()` records every
interface it builds; a single `__frot_iface_seal()` in the final sweep re-places
`constructor` last on all of them once every prototype is complete. Sealing
inside `iface` alone does not work — anything a module defines afterwards lands
past the constructor — and asking each call site to re-seal is exactly the
call-site discipline the registry exists to remove. `iface` also gained a split
half, `__frot_ifaceattrs`, so a module can define its methods and *then* its
attributes and land in Gecko's order instead of being forced to declare every
attribute first.

*(A near-miss worth recording: the split was first published as `__frot_attrs`,
which is already the name of the Rust syscall `markup.js` uses to read an
element's attributes. The suite caught it immediately. The `__frot_*` namespace
is shared between syscalls and prelude helpers, and nothing enforces the split.)*

**`IDBKeyRange`, previously implemented from the spec algorithm, now read.**
`bl-6438` derived it correctly in most respects, and the measurement confirms:
`lowerBound(5).upperOpen` is `true`, `upperBound(5).lowerOpen` is `true`,
`only(5)` collapses to `lower === upper === 5`, the arities are 1/1/2/1 (optional
arguments do not count), and the per-method arity message really does follow the
`IDBKeyRange.only: At least 1 argument required, but only 0 passed` template that
had been extrapolated from `IDBFactory.open`. One thing it got wrong:
**`bound(1, 1, true, true)` throws `DataError`** — equal bounds with both ends
open describe an empty range and Gecko rejects it — while `bound(1, 1)` is fine.
frot accepted both.

**`getContext('2d', options)` echoes exactly two of the four attributes.** §3.13
left this unmeasured and refused to guess. Measured: `alpha` and
`willReadFrequently` come back as requested; `desynchronized` stays `false` and
`colorSpace` stays `'srgb'` even when `display-p3` is asked for. So it is not
"echo the bag" and not "ignore the bag" — it is two echoed, two pinned, which is
why guessing either way would have been wrong.

**`Notification` published three properties Firefox does not have.** `badge`,
`renotify` and `timestamp` are absent from a real 153esr notification — instance
and prototype both — and `actions` (a frozen empty array) was missing. `silent`
defaults to `false`, not `null`. `timestamp` was also the persona's one
non-deterministic value: it was `Date.now()`, so two runs of the same page
disagreed, against VISION principle 1.

| surface | verdict | provenance |
|---|---|---|
| `constructor` position, 41 prototypes | **wrong everywhere but `Worker`** — now sealed by the registry | read |
| member order: `IDBRequest`, `Screen`, `ScreenOrientation`, `Notification`, `NodeList`, `DOMTokenList` | **wrong**, now Gecko's | read |
| member order: `Worker`, `SharedWorker`, `MessagePort`, `PermissionStatus`, `Permissions`, `IDBFactory`, `IDBOpenDBRequest`, `IDBKeyRange`, `TextMetrics`, `EventTarget` | **already right** | read |
| `IDBKeyRange` ranges, arities, arity messages | right but for `bound(1,1,true,true)` | read |
| `getContext` attribute echo | **wrong** (ignored the bag) | read |
| `Notification` membership and defaults | **wrong** (3 extra, 1 missing, 1 default) | read |

**Left undone, recorded rather than guessed:** frot's instances expose their
`_`-prefixed backing slots to `Object.getOwnPropertyNames` where a real
Firefox instance exposes **nothing** — 10 own properties on a `Notification`, and
the same pattern behind audio, indexedDB, canvas and WebGL. Filed as `bl-3bdc`;
the golden probe carries the measurement with the assertion deliberately not
made, so nothing claims a shape frot does not have. `AbortSignal`'s `aborted`,
`reason` and `onabort` are instance data properties where Gecko has prototype
accessors — same class, same ball. `Crypto.prototype` is still missing `subtle`,
which is `bl-b0f8`'s decision to make.

### 3.16 Instances own nothing (`bl-3bdc`, 2026-08-12)

§3.15 measured where frot's interface **prototypes** diverged and filed what it
found on the **instances**. This closes that. The measurement, on the same rig
(SHA-256-verified `153.0esr` tarball, profile under `$HOME`, Marionette, Mesa
forced to llvmpipe):

```js
var n = new Notification("t", {body: "b", tag: "g"});
Object.getOwnPropertyNames(n)   // []
```

Empty. Every value a real notification answers comes from a
`Notification.prototype` accessor; the instance owns nothing. frot's answered a
**ten-entry list** of `_`-prefixed backing slots. `Object.getOwnPropertyNames`
reports non-enumerable properties too, so making them non-enumerable — which
every one of them already was — hid nothing: a page walking one instance read
frot's implementation rather than a WebIDL interface. The same slot pattern ran
through `PermissionStatus`, the Web Audio zoo, the canvas 2D and WebGL contexts,
the observers, `URL`/`URLSearchParams`, `DOMTokenList`, `Intl.DateTimeFormat`,
the plugin/mimeType shims, and — loudest of all, because every page touches one —
**every element**, whose arena id sat there as an own `_id`.

**One store, not thirty migrations.** `brand.js` already stated the principle for
its display-name registry: "a WeakMap so a branded function pins no extra
reference and never becomes enumerable state on any object a page can walk". The
slots moved into exactly that — one `__frot_slots(inst)` WeakMap for the whole
prelude, reached by the accessors — and `__frot_ifaceattrs` grew the shape that
makes it a one-liner per interface: an attribute named with no getter reads the
backing slot of the same name, so `iface('AudioNode', ['context',
'numberOfInputs', 'numberOfOutputs'])` is the whole declaration. A companion
`__frot_rwattrs` does the settable half, with an optional hook for the write's
side effect (a fingerprint-digest fold, a reflected attribute write). Nine local
`def`/`slot`/`slotGetter`/`hidden` helpers — one per capability module, each a
private re-invention of the same four lines — were deleted.

Three consequences fell out of the same move:

- **`_`-prefixed members on PROTOTYPES went too.** `BaseAudioContext.prototype._fold`,
  `Node.prototype._clear`, `URL.prototype._setQuery`, `URLSearchParams.prototype._changed`,
  `XMLHttpRequest.prototype._done` and `AudioContext.prototype._baseLatency`/`_outputLatency`
  were own names on lists a page reads directly. Each is now a module-local
  function (published on the existing non-enumerable `__frot_*` seam where two
  modules share it), so the prototype lists carry WebIDL members only.
- **Concrete audio nodes gained their real prototypes.** `frequency`, `type`,
  `maxChannelCount` and the rest were stamped onto each instance at construction;
  they are now accessors on `OscillatorNode.prototype` &c., which is both where
  WebIDL puts them and the only place that leaves the instance empty.
- **`AbortSignal`/`AbortController` are interface-shaped.** `aborted`, `reason`,
  `onabort` and `signal` were instance data; they are prototype accessors now,
  with `onabort` going through the one `__frot_onevent` maker (whose own `_on_*`
  slot moved into the store, fixing every event handler on every interface at
  once).

| surface | verdict | provenance |
|---|---|---|
| `Notification` instance own-property list | **`[]` on the binary**, 10 slots in frot — now `[]` | read |
| every other registry-built interface's instances | own nothing (WebIDL: members live on the interface prototype) | spec |
| `Plugin` instances own their indices (`0,1`) | correct — a legacy platform object's indexed properties really are own properties | spec |

**Left undone, recorded rather than guessed.** A second family remains, and it
is *not* this one: objects frot never built an interface for at all, which own
their whole surface as instance data — `document`, `location`, `history`,
`localStorage`, `performance`, `CSSStyleDeclaration`, `MediaQueryList`,
`XMLHttpRequest`, `Response`, `Headers`, `Event`, `DOMRect`, `ImageData`, and the
`DocumentFragment` stand-in. Fixing those means *building* the interfaces, and a
prototype needs its member list and Gecko's order for it — which is a
measurement, not a refactor. None of it is asserted here. Filed as `bl-643d`.

### 3.17 The interfaces frot never built, read off the binary (`bl-643d`, 2026-08-12)

§3.16 closed the instances of every interface frot **had**. This closes the
second family it named: the host objects frot never built an interface for at
all — plain object literals and hand-rolled constructors whose entire surface was
own data, so a page walking one read frot's implementation where Gecko has an
empty instance and a prototype full of accessors.

Fixing them meant *building* the interfaces, and a prototype needs its member
list **and Gecko's member order**, which is a measurement. Same rig as §3.15/
§3.16: the official Mozilla `linux-x86_64` en-US tarball `firefox-153.0esr.tar.xz`,
SHA-256 verified against Mozilla's published `SHA256SUMS`
(`fcf81e87…9c71`) and never the distro snap (§2), `application.ini` `BuildID`
`20260716160951` — the same binary §3.10 pinned the persona from. Headless from a
profile under `$HOME`, driven over Marionette, Mesa forced to llvmpipe. Three
rounds: the member lists and orders, then the property *descriptors*, then the
behaviours the first two left open. The rig checked itself first — it reproduced
`Event.prototype` and `ImageData.prototype` character-identically to `bl-706b`'s
independent capture three weeks earlier.

**The premise was wrong for one of the thirteen, and reading it first is the only
reason that was caught.** `Location.prototype` owns **only `constructor`**: a
real `location` owns its whole surface as own properties, because `Location` is
`[LegacyUnforgeable]` and every member must be non-configurable so a cross-origin
page cannot redefine it. frot's plain-object `location` was therefore already the
right *shape*; what was wrong was the order (`origin` was last, Gecko has it
second), two missing members (`ancestorOrigins`, `valueOf`), and descriptors a
page could overwrite where Gecko's cannot be. Moving it onto a prototype — the
"fix" this ball was filed to apply — would have made it *less* like Firefox.

**`ImageData.colorSpace` does not exist on 153esr.** Not on the prototype, not on
the instance; `new ImageData(1,1).colorSpace` is `undefined`. frot published it as
`'srgb'` and the golden oracle asserted it — a member no Firefox has, inherited
from the 140esr era and never re-read. Removed. (`getContextAttributes()
.colorSpace` is a different object and stays: §3.15 measured that one present.)

**A real `Event` instance owns exactly one property.** `isTrusted` — an
enumerable, **non-configurable** accessor reading `false` for a page-constructed
event — and frot published it nowhere. "Instances own nothing" (§3.16) is the
rule, and this is its one measured exception; it was added, not flattened away.

| surface | verdict | provenance |
|---|---|---|
| `Storage`, `History`, `Performance`, `MediaQueryList` | **whole surface was instance data** — now prototypes in Gecko's order | read |
| `Location` | premise refuted: Gecko's own instance owns everything (`[LegacyUnforgeable]`); order + 2 members + descriptors fixed | read |
| `CSSStyleDeclaration` / `CSSStyleProperties` | two interfaces, not one; the tag is `[object CSSStyleProperties]` | read |
| `DOMRect` / `DOMRectReadOnly` | `DOMRect` subclasses the read-only one and re-declares only the four settable members | read |
| `XMLHttpRequest` / `XMLHttpRequestEventTarget` | the `on*` handlers are a separate parent interface over `EventTarget`; constants on ctor **and** prototype, non-writable | read |
| `Response`, `Headers`, `Request` | member order; instances own nothing; `new Response(x)` is status 200 | read |
| `Event` instance owns `isTrusted` (`false`, non-configurable) | **frot published it nowhere** — added | read |
| `ImageData.colorSpace` | **absent on 153esr** — frot invented it | read |
| `history.scrollRestoration`, `DOMRect` x/y/width/height, `cssText` | the only settable attributes among them | read |
| computed-style refusals (`NoModificationAllowedError`, three exact messages) | verbatim | read |
| `location.ancestorOrigins` is an empty `DOMStringList` (`item`, `contains`, `length`) | read; empty is the honest value — one arena, no frames (js.md §11) | read |
| `constructor` last on all of them | via the one `__frot_iface_seal`, per §3.15 | read |

**Left undone, recorded rather than guessed.**

- **`Document`/`HTMLDocument` is not built.** Measured and written down here so
  the next agent starts from the reading: `Document.prototype` carries **232**
  members, `HTMLDocument.prototype` carries only `constructor`, the chain is
  `HTMLDocument → Document → Node → EventTarget`, the tag is
  `[object HTMLDocument]`, and a real `document` owns **exactly one** property —
  `location`. frot's `document` owns 37. It is the largest surface here by an
  order of magnitude, six prelude modules assign onto it, and making it a real
  `Node` subclass is a host change (frot's `document` has no arena node id), not
  a shape change. Filed as its own ball.
- **A computed style's 383 indexed properties.** A real one enumerates every
  longhand — `length` is 383, `item(0)` is `accent-color`, each index an own
  property. frot computes the js.md §8 subset, so it can neither list 383
  honestly nor pass its four off as that list. `length` is 0 and the indices are
  absent.
- **`DocumentFragment`'s parent is `Node.prototype`** on the binary, and
  `appendChild`/`insertBefore`/`removeChild`/`childNodes`/`firstChild` come from
  there. frot's fragment was a staging object *outside* the arena, so those five
  sat on `DocumentFragment.prototype` under `EventTarget`. *Closed by `bl-de06`
  (§3.21): the fragment is an arena node and inherits `Node.prototype`.*
- **A populated `Storage`'s key order.** Its keys are own properties on the
  binary (asserted), but the binary answered in neither insertion nor sorted
  order — its internal hash order, which a deterministic tool cannot reproduce
  (VISION principle 1). frot answers in insertion order and claims nothing more.
- **`navigator.webdriver` is `true` under Marionette.** A capture distortion of
  the rig, not a persona fact; frot's `false` is correct and unchanged.

Cost: the prelude grew 5,664 → 6,021 lines, **+1.2–1.5 ms CPU per run** (debug
build, 120 interleaved A/B pairs) against the then-enforced §5 margin of 500 ms (half of `EXEC_CPU_MS` = 1,000;
the guard was retired by bl-e684). The canvas, WebGL and audio fingerprint digests are
byte-identical across the change — the golden oracle pins them across two
independent invocations and both still match.

### 3.18 The challenge round trip measured — a null on access (`bl-15ff`, 2026-11-17)

**Question asked.** `challenge.md` is built: frot now executes a declared
challenge's own script and re-issues the navigation the token earns. §14 item 1
narrowed its null to the identity epic and said this path owed its own
measurement. **Does Amazon now return its page?**

**Method.** Release build of the `bl-15ff` worktree.
`frot https://www.amazon.com/ --js --out text` ×3, plus the `challenge.md` §8
controls, once each. **Egress: the machine the session ran on — not verified to
be the reference egress of §3** (no address is recorded to compare against), so
unlike §3.8–§3.10 this section does not claim sameness.

**Result — no. A null, and not the one that was predicted.**

| target | envelope | `challenge` block |
|---|---|---|
| www.amazon.com/ `--js` ×3 | `needs:["human"]`, 202, `js:{scripts:3, errors:2, settled:true}` | `{declared:"x-amzn-waf-action", rounds:0, passed:false}` |
| www.amazon.com/ (no `--js`) | `needs:["js"]`, 202 | same, no `js` block |
| www.reddit.com/ `--js` | `needs:["human"]`, 200, `js:{scripts:1, errors:1, settled:true}` | `{declared:"retry-after", rounds:0, passed:false}` |
| www.g2.com/ `--js` | `error{http.403}` | none |
| stackoverflow.com/questions `--js` | `error{http.403}`, `cf-mitigated: challenge`, `server: cloudflare` | none |
| wikipedia, lobste.rs, HN, react.dev `--js` | `ok` ×3, `needs:["js"]` | none |

`rounds:0` on Amazon means the second navigation was **never issued**: the
challenge script ran and left the request unchanged. Traced: `challenge.js`
loads, GETs `…/inputs?client=browser` from the token host (200), then calls
`crypto.subtle.importKey("raw", <32 bytes>, {name:"AES-GCM"}, …, ["encrypt"])`
— and frot has no `crypto.subtle` (§11). It also reads `TextEncoder`,
`requestIdleCallback`, `Blob` and `FormData`, all absent. No token, no POST, no
cookie. Filed one ball per gap: `bl-0647` (`crypto.subtle`, the hard stop),
`bl-53b7`, `bl-b584`, `bl-78c5`, `bl-6eb9`.

**What it changes.**

1. **§3.9's "there is no capability gap to file for Amazon" is withdrawn.**
   It was true while the challenge was never executed; executing it found five.
2. **IP/ASN reputation (§14 item 2) is still untested for Amazon.** The
   falsifier `challenge.md` §8 named — still challenged *after* a passed round —
   cannot fire until a round is passed.
3. **Two things changed for a caller regardless:** a declared challenge without
   `--js` now says `needs:["js"]`, and every declared challenge carries the
   `challenge` block.
4. **stackoverflow is back to a Cloudflare 403** (it returned 200 in §3.6/§3.8)
   and carries `cf-mitigated: challenge`. At 403 it is the error path by design,
   so the round trip does not run for it; whether it should is `bl-a7c5`.
   *(2026-11-20, `bl-a7c5`: it now does — a vendor-declared challenge enters
   the round trip at any status; measured, not passed, `challenge.md` §11.5.)*
5. **No false positive.** No page that declares nothing gained a `challenge`
   block or a second request.

> **Continued 2026-11-17.** The gaps named here are being closed in order; each
> re-run of this measurement is a row in `challenge.md` §11.4.

> **Passed 2026-11-17 (`bl-6eb9`).** With a real `crypto.subtle` and
> `FormData`, `frot https://www.amazon.com/ --js --out text` returns the home
> page: `status:"ok"`, 200, `challenge:{declared:"x-amzn-waf-action", rounds:1,
> passed:true}`, on 4 runs of 5 (the fifth got an undeclared 200 with no text —
> `bl-eed9`). Same caveat as above: this session's egress, not verified to be
> the §3 reference egress. Items 1–2 of "What it changes" are thereby
> superseded: the gaps that mattered were two, and IP reputation is **not**
> what gates this target from this egress.
>
> **Final tally 2026-11-17 (`bl-78c5`, `challenge.md` §11.4):** 15 `--js` runs
> since the first pass — every one of the 11 declared challenges passed; 4
> runs got an undeclared 200 with no text (`bl-eed9`). *(2026-11-20: that 200 is
> Akamai Bot Manager's interstitial, `challenge.md` §11.6.)* The challenge Amazon
> serves is a 1 KiB padding upload, not a proof-of-work. Controls unchanged:
> reddit honest stop, g2 and stackoverflow 403, no false positive.

### 3.20 The Web APIs the challenge path reads, read off the binary (`bl-6eb9` onward, 2026-11-17)

Same rig and method as §3.19. One subsection per interface, added by the ball
that built it.

**`FormData` (`bl-6eb9`).**

| fact | value | provenance |
|---|---|---|
| `Object.getOwnPropertyNames(FormData.prototype)` | `append, delete, get, getAll, has, set, entries, keys, values, forEach, constructor`; `[Symbol.iterator] === entries`; parent `Object.prototype`; an instance owns nothing | read |
| `.length` | `FormData` 0; `append` 2, `delete` 1, `get` 1, `getAll` 1, `has` 1, `set` 2, `entries`/`keys`/`values` 0, `forEach` 1 | read |
| values | a non-`Blob` value is stringified (`2` → `"2"`, `undefined` → `"undefined"`, `null` → `"null"`); `get` of a missing name is `null`; `set` replaces the first entry of the name in place and drops the others | read |
| `Content-Type` of a `FormData` body | `multipart/form-data; boundary=----geckoformboundary` + 31 or 32 lowercase hex digits (32 in 33 of 40 samples), fresh per body | read |
| body | per entry `--<b>\r\nContent-Disposition: form-data; name="<name>"\r\n\r\n<value>\r\n`, then `--<b>--\r\n`; an empty `FormData` is the closing line alone | read |
| escaping | every `\r\n`, lone `\r` and lone `\n` in a name or value becomes `\r\n`; then in a **name** `\r`→`%0D`, `\n`→`%0A`, `"`→`%22`; non-ASCII is raw UTF-8 | read |
| errors (`TypeError`) | `FormData.append: N is not a valid argument count for any overload.` (also `set`); `FormData.get: At least 1 argument required, but only 0 passed` (also `getAll`, `has`, `delete`); `FormData.forEach: Argument 1 is not an object.`; `FormData constructor: Argument 1 is not an object.` (`5`, `null`); `…Argument 1 does not implement interface HTMLFormElement.` (`{}`, a `<div>`); `'get' called on an object that does not implement interface FormData.` | read |
| a `Blob` value | becomes a `File` (name `blob`, or the third argument) and serializes with `; filename="…"` and its own `Content-Type` part header | read |
| iterators | `[object FormData Iterator]`, prototype owning `next` | read |

*As built:* `src/js/prelude/formdata.js`; `fetch`/XHR send one as the multipart
text above (`net.js`). **Short of Firefox, declared (§11):** `new
FormData(<form>)` is refused with a `frot:` `TypeError` rather than answered
with an empty or guessed entry list; the iterators are array iterators. *(A
`Blob` value is a `File` since `bl-1af2`, 2026-12-18; a `FormData` holding one
still cannot be POSTed — the request path is text-only.)*

**`TextEncoder` / `TextDecoder` (`bl-53b7`).**

| fact | value | provenance |
|---|---|---|
| `TextEncoder.prototype` | `encode` (length 0), `encodeInto` (2), `encoding` (getter), `constructor`; `TextEncoder.length` 0; an instance owns nothing | read |
| `TextDecoder.prototype` | `decode` (0), `encoding`, `fatal`, `ignoreBOM` (getters, no setters), `constructor`; `TextDecoder.length` 0 | read |
| `encode` | a `Uint8Array`; no argument or `undefined` → empty; `12` → `"12"`, `null` → `"null"`; a lone surrogate → `EF BF BD`; a constructor argument is ignored (`encoding` is always `utf-8`) | read |
| `encodeInto("a€😀", 5 bytes)` | `{read: 2, written: 4}`, own keys `read, written`; a non-`Uint8Array` destination: `TypeError: TextEncoder.encodeInto: Argument 2 does not implement interface Uint8Array.` | read |
| labels meaning UTF-8 | `utf-8`, `utf8`, `unicode-1-1-utf-8`, `unicode11utf8`, `unicode20utf8`, `x-unicode20utf8`; case-insensitive, surrounding whitespace ignored | read |
| other labels | `latin1`/`ascii`/`iso-8859-1` → `windows-1252`, `utf-16` → `utf-16le`, `utf-16be`, `gbk`, `shift_jis`, `x-user-defined` all decode; `replacement` and unknown labels: `RangeError: TextDecoder constructor: The given encoding 'nope' is not supported.` | read |
| malformed UTF-8 | one U+FFFD per maximal invalid prefix: bytes `61 FF 62 C0 80 ED A0 80 F0 9F 98` decode to `a`, FFFD, `b`, then six FFFD; a truncated sequence at the end is one FFFD | read |
| BOM | a leading `EF BB BF` is dropped unless `ignoreBOM`; split across `{stream:true}` chunks it is still dropped; each completed decode starts fresh | read |
| `{stream: true}` | an incomplete sequence is held; `decode()` with no argument flushes it as U+FFFD | read |
| `fatal` | `TypeError: TextDecoder.decode: Decoding failed.` — on malformed input and on a stream ended mid-sequence | read |
| argument errors | `TypeError: TextDecoder.decode: Argument 1 could not be converted to any of: ArrayBufferView, ArrayBuffer.`; `decode()` → `""` | read |

*As built:* `src/js/prelude/encoding.js`, pure JS — the encoder and the WHATWG
UTF-8 decoder state machine, no syscall. **Short of Firefox, declared (§11):
UTF-8 only.** Every other label Firefox decodes is refused with the
`RangeError` above.

**`requestIdleCallback` / `IdleDeadline` (`bl-b584`).**

| fact | value | provenance |
|---|---|---|
| `requestIdleCallback`, `cancelIdleCallback` | own properties of the window: writable, enumerable, configurable; `.length` 1 each | read |
| `IdleDeadline.prototype` | `timeRemaining` (length 0), `didTimeout` (getter), `constructor`; `new IdleDeadline()` is `Illegal constructor.`; an instance owns nothing | read |
| handles | their own sequence from 1 (`1`, `2`, …), not the timer ids | read |
| order | a microtask, then a `setTimeout(…, 0)` queued **after** the request, then the idle callback; idle callbacks in request order; one requested inside an idle callback runs in a later period, after a zero timeout queued beside it | read |
| the callback | one argument; `didTimeout` `false`; `timeRemaining()` a number in `[0, 50]` (15.58 on the capture); after the callback returns, `timeRemaining()` is `0` | read |
| `{timeout: 1}` | `didTimeout` `true` on the capture (the idle period came later than 1 ms) | read |
| errors (`TypeError`) | `Window.requestIdleCallback: At least 1 argument required, but only 0 passed`; `…Argument 1 is not an object.` (`null`, a string); `…Argument 1 is not callable.` (`{}`); `…Argument 2 can't be converted to a dictionary.` (`5`); `Window.cancelIdleCallback: At least 1 argument required, but only 0 passed`; `'timeRemaining' called on an object that does not implement interface IdleDeadline.` | read |
| `cancelIdleCallback(<unknown>)` | `undefined`, no error | read |

*As built:* `src/js/prelude/idle.js` over the virtual-clock timer queue
(`loop.js`'s `__frot_idle_hook` seam). An idle callback is queued 1 ms out and
the loop runs every ordinary timer due at that instant first, which reproduces
the measured order. `timeRemaining()` counts down from `min(50 ms, time to the
next due timer)` on the observable clock. **Declared (§11):** the virtual page
is idle as soon as its due timers have run, so `didTimeout` is always `false`
and the `timeout` option has no effect.

**`document.scripts` (`bl-c296`).**

| fact | value | provenance |
|---|---|---|
| descriptor | an accessor on `Document.prototype`: enumerable, configurable, no setter, getter `get scripts` | read |
| value | `[object HTMLCollection]` of every `<script>` in the document, tree order; own keys are its indices; `item(n)` past the end is `null`; `namedItem(id)` and `collection[id]` find a script by id | read |
| liveness | **one live object**: `document.scripts === document.scripts`, and a held reference grows and shrinks as scripts are inserted and removed (`[1, 2, 1]`); a created-but-detached `<script>` is not in it | read |

*As built:* an accessor on frot's `document` (`doc.js`) returning the
`HTMLCollection` of `querySelectorAll('script')`. **Short of Firefox, already
declared:** like every collection frot hands out (js.md §3) it is a snapshot
taken at each read, not one live object; and it sits on the `document` object
rather than a `Document.prototype` frot does not have (`bl-9f79`).

**`Blob` and blob: URLs (`bl-78c5`).**

| fact | value | provenance |
|---|---|---|
| `Blob.prototype` | `slice`, `stream`, `text`, `arrayBuffer`, `bytes` (all length 0), `size`, `type` (getters), `constructor`; `Blob.length` 0; parent `Object.prototype`; an instance owns nothing | read |
| parts | any iterable; a string is UTF-8 (a lone surrogate → `EF BF BD`); an `ArrayBuffer` or any view contributes its bytes (a `Uint16Array` of 2 → 4); a `Blob` its bytes; anything else its `String()`; no argument, or `undefined` → empty | read |
| `type` | lowercased when every character is printable ASCII (`0x20`–`0x7E`), else `""`; `5` → `"5"`, `null` → `"null"`, `undefined` → `""` | read |
| `endings: "native"` | every `\r\n` and lone `\r` in a **string** part becomes `\n` (Linux); `"transparent"` leaves them | read |
| `slice(start, end, type)` | relative indices clamped like an array's (`slice(-100, 100)` whole, `slice(4, 2)` empty, `1.9` → 1, `"1"` → 1, `NaN` → 0); the slice's type is the third argument or `""`, never the parent's; a new `Blob` every time | read |
| readers | `text()` (UTF-8 decode: malformed → U+FFFD, leading BOM dropped), `arrayBuffer()`, `bytes()` (`Uint8Array`) — each a `Promise`; a wrong receiver **rejects** `'text' called on an object that does not implement interface Blob.`; the `size` getter throws the same wording with `'get size'` | read |
| constructor errors (`TypeError`) | `Blob constructor: Argument 1 can't be converted to a sequence.` (a string, `{}`, `null`); `…Argument 2 can't be converted to a dictionary.` (`5`); `…'x' (value of 'endings' member of BlobPropertyBag) is not a valid value for enumeration EndingType.` | read |
| `URL` statics | `parse`, `canParse`, `createObjectURL`, `revokeObjectURL`; the last two length 1, writable, enumerable, configurable | read |
| `createObjectURL(blob)` | `blob:https://example.com/<v4 uuid>`; **`blob:null/<uuid>` on a `file:` page**; a new URL per call; `{}` → `TypeError: URL.createObjectURL: Argument 1 could not be converted to any of: Blob, MediaSource.`; no argument → `…At least 1 argument required, but only 0 passed` | read |
| `revokeObjectURL` | `undefined` for anything, including an unknown URL | read |
| loading a blob: URL | `fetch` → 200 with the blob's `type` as `content-type`; XHR likewise, plus `content-length`; after revocation `TypeError: NetworkError when attempting to fetch resource.` | read |
| in a `FormData` | a `Blob` value reads back as a `File`; `append("a", "str", "name")` → `TypeError: FormData.append: Argument 2 is not an object.` | read |

*As built:* `src/js/prelude/blob.js`, pure JS over `encoding.js`'s codec.
**Short of Firefox, declared (§11):** no `stream()` *(built 2026-11-24,
`bl-96f7`: a byte stream, js.md §16)*; a blob: URL is minted
correctly but **nothing loads it** — `fetch`/XHR of one fails as a network
error, and `new Worker(blobURL)` constructs and never runs (the standing Worker
residual); a `FormData` holding a `File` cannot be POSTed — the request path
is text-only, `challenge.md` §3; `URL.parse`/`URL.canParse` are absent.
*(`FileReader` was built in `bl-8c46` and `File` in `bl-1af2`, both below.)*

**`File` (`bl-1af2`, 2026-12-18).** Read by the Akamai sensor script eBay's
challenge page loads (`bl-c7ad`): it names the global bare, so its absence
threw before the script did anything.

| fact | value | provenance |
|---|---|---|
| `Object.getOwnPropertyNames(File.prototype)` | `name, lastModified, webkitRelativePath` (getters `get name`…, no setters), `constructor`; parent `Blob.prototype`, and `File`'s own prototype is `Blob`; `File.length` 2; an instance owns nothing; `String(file)` is `[object File]` | read |
| `new File(parts, name, options)` | parts and `type`/`endings` exactly as `Blob`; `name` is the argument's string (`5` → `"5"`, `null` → `"null"`, `"a/b"` kept, a lone surrogate → U+FFFD); `webkitRelativePath` is `""`; there is no `lastModifiedDate` | read |
| `lastModified` | the option as a `long long`: `"7"` → 7, `1.9` → 1, `-3` → -3, a `Date` → its time, `NaN`/`null`/`Infinity`/`2**70` → 0; absent or `undefined` → the current time, an integer | read |
| errors (`TypeError`) | `File constructor: At least 2 arguments required, but only N passed`; `…Argument 1 can't be converted to a sequence.` (`5`, a string, `{}`, `null`, **and `undefined`** — a `Blob`'s parts may be omitted, a `File`'s may not); `…Value can't be converted to a dictionary.` (options `5` — not `Blob`'s wording); the `endings` message is `Blob`'s; `'get name' called on an object that does not implement interface File.` (a `Blob` receiver; likewise the other two getters) | read |
| as a `Blob` | `size`, `type`, `text()`, `FileReader`, `createObjectURL` all read a `File`; `slice()` of one is a plain `Blob` | read |
| in a `FormData` | a `Blob` value is stored as a `File` named `blob` with the blob's type and the current time (the same object on every `get`); a `File` is stored as itself; a third argument names the file — `null` → `"null"`, `7` → `"7"`, an explicit `undefined` is no argument — and a `File` so named is a renamed copy keeping its `lastModified` and type | read |

*As built:* `src/js/prelude/blob.js` (`File`) and `formdata.js` (the
conversion), pinned in `src/js/tests/file.rs`. **Short of Firefox, declared:**
Firefox converts the parts before the name; frot checks that the parts are
iterable, converts the name, then reads the parts — the same result unless an
iterator and a `toString` both have side effects.

**On the `Worker` warning `bl-78c5` carried.** Measured (`challenge.md` §11.4):
the challenge script's `Worker`/`createObjectURL` text is a bundled library's
CPU-core estimator that the challenge path never calls, so an executing
`Worker` is **not** required for Amazon, and none was built. The hazard is
real in general and is now slightly wider: a script that feature-tests `Blob`
and then waits on a Blob-URL worker waits forever in frot.

**`Image` and `HTMLImageElement` (`bl-1404`, 2026-11-20).**

| fact | value | provenance |
|---|---|---|
| the globals | `Image` and `HTMLImageElement`: functions, `.length` 0, writable, non-enumerable, configurable; `Image.prototype === HTMLImageElement.prototype`; `Image()` without `new` → `TypeError: Image constructor: 'new' is required`; `new HTMLImageElement()` → `TypeError: Illegal constructor.` | read |
| `new Image()` | an `<img>` (`tagName` `IMG`, `outerHTML` `<img>`) in the page's document with no parent; owns no properties; `instanceof` `Image`, `HTMLImageElement` and `HTMLElement` | read |
| `new Image(w, h)` | sets the `width`/`height` **attributes**, converted as `unsigned long` (`'7'` → 7, `2.7` → 2, `-1` → 0); the height is only read when a width was passed (`new Image(undefined, 5)` → `<img>`) | read |
| before any `src` | `complete` `true`, `naturalWidth`/`naturalHeight` 0, `width`/`height` 0, `src` and `currentSrc` `""`; nothing fires | read |
| `img.src = url`, synchronously | the attribute is set (`src` reads back resolved), `complete` **`false`**, `naturalWidth` 0, `currentSrc` `""` | read |
| …then, the image exists | `load`; `naturalWidth` its width; `complete` `true` | read |
| …a 404, a refused connection, a non-image `data:` URL, `src = ""` | `error` (an `Event`); `naturalWidth` 0; `complete` `true` | read |
| …a valid `data:image/gif` | `load`, with its real size, no network | read |
| …with images blocked (`permissions.default.image = 2`), the image exists | `error`; `naturalWidth` 0; `complete` `true` | read |
| `HTMLImageElement.prototype` | `decode, alt, src, srcset, crossOrigin, useMap, referrerPolicy, isMap, width, height, decoding, loading, fetchPriority, naturalWidth, naturalHeight, complete, name, align, hspace, vspace, longDesc, border, sizes, currentSrc, lowsrc, x, y, constructor`; parent `HTMLElement.prototype` | read |

*As built:* `src/js/prelude/image.js`. `new Image()` is the node
`document.createElement('img')` makes; `HTMLImageElement` matches any `<img>`
by tag, like frot's other element interfaces. **The decision, and it is a
choice (`pinned`), not a reading:** frot fetches no image and decodes none, so
in frot **an image never arrives.** Assigning `src` sets the attribute and
sends no request; neither `load` nor `error` ever fires; `complete` is `false`
while there is a non-empty `src` and `true` otherwise; the natural size is 0.
Every one of those values is what the binary reports in the instant after the
assignment (row 5) — frot holds that instant for the whole run. It is the same
for a parsed `<img>`, a created one and `new Image()`, which is why it was
chosen: it changes nothing an existing `<img>` already did. **A beacon (`new
Image().src = url`) is therefore not sent.** The alternatives — fail every
image the way a Firefox with images blocked does (row 9), or send the GET —
are a decision with consequences beyond this interface, filed as `bl-91a4`.
**Short of Firefox, declared (§11):** a page that waits for an image's `load`
or `error` waits until the run ends; a `data:` image does not load; no
`decode()`; `width`/`height` are the attributes only (no layout or intrinsic
size behind them); `alt`, `loading`, `decoding`, `crossOrigin`, `x`, `y` and
the rest are not IMG properties; `HTMLImageElement.prototype` owns only
`constructor`.

> **Superseded 2026-11-22 (`bl-91a4`; Mark: "stop hanging").** frot now
> follows row 9 — a Firefox with images blocked — for every `<img>`, except
> that a `data:` image it can size loads (row 8): `js.md` §7 "Images" states
> the rule. `decode()`, the 27 prototype members and `width`/`height` falling
> back to the natural size are built. Measured for it, same rig:
>
> | fact | value | provenance |
> |---|---|---|
> | a `data:` PNG/GIF/JPEG cut after its header (or with junk after the header) | `error` — a header is not an image | read |
> | PNG bytes declared `text/plain` | `load` (sniffed); SVG declared `text/plain`: `error` | read |
> | BMP, ICO, WebP (`VP8 `, `VP8L`, `VP8X`), progressive JPEG | `load`, real size | read |
> | SVG `width="40px" height="30.6"` / `viewBox="0 0 80 60"` only / `width="40"` + that viewBox / neither / `width="50%" height="20em"` | 40×31 / 300×225 / 40×30 / 300×150 / 300×320 | read |
> | SVG without the SVG namespace, or unclosed | `error` | read |
> | `load`/`error` event | an `Event`, `isTrusted` `true`, `bubbles` `false`; `currentSrc` is the URL in both cases (`""` for `src=""`) | read |
> | parsed `<img>` events vs `window` `load` | both images' events first, then `load` | read |
> | `decode()` | `.length` 0; resolves `undefined` once loaded; rejects `EncodingError` "Invalid image request." (no `src`, `src=""`, or `src` changed while pending), "Invalid encoded image data." (failed) | read |
> | `crossOrigin` | `null` absent; `""`/invalid → `"anonymous"`; `"USE-credentials"` → `"use-credentials"`; set `null` removes the attribute | read |
> | `decoding` / `loading` / `fetchPriority` | `auto`/`eager`/`auto` absent or invalid; keywords lowercased | read |
> | `referrerPolicy` | `""` absent or invalid | read |
> | `hspace="-3"` / `"7"` | 0 / 7; `longDesc`, `lowsrc` resolve as URLs; `isMap` is a boolean attribute | read |
> | the image request, parsed `<img>` and `new Image()` alike | `Accept: image/avif,image/webp,image/png,image/svg+xml,image/*;q=0.8,*/*;q=0.5`, `Sec-Fetch-Dest: image`, `Sec-Fetch-Mode: no-cors`, `Referer` the page; `Priority: u=4, i` parsed, `u=5, i` scripted | read |
>
> **Amended 2026-11-24 (`bl-49f1`; Mark's ruling: fetch images behind
> `--images`, default off).** frot now sends the image request above when
> `--js --images` is given (`js.md` §7 "Images", amended note). The row's
> "parsed / scripted" was read off too few cases; re-measured on the same rig
> (a local HTTP/1.1 server logging each request, viewport 1280×720):
>
> | fact | value | provenance |
> |---|---|---|
> | `Priority` | `u=4, i` for an `<img>` in the document as its request starts — parsed, `createElement` then appended then `src` set, or `innerHTML` into a connected element; `u=5, i` for a detached one — `new Image()`, a `createElement('img')` never appended, `innerHTML` into a detached `<div>` — **and for a `loading=lazy` image**, even a parsed one in view | read |
> | headers, in order, every image request | `User-Agent`, `Accept` (as above), `Accept-Language`, `Accept-Encoding`, `Connection`, `Referer` (the page), `Sec-Fetch-Dest: image`, `Sec-Fetch-Mode: no-cors`, `Sec-Fetch-Site`, `Priority`; no `Range` | read |
> | a 404 whose body is a whole GIF / a 200 GIF declared `text/plain` / a 200 GIF cut to 20 bytes | `load`, `naturalWidth` 1 / `load` (sniffed) / `error` | read |
> | `loading=lazy`, parsed, at `top` 1300 px / 1318 px; `left` 1700 px / 1879 px; `top` −599 px / −601 px | requested / not; requested / not; requested / not — consistent with a 600 px root margin on a root that excludes the classic scrollbars | read |
> | `loading=lazy` with `visibility:hidden`, with `width=0 height=0`, with `display:none` | requested, requested, never | read |
> | `loading=lazy` far below the fold, and a lazy `new Image()` | never requested; `complete` `false`; no event | read |
> | a 37×23 AVIF (libaom still picture) served `image/avif`; the same file cut where its `mdat` box starts | `load`, 37×23; `error` | read |

**`FileReader` and `ProgressEvent` (`bl-8c46`, 2026-11-20).**

| fact | value | provenance |
|---|---|---|
| `FileReader.prototype` | `readAsArrayBuffer, readAsBinaryString, readAsText, readAsDataURL` (length 1), `abort` (0), `readyState, result, error` (getters), `onloadstart, onprogress, onload, onabort, onerror, onloadend`, `EMPTY, LOADING, DONE`, `constructor`; parent `EventTarget.prototype`; `FileReader.length` 0; statics `EMPTY`/`LOADING`/`DONE` = 0/1/2, enumerable, non-writable, non-configurable, on the constructor and the prototype; an instance owns nothing | read |
| a new reader | `readyState` 0, `result`, `error` and every handler `null`; a handler set to a non-function reads back `null` | read |
| a read | synchronously `readyState` 1, `result` `null`. Then, in **one task** — after the caller's microtasks, before a `setTimeout(0)` it queued afterwards — `loadstart` (state 1, `loaded` 0), `progress` (state 1, `loaded` = `total`; **absent for an empty blob**), `load` (state 2, `result` set), `loadend` | read |
| the events | `ProgressEvent`s, `isTrusted`, not bubbling, `lengthComputable` true, `total` the blob's size, `target` the reader; a handler's `this` is the reader | read |
| results | `readAsDataURL` → `data:<blob type, or application/octet-stream>;base64,<standard base64, padded>`; `readAsArrayBuffer` → an `ArrayBuffer` (the same object on every read of `result`); `readAsBinaryString` → one char per byte; `readAsText` → decoded | read |
| `readAsText` encoding | the `encoding` argument when it is a known label (an unknown one is ignored), else the blob type's `charset`, else a UTF-16 byte-order mark, else UTF-8; a UTF-8 BOM is dropped, malformed bytes are U+FFFD | read |
| handler order | an `on…` handler is a listener in the place it was **first set** (`listener, handler, listener`); replacing it keeps the place; setting `null` gives it up | read |
| a second read while loading | `InvalidStateError: An attempt was made to use an object that is not, or is no longer, usable`; a read started from `onload` is allowed, and the first read's `loadend` still fires | read |
| `abort()` | does nothing unless a read is in flight; then, synchronously: `readyState` 2, `result` `null`, `error` an `AbortError` whose message is `The operation was aborted. ` (**with that trailing space**), then `abort` and `loadend` (`loaded` 0, `total` the blob's size); the read's own events never come. A later read clears `error` | read |
| errors (`TypeError`) | `FileReader.readAsText: At least 1 argument required, but only 0 passed`; `…Argument 1 is not an object.` (a string, `null`); `…Argument 1 does not implement interface Blob.` (`{}`); `'readAsText' called on an object that does not implement interface FileReader.` (likewise `'get readyState'`); `FileReader constructor: 'new' is required` | read |
| `ProgressEvent` | `.length` 1; prototype `lengthComputable, loaded, total, constructor`, parent `Event.prototype`; defaults `false, 0, 0`; `loaded`/`total` are doubles (`5.7`, `-1` kept; `NaN` → `TypeError: ProgressEvent constructor: 'loaded' member of ProgressEventInit is not a finite floating-point value.`); a non-object init → `…Value can't be converted to a dictionary.`; no argument → `…At least 1 argument required, but only 0 passed` | read |

*As built:* `src/js/prelude/filereader.js`, over `blob.js`'s bytes, the one
listener registry and one timer task on the virtual clock. The blob's bytes are
already in memory, so a read cannot fail and `error` never fires. `Event`'s
`isTrusted` now reads `true` for these events and `false` for everything a page
constructs, as before. **Short of Firefox, declared (§11):** `readAsText`
decodes UTF-8 whatever encoding is named — a legacy `encoding` argument, a
`charset` in the blob's type and a UTF-16 byte-order mark are not honoured,
because `encoding.js` has UTF-8 only (the standing `TextDecoder` residual); no
`File`, so nothing but a `Blob` can be read. (`FileReader()` without `new`
throws as measured since `bl-6404`, below.)

**An interface called without `new` (`bl-6404`, 2026-11-21).**

| fact | value | provenance |
|---|---|---|
| a constructable interface called as a function — `Event('x')`, `Event.call(Object.create(Event.prototype), 'x')`; the same for `CustomEvent`, `ProgressEvent`, `FileReader`, `Blob`, `Headers`, `Response`, `Request`, `XMLHttpRequest`, `AbortController`, `TextEncoder`, `TextDecoder`, `Text`, `Comment`, `DocumentFragment`, `MutationObserver`, `IntersectionObserver`, `ResizeObserver`, `EventTarget`, `URL`, `URLSearchParams`, `Worker`, `SharedWorker`, `Notification`, `FormData`, `Image`, `DOMRect`, `DOMRectReadOnly`, `AudioContext`, `OfflineAudioContext`, `OscillatorNode`, `ImageData`, `IDBVersionChangeEvent`, `PerformanceObserver` (34 read) | `TypeError: <Name> constructor: 'new' is required`, before any argument is examined (`Worker()` says this, not "At least 1 argument required") | read |
| an interface a page cannot construct, called with or without `new` — `Node`, `Element`, `Storage`, `Navigator`, `NodeList`, `CryptoKey`, `AbortSignal`, `Location`, `CSSStyleDeclaration` | `TypeError: Illegal constructor.` | read |
| `Reflect.construct(Event, ['x'])` | an `Event` | read |

frot now gives each (`brand.js` `requireNew`, called by the one interface
maker and by the ten hand-written constructors). Before, most returned
`undefined`, `Event('x')` threw the engine's `not an object`, the observers
said `Constructor X requires 'new'`, and `AbortSignal()` constructed a signal.
Not closed: `DOMRect` and `DOMRectReadOnly` are constructable on the binary
and `Illegal constructor.` in frot (`bl-e65f`); the engine's own built-ins
(`Promise()`, `Map()`) say `must be called with new` where SpiderMonkey says
`calling a builtin Promise constructor without new is forbidden` — the
engine's message, not a prelude one.
*(2026-11-23, `bl-e65f`: both rect interfaces are now constructable, as read
off the binary — four `unrestricted double`s defaulting to 0 (`undefined` → 0,
`null` → 0, anything else `ToNumber`); a static `fromRect` on each (`length`
0, reading `height`, `width`, `x`, `y` in that order; `null`/`undefined` the
empty dictionary; a primitive `TypeError: DOMRect.fromRect: Argument 1 can't
be converted to a dictionary.`); `Object.getPrototypeOf(DOMRect) ===
DOMRectReadOnly`; the edges with Gecko's NaN-safe min/max (a negative size
flips them, any NaN or `Infinity + -Infinity` gives NaN, `-0` survives); a
`DOMRect` setter `ToNumber`s (`undefined` → NaN); every member checks its
receiver (`'get x' called on an object that does not implement interface
DOMRectReadOnly.`, and a `DOMRect` member refuses a `DOMRectReadOnly`).
`src/js/tests/domrect.rs`.)*

**`PerformanceObserver` (`bl-b129`, 2026-11-22).**

| fact | value | provenance |
|---|---|---|
| `PerformanceObserver.prototype` / `.length` / an instance's own names | `observe, disconnect, takeRecords, constructor` / 1 / none | read |
| `PerformanceObserverEntryList.prototype`; `new` it | `getEntries, getEntriesByType, getEntriesByName, constructor`; `Illegal constructor.` | read |
| `PerformanceObserver.supportedEntryTypes` | `event, first-input, largest-contentful-paint, mark, measure, navigation, paint, resource`; a static getter (enumerable, configurable), a fresh unfrozen array per read | read |
| constructor errors | no argument: `PerformanceObserver constructor: At least 1 argument required, but only 0 passed`; `5`: `…Argument 1 is not an object.` | read |
| …a non-callable object | `…Argument 1 is not callable.` | pinned (by `MutationObserver`'s read message; not read for this interface) |
| `observe()` / `observe({})`; both keys | `TypeError: PerformanceObserver.observe: Can't call observe without `type` or `entryTypes``; `…with both `type` and `entryTypes`` | read |
| `observe({entryTypes})` then `observe({type})`, or the reverse | `InvalidModificationError: An attempt was made to modify the type of the underlying objec` (the binary's message ends there) | read |
| an unknown type, an empty `entryTypes` | accepted, `undefined` | read |
| delivery, a page observing `['resource','navigation']` from its first script | one task per completed resource, `callback(list, observer)` with `this` the observer; the navigation entry once, after `load` | read |
| `{type:'resource', buffered:true}` | the entries already recorded, then later ones; without `buffered`, and with `entryTypes`, later ones only | read |
| `{type:'navigation', buffered:true}` | the navigation entry at once, and again after `load` | read |

*As built:* `src/js/prelude/perfobserver.js`. **Decided: `resource` is
delivered, and nothing else.** A resource entry is something frot measures —
the same entries `performance.getEntriesByType('resource')` answers — so it
reaches the observer as a task once the request has completed (entries that
completed since the last task arrive as one list, where the binary sends one
list each). The other seven types are accepted and silent, declared in §11:
frot measures no document fetch, so there is no navigation entry to deliver
without inventing its phases (`getEntriesByType('navigation')` is empty for the
same reason) — a real Firefox always delivers one; it paints nothing (`paint`,
`largest-contentful-paint`), synthesizes no input (`event`, `first-input` — a
page nobody touches gets none in a browser either) and has no
`performance.mark`/`measure`. `supportedEntryTypes` is the binary's list all
the same: it is a static fact a page compares, and shortening it would be a
second tell on top of the silence.

**User Timing (`bl-95e5`, 2026-11-29).** *Supersedes "has no
`performance.mark`/`measure`" above.* redhat.com's inline head scripts call
`performance.mark` first and threw. Measured on the same rig
(`js/tests/usertiming/`, 25 answers) and built in
`src/js/prelude/usertiming.js`: `mark(name, {startTime, detail})` and
`new PerformanceMark(…)` (not buffered), `measure(name, start | options,
end)` with Firefox's three refusals (an unknown mark name is a
`SyntaxError`, options with an end mark or with all of start, end and
duration a `TypeError`), `clearMarks`/`clearMeasures`, `detail` a structured
clone, `PerformanceMark`/`PerformanceMeasure` under `PerformanceEntry`;
`getEntries*` answer marks, measures and resources together in start-time
order, and an observer of `mark`/`measure` hears each new one (`buffered`
too). A mark may not take a `PerformanceTiming` attribute's name; a measure
reads one as a time. **Declared:** every such name reads `navigationStart`'s
0 — frot measures no navigation, so `measure('x', 'responseEnd')` starts at 0
where Firefox starts at the response's end.

**`TreeWalker` and `NodeFilter` (`bl-b8c0`, 2026-11-23).** The first call
of the Lit bundle on Amazon's home page (`bl-aff4`) is lit-html's module-level
`document.createTreeWalker(document, 129)`. Read the way `firefox153.txt` was
(§3.19): one probe, `src/js/tests/treewalker/probe.js`, run on the binary, its
283 answers kept verbatim in `treewalker/firefox153.json` — every direction
(`nextNode`, `previousNode`, `parentNode`, the four child/sibling steps) under
seven filters (none, `SKIP` or `REJECT` of a subtree, a string or fractional
return, an `acceptNode` object) and seven `whatToShow` masks, plus a walker
whose current node is outside its root or removed mid-walk.

| fact | value | provenance |
|---|---|---|
| `TreeWalker.prototype` | `parentNode firstChild lastChild previousSibling nextSibling previousNode nextNode root whatToShow filter currentNode constructor`; only `currentNode` settable; `new TreeWalker()` `Illegal constructor.` | read |
| `NodeFilter` | a function owning `length`, `name` and the 16 constants (enumerable, read-only), **no `prototype`**; `new` it or call it: `Illegal constructor.` | read |
| `createTreeWalker(root, whatToShow, filter)` | `length` 1; no argument `…At least 1 argument required, but only 0 passed`; `null`/primitive root `…Argument 1 is not an object.`, another object `…does not implement interface Node.`; `whatToShow` `ToUint32` (`undefined` → `SHOW_ALL`, `null` → 0); a primitive filter `…Argument 3 is not an object.` | read |
| the filter call | a callable is called with `this` undefined (an `acceptNode` on it is ignored); otherwise its `acceptNode`, `this` the object, `TypeError: Property 'acceptNode' is not callable.` if it is not; the answer `ToUint16` (`65537` accepts, `'2'` rejects, `3.9` skips); a throw propagates | read |
| re-entry | a filter that steps its own walker: `InvalidStateError: An attempt was made to use an object that is not, or is no longer, usable`; another walker may be stepped | read |
| a walk that leaves the root | `nextNode` from a removed current node ends at the top of the detached subtree (`null`), never climbing past it | read |

*As built:* `src/js/prelude/treewalker.js`, DOM §6 step for step over the
node syscalls (never the page-replaceable `firstChild`/`parentNode`
accessors). Every key matches but three declared ones (two since `bl-52bf`): a `Symbol` returned by a
filter throws the engine's wording (§11, "Engine error messages"); a walk into
`template.content` cannot be made, frot having no `content` (`bl-aff4`) —
*matched since 2026-11-24 (`bl-52bf`, js.md §15): templates own their
contents*; and
**`NodeIterator` / `createNodeIterator` are not built** — an iterator's
reference node must be adjusted on every removal from the tree (DOM §6.1
"pre-removing steps"), which is a hook on every arena detach, not a walk
(`bl-33df`). *Built 2026-11-24 (`bl-33df`, `nodeiter.js`): the document keeps the list
of iterators it made (page state, like MutationObserver's registrations) and
the two removal seams — `__frot_detach`, and an insert that moves a node out
of its parent or a fragment — run the pre-removing steps first; a refused
insert puts the iterators back. Every answer of a 22-key probe (traversal,
whatToShow, filters, removals of the reference, its ancestor, the last node,
an `innerHTML` replacement, a move, the root's own removal, re-entry, the
argument and receiver errors) matches Firefox 153.0esr
(`src/js/tests/nodeiter/`).*

### 3.19 The secure-context surface and WebCrypto's shape, read off the binary (`bl-b0f8`, 2026-11-17)

**Ruling.** `bl-b0f8` asked whether frot publishes `crypto.subtle`. §3.18 turned
the question from a coherence tell into a hard stop: Amazon's challenge script
*consumes* `crypto.subtle`'s output. Under Mark's standing ruling (2026-07-20,
§10 — *"match what the server is requiring … file backlogs for gaps"*) the answer
is **yes, and as a real implementation, not a costume**: a page awaits the
result and uses it, so a present-but-silent or fabricated `SubtleCrypto` is
worse than none. An algorithm frot does not implement rejects with the
`NotSupportedError` a real Firefox gives for an algorithm *it* does not know.
The implementation is `bl-0647`; this ball lands the part that was wrong
whatever the answer: `isSecureContext`.

**Method.** The §3.17 rig: Mozilla's `linux-x86_64` en-US `firefox-153.0esr`
tarball (SHA-256 verified, `BuildID` `20260716160951`), headless, a fresh
profile, driven over Marionette, scripts run in the content window. One
non-default pref, `dom.security.https_first = false`, so an `http:` page loads
as `http:`. Pages: `https://example.com/`, `http://example.com/`, a `file:`
page, `about:blank`, a `data:` URL, and a local server reached as `127.0.0.1`,
`127.0.0.2`, `[::1]`, `localhost` and `foo.localhost`.

| fact | value | provenance |
|---|---|---|
| `isSecureContext` on `https:`, `file:` | `true` | read |
| …on `http:` to `127.0.0.1`, `127.0.0.2`, `[::1]`, `localhost`, `foo.localhost` | `true` | read |
| …on `http:` (any other host), `about:blank`, `data:` | `false` | read |
| its descriptor | an **own** accessor of the window: enumerable, configurable, `set === undefined`, getter `.name` `get isSecureContext`, `toString()` `function isSecureContext() {\n    [native code]\n}` | read |
| `crossOriginIsolated`, `typeof SharedArrayBuffer` (no COOP/COEP; `bl-93e9`, 2026-11-24) | `false` — an own accessor shaped like `isSecureContext`, just before it — and `'undefined'` (`Atomics` stays an object; a shared `WebAssembly.Memory`'s buffer is still a SharedArrayBuffer). frot is never cross-origin isolated, so it answers both the same way on every page | read |
| `Object.getOwnPropertyNames(Crypto.prototype)`, secure | `["getRandomValues","randomUUID","subtle","constructor"]` | read |
| …insecure | `["getRandomValues","constructor"]` — **`randomUUID` is `[SecureContext]` too**; frot published it everywhere | read |
| `typeof SubtleCrypto`, `typeof CryptoKey`, `'subtle' in crypto`, insecure | `undefined`, `undefined`, `false` | read |
| `Crypto.prototype.subtle` | accessor, enumerable, configurable, no setter, getter `get subtle`; `crypto.subtle === crypto.subtle`; the instance owns nothing | read |
| `SubtleCrypto.prototype` | the twelve methods in §11's order then `constructor`; each a writable, enumerable, configurable data property; `.length` = `encrypt` 3, `decrypt` 3, `sign` 3, `verify` 4, `digest` 2, `generateKey` 3, `deriveKey` 5, `deriveBits` 2, `importKey` 5, `exportKey` 2, `wrapKey` 4, `unwrapKey` 7 | read |
| `CryptoKey.prototype` | `type`, `extractable`, `algorithm`, `usages` (getter-only accessors), `constructor`; an instance owns nothing; `key.algorithm === key.algorithm`, `key.usages === key.usages` | read |
| `new SubtleCrypto()`, `new CryptoKey()` | `TypeError: Illegal constructor.`; both globals non-enumerable, `.length` 0 | read |
| a method's result | always a `Promise`; a WebIDL argument failure is a **rejection**, never a synchronous throw | read |
| `key.usages` order | canonical, de-duplicated: `encrypt, decrypt, wrapKey, unwrapKey` / `sign, verify`, whatever order the caller gave | read |
| `key.algorithm` | AES-GCM `{name, length}`; HMAC `{name, hash:{name}, length}` with `length` = the key's bits on import (a caller's `length` is ignored) and the hash's block size on generate (512 for SHA-1/256, 1024 for SHA-384/512) | read |
| JWK export | keys in the order `alg, ext, k, key_ops, kty`; `alg` is `A128GCM`/`A192GCM`/`A256GCM`, `HS1`/`HS256`/`HS384`/`HS512`; `k` unpadded base64url | read |
| AES-GCM parameters | `iv` of 1, 12 and 16 bytes all accepted (empty, a string or an array: rejected); `tagLength` 32, 96, 104, 128 accepted (0, 33, 136 rejected) and `"128"` coerces; `additionalData` must be a buffer when present (`null` rejects); 192-bit keys work | read |
| check order | `importKey`: AES judges `usages` before key bytes, HMAC judges key bytes before `usages`; `exportKey`: format, then extractability, then whether the format applies; `encrypt`/`sign`: the algorithm name is normalised (unknown, or a digest name → `NotSupportedError`) before the key is compared with it (`InvalidAccessError`); `deriveBits`/`deriveKey` compare the key first | read |
| HMAC `generateKey` with `length: 100` | `algorithm.length` 100, 12 key bytes (whole bytes only); `length: 0` is a `DataError` | read |
| JWK import leniency | any present `kty` is accepted (`"RSA"`, `5`, `""`); `k` must be unpadded base64url; `use` must be `enc` (AES) / `sig` (HMAC) when present; `key_ops` an array containing the requested usages; `ext:false` only refuses an extractable import | read |
| `wrapKey`/`unwrapKey` with an AES-GCM key | work for `raw` and `jwk` when the key carries the usage (a 32-byte key wraps to 48 bytes raw, 132 as JWK) | read |

**The error table** (every row read; `name: message`):

| situation | rejection |
|---|---|
| unknown algorithm, or one the method does not take (`digest('MD5')`, `digest('AES-GCM')`, `importKey(…,'FOO')`), `spki`/`pkcs8` for a secret key | `NotSupportedError: Operation is not supported` |
| bad format string, bad/empty/mismatched `usages`, HMAC without a valid `hash`, AES `generateKey` without `length` | `SyntaxError: An invalid or illegal string was specified` |
| bad key bytes (AES not 16/24/32, empty HMAC key), any JWK defect (`k`/`kty` missing, `alg`/`ext`/`key_ops`/`use` mismatch, bad base64url) | `DataError: Data provided to an operation does not meet requirements` |
| key lacks the usage, or is of another algorithm; exporting a non-extractable key | `InvalidAccessError: A parameter or an operation is not supported by the underlying object` |
| AES-GCM without/with empty `iv`, bad `tagLength`, authentication failure, AES `generateKey` length not 128/192/256 | `OperationError: The operation failed for an operation-specific reason` |
| too few arguments | `TypeError: SubtleCrypto.<m>: At least N arguments required, but only M passed` |
| data not a buffer | `TypeError: SubtleCrypto.<m>: Argument N could not be converted to any of: ArrayBufferView, ArrayBuffer.` |
| key not a `CryptoKey` | `TypeError: SubtleCrypto.<m>: Argument N does not implement interface CryptoKey.` |
| `usages` not a sequence | `TypeError: SubtleCrypto.importKey: Argument 5 can't be converted to a sequence.` |
| wrong `this` | `TypeError: 'digest' called on an object that does not implement interface SubtleCrypto.` (likewise `'get type'`/`CryptoKey`, `'get subtle'`/`Crypto`) |

The algorithms 153.0esr recognises (probed by `importKey('raw', …)`: anything
but `NotSupportedError` means recognised): RSASSA-PKCS1-v1_5, RSA-PSS, RSA-OAEP,
ECDSA, ECDH, Ed25519, X25519, AES-CTR, AES-CBC, AES-GCM, AES-KW, HMAC, HKDF,
PBKDF2, and the digests SHA-1/256/384/512. **Not** recognised: SHA-224, SHA-3,
Ed448, X448, ChaCha20-Poly1305, AES-OCB, Argon2id, ML-KEM, ML-DSA.

**As built (`bl-0647`, 2026-11-17).** `src/js/prelude/subtlekey.js` +
`subtle.js` over three syscalls (`src/js/syscall/subtle.rs`: digest, HMAC,
AES-GCM), computed by `aws-lc-rs` — the provider the TLS stack already links,
now also a direct dependency, no new crate. **Real:** `digest` SHA-1/256/384/
512; AES-GCM with 128/192/256-bit keys, a 96-bit `iv` and a 128-bit tag —
`importKey`/`exportKey` (`raw`, `jwk`), `generateKey`, `encrypt`, `decrypt`;
HMAC over the four digests — the same key operations plus `sign`/`verify`.
**Rejecting `NotSupportedError`** where Firefox succeeds — the declared
residual, `bl-db8f` *(the secret-key part of it closed 2026-11-20, below)*:
every other recognised algorithm (RSA\*, ECDSA, ECDH,
Ed25519, X25519, AES-CTR/CBC/KW, HKDF, PBKDF2); AES-GCM with another `iv` or
tag length; `wrapKey`/`unwrapKey`. Every other row of the two tables above is
reproduced and pinned in `src/js/tests/subtle.rs` and its two submodules; the
primitives are pinned to published vectors (FIPS 180-4, RFC 2202, RFC 4231,
the GCM specification's test cases 2, 4, 8, 14) in
`src/js/syscall/subtle/tests.rs`. Keys are the page's bytes held in the
`CryptoKey`'s backing slot; `generateKey` draws from the same `/dev/urandom`
syscall as `getRandomValues`. Nothing persists.

**The secret-key remainder (`bl-db8f`, 2026-11-20).** Same rig, with the page
served from a loopback address (a secure context, no network). The method
changed in one way worth keeping: instead of reading values off the binary and
typing them into tests, **444 `crypto.subtle` calls were run in Firefox and
their settled results captured verbatim** — `src/js/tests/subtle/
firefox153.txt` — and one test (`subtle/firefox.rs`) runs every one of them in
frot and requires the identical answer. The capture is the oracle; nothing in
it was produced by frot. What it showed, beyond the tables above:

| fact | value | provenance |
|---|---|---|
| AES-CBC, AES-CTR, AES-KW keys | same rules as AES-GCM (usages before key bytes; 16/24/32 bytes; `generateKey` needs `length`); JWK `alg` `A128CBC`/`A192CTR`/`A256KW`…; AES-KW takes only `wrapKey`/`unwrapKey` | read |
| a malformed cipher dictionary | a **different error per mode**: AES-CBC without a buffer `iv` → `InvalidAccessError`; AES-CTR without `counter` or `length` (or `length` outside 0–255) → `SyntaxError`; AES-GCM → `OperationError`. A wrong-sized `iv`/`counter`, or `length` 0 or over 128 → `OperationError` in all | read |
| AES-CTR message limit | at most 2^`length` − 2 blocks, a part block counting whole (`length: 1` encrypts nothing but the empty message; `length: 5` stops at 480 bytes) | read |
| AES-CTR counter width | **rounded up to whole bytes**: a 5-bit counter carries exactly as an 8-bit one, a 127-bit one as a 128-bit one (an NSS behaviour; the specification says otherwise) | read |
| AES-GCM | any non-empty `iv` (1, 7, 16, 60 bytes captured); `tagLength` 32/64/96/104/112/120/128, a shorter tag being the leading bytes of the full one | read |
| AES-KW | key data must be whole 64-bit words (`DataError`) and at least two (`OperationError`); 192-bit keys work; a JWK wraps only when its JSON text happens to be a multiple of 8 bytes | read |
| PBKDF2 / HKDF keys | any bytes, even none; `algorithm` is `{name}` alone; usages `deriveKey, deriveBits`; `generateKey` → `NotSupportedError`; `extractable: true` is accepted; a PBKDF2 key exports (`raw`, and a JWK with **no `alg`**), an HKDF key does not (`NotSupportedError`) — yet `wrapKey` exports either | read |
| `deriveBits` | checks, in order: the key's usage, the algorithm name, that the key is of it, the dictionary (PBKDF2 `SyntaxError`; HKDF `TypeError: The operation could not be performed.`), the length (`null`/absent/not a multiple of 8 → `OperationError`; converted modulo 2^32, so `4294967304` is 8), the hash name, then the work | read |
| PBKDF2 output | at most 2048 bits, for every hash; 0 iterations → `OperationError`; `iterations` is range-checked (−1 and 2^32+1 are `SyntaxError`) | read |
| HKDF output | at most 255 hash lengths | read |
| `deriveKey` | the derived length is what `generateKey` would give the type (HMAC: the hash's block size); an **unknown** derived type is `SyntaxError`, a known one that cannot be derived (`HKDF`, `PBKDF2`, a digest, any public-key name) `NotSupportedError` | read |
| `wrapKey` order | format (`SyntaxError`), the wrapping key's usage, the key's extractability, the wrap algorithm's name, whether the format applies to the key, whether the wrapping key is of the algorithm, the cipher's parameters | read |
| `unwrapKey` order | the unwrapping key's usage, that every usage string is a `KeyUsage`, the key type's name, the unwrap algorithm's name, key-of-algorithm, parameters, decryption — then everything `importKey` checks; an unusable format is `NotSupportedError` here (it is `SyntaxError` in `importKey`); `PBKDF2` cannot be unwrapped, `HKDF` can | read |
| key data is told apart by its **type**, not `format` | a buffer under `jwk` is raw key bytes (this is the "typed array" leniency §3.19 left unread); an object under `raw` is `DataError` without `kty`, else `SyntaxError` | read |
| `encrypt`/`sign` order | the key's usage is judged **before** the algorithm name is read (a `decrypt`-only key with algorithm `'nope'` → `InvalidAccessError`), then the name against the method's own list (`sign` with `'AES-CBC'` → `NotSupportedError`), then key-of-algorithm | read |

*As built:* three prelude modules (`subtlekey.js`, `subtlealg.js`, `subtle.js`)
over eight syscalls (`src/js/syscall/subtle.rs`), still `aws-lc-rs` and no new
crate. The block cipher, CBC, CTR, PBKDF2 and HKDF are the provider's. Two
constructions are frot's own, on the provider's block cipher, because the
provider's forms are narrower than Firefox: **GCM** is CTR plus a GHASH written
here (the provider's AEAD is 96-bit nonce, 128-bit tag only), and **AES-KW** is
RFC 3394 written here (the provider has no 192-bit wrap). Both are pinned to
published vectors — the GCM specification's test cases 2, 4, 5, 6, 8 and 14;
RFC 3394 §4.1–4.3 and §4.6 — as are CBC and CTR (SP 800-38A F.2 and F.5),
PBKDF2 (RFC 6070, RFC 7914 §11) and HKDF (RFC 5869 cases 1, 3, 4), and all of
it agrees with the capture. The GHASH is not constant-time; the key it runs
under is the page's own. **One bound is frot's, not Firefox's:** PBKDF2 past
2 000 000 HMAC iterations × output blocks is refused `OperationError`, because
the provider's loop cannot be interrupted by the script CPU budget.

Measured live the same day (`challenge.md` §11.4): Amazon's challenge script
calls exactly `importKey("raw", 32 bytes, AES-GCM)` and `encrypt` with a
12-byte `iv` and `tagLength: 128`, both now succeed, and it stops later, at
`FormData`.

**The public-key half (`bl-0cae`, 2026-11-23).** Same rig, same method: 331
calls captured verbatim in `src/js/tests/subtle/firefox153pk.txt` and replayed
by `subtle/firefox.rs`. ECDSA signatures are random, so the capture holds one
Firefox made under every curve/hash pairing, which frot must verify, and frot's
own are checked by length and by verifying. Test keys are published ones (RFC
7515 A.3's public key, RFC 7520 §3.2, RFC 7518 Appendix C, RFC 8037 A.1, RFC
7748 §6.1) plus a P-384 key Firefox generated. What it showed:

| fact | value | provenance |
|---|---|---|
| `generateKey` | a plain object owning `privateKey`, `publicKey` (in that order; `JSON.stringify` `{"privateKey":{},"publicKey":{}}`); the public key is always extractable and takes the public usages asked for (`verify`, or none), the private one the private usages, of which there must be at least one (`SyntaxError`) | read |
| `key.algorithm` | `{name, namedCurve}` for ECDSA/ECDH (a lower-case `p-256` is accepted and reported `P-256`; absent → `SyntaxError`, unknown → `NotSupportedError`), `{name}` for Ed25519/X25519 | read |
| usages | private: `sign` (ECDSA, Ed25519) or `deriveKey`/`deriveBits` (ECDH, X25519), never empty; public: `verify`, or none at all for ECDH/X25519 — and a public key may be imported with no usages | read |
| check order (import) | the format string, then the curve, then the key **data**, then the usages, then a JWK's `ext`/`alg`/`key_ops` | read |
| `raw` | the public key only: the uncompressed point (65/97/133 bytes) or a compressed one, which exports uncompressed; 32 bytes for OKP; a private key → `NotSupportedError` | read |
| `spki` / `pkcs8` | DER as every library writes it; an EC `pkcs8` carries `[1]` the public point and no `[0]` parameters; OKP `pkcs8` is the 48-byte version-0 form. On import **an EC key's curve is the one its DER names**, whatever `namedCurve` asked (a P-256 `pkcs8` imported as P-384 is a P-256 key; ECDSA and ECDH share the identifier); the two OKP identifiers are interchangeable; a `pkcs8` without the public point imports, exports without it, and refuses a JWK export (`OperationError`); parameters inside the key must name the same curve; either version number is accepted | read |
| JWK | members `alg, crv, d, ext, key_ops, kty, x, y`; `alg` `ES256`/`ES384`/`ES512` (ECDSA, enforced), `Ed25519` (or `EdDSA` on import), none for ECDH/X25519 (any accepted); `use` is ignored; **an EC `d` is not checked against `x`/`y`, nor for length** (signing with it signs with `d`; a zero `d` fails at `sign`, `OperationError`), but an Ed25519 `x` must be its seed's public key; X25519's need not be; an OKP `crv` may be either OKP curve | read |
| points | off the curve → `DataError`; X25519's small-order points (0, 1) → `DataError` at import | read |
| ECDSA | `hash` required (absent `SyntaxError`, unknown `NotSupportedError`); **any of the four hashes with any curve**; signature `r‖s`, 64/96/132 bytes; a malformed signature verifies `false` | read |
| ECDH / X25519 | `public` must be a `CryptoKey` (`TypeError: The operation could not be performed.`), a public key of the same algorithm and curve (`InvalidAccessError`); `length` `null` → the whole secret, otherwise `ToUint32` (so `'abc'` is 0, `-8` too long), more than the secret → `OperationError`, a part byte has its trailing bits cleared; `deriveKey` to AES/HMAC uses the type's length (HMAC-SHA-256's 512 bits is too long, `OperationError`), to HKDF/PBKDF2 the whole secret | read |

*As built:* `src/js/prelude/subtlepk.js` (keys, DER, the four algorithms;
the DER reader/writer itself in `subtlekey.js`) over seven syscalls
(`src/js/syscall/subtle/pk.rs`), all `aws-lc-rs`, no new crate. One
construction is frot's: the provider signs ECDSA only with each curve's own
hash, so a digest is cut to, or zero-filled on the left into, that hash's
length before signing — the integer ECDSA reads from it (SEC 1 §4.1.3) is the
same, so the signature is the one Firefox's would be (pinned by verifying
Firefox's own signatures in `pk_tests.rs`). The other is point decompression
(`pk/point.rs`, a square root mod p in plain limbs): the provider reads a
compressed point but never writes one out uncompressed, which Firefox does.
The release binary grew 57 kB (`make build`: 8 290 024 → 8 346 536 bytes).
**Two quirks read and not reproduced:** an EC `spki` whose point starts `03`
but is 65 bytes long imports on the binary (frot: `DataError`), and an X25519
`pkcs8` whose seed has a leading zero byte (33 bytes) imports on the binary
(frot: `DataError`). **RSA is not built** — the provider can sign PKCS#1 v1.5
only with SHA-256/384/512, PSS only with a digest-length salt, and generates
only 2048-bit-and-up keys with e = 65537, where Firefox does all of it; a
partial RSA is left to be decided (`bl-2763`). *(Superseded 2026-11-24 by
"The RSA half" below: Mark ruled to build the part the provider computes.)*

**The RSA half (`bl-2763`, 2026-11-24; Mark: build what aws-lc-rs supports,
everything else keeps rejecting).** Read on the same rig: 174 calls, the
capture `src/js/tests/subtle/firefox153rsa.txt`, two keys openssl made for it
(2048 and 1024 bits).

| fact | Firefox 153.0esr | read |
|---|---|---|
| `key.algorithm` | `{name, hash:{name}, modulusLength, publicExponent}` in that order; `publicExponent` a `Uint8Array` (the same object on every read); an imported key's is `e` without leading zeros, a generated key's the bytes the caller gave (`[0,1,0,1]` stays) | read |
| usages | PKCS#1/PSS private `sign`, public `verify`; OAEP private `decrypt, unwrapKey`, public `encrypt, wrapKey`; a private key needs one, a public key may have none; `generateKey`'s public half is extractable and takes the public usages asked (maybe none) | read |
| `hash` | import: absent or unknown (`SHA-224`) → `DataError`; any recognised algorithm name is taken (`AES-GCM` imports, and its `sign` is `NotSupportedError`); generate: absent → `SyntaxError`, unknown → `NotSupportedError`. `sign`/`verify` use the key's hash whatever the call names | read |
| formats | `spki` (public), `pkcs8` (private), `jwk`; `raw` → `SyntaxError` at import, `NotSupportedError` at export, as is the other half's container; DER that is not the container → `DataError`; exported DER is the canonical encoding (equals openssl's byte for byte) | read |
| JWK | members in alphabetical order (`alg, d, dp, dq, e, ext, key_ops, kty, n, p, q, qi`); `alg` `RS1`…`RS512`, `PS1`…`PS512`, `RSA-OAEP` (SHA-1) / `RSA-OAEP-256`…`-512`, enforced on import; `kty` must be `RSA`; `use` is ignored; a private JWK needs all eight members; `oth` is ignored; private members without `d` are `DataError` (after the usages are judged) | read |
| generateKey | `modulusLength` and a `Uint8Array` `publicExponent` required (`SyntaxError`); a length not a multiple of 16 or outside 256–16384, an exponent even, below 3 or 2³² and up → `OperationError`; more than 8 exponent bytes → `InvalidAccessError`; 256/512/1024/2048/3072/4096 with e = 3, 5, 65537 all made | read |
| PSS `saltLength` | required (absent or negative → `SyntaxError`, `'32'` coerces); more than the modulus bytes − hash − 2 → `OperationError`; 0, 20, any value up to that limit signs and verifies | read |
| OAEP | `label` optional, a buffer (`'x'` → `SyntaxError`); too long a message (191 bytes for SHA-256 on 2048 bits), a wrong label, or a ciphertext that does not decrypt → `OperationError`; `wrapKey`/`unwrapKey` work | read |
| misuse | a key used with another algorithm, or a public key to sign → `InvalidAccessError` | read |

*As built:* `src/js/prelude/subtlersa.js` (keys, DER, JWK, the three
algorithms; it wraps the toolkit's `pkImport`/`pkExport`/`pkGenerate`/
`pkSign`/`pkVerify` and `run`) over five syscalls (`src/js/syscall/subtle/
rsa.rs`), all `aws-lc-rs`, no new crate. A key crosses as DER (PKCS #8 or
SPKI), rebuilt from its integers, so export is canonical whatever came in.
**Residual — rejects `NotSupportedError` where Firefox succeeds** (each such
call is in the capture marked `!`): a key outside 2048–8192 bits (the 1024-bit
test key; generating 256/512/1024); a public key the provider will not take
(an even modulus, an exponent of 1 or 2 — Firefox takes those as they come);
generating with an exponent other than 65537 or a size other than
2048/3072/4096 (8192 is left out: its prime search runs past the compute
budget); signing with SHA-1 (PKCS#1 v1.5 verifies with SHA-1; PSS has none); a
PSS `saltLength` other than the hash's length. The release binary grew
32 kB (`make build`: 8 448 920 → 8 481 448 bytes). *(2026-11-24, `bl-4ba0`: the
PSS salt is closed — `aws-lc-rs` 1.17.3 → 1.19.0 (`aws-lc-sys` 0.43 → 0.47,
the provider already linked) salts PSS with any length, so 0, 20, 222 and 190
sign and verify, and a 32-byte salt fails a 31-byte check, as on the binary;
5 of the 19 `!` rows lifted, 14 left. The provider takes only `'static`
parameters, so each PSS call leaks its pair — a few dozen bytes for the life
of the one-shot process. The release binary grew 24 kB: 8 856 360 → 8 881 064
bytes. Still beyond the provider: PSS with SHA-1, SHA-1 signing, keys outside
2048–8192 bits, other exponents.)*

**What changed in frot in `bl-b0f8`.** `window.isSecureContext` exists, with the
measured descriptor and the measured truth table — one Rust predicate
(`src/js/syscall/env/secure.rs`) behind one syscall, which `crypto.js` also
reads, so the window and the `[SecureContext]` members cannot disagree.
`crypto.randomUUID` is now absent on an insecure page, as on the binary.

**Not built, declared.** `isSecureContext` sits between `crossOriginIsolated`
and `indexedDB` in the window's own-property order on the binary; frot has no
`crossOriginIsolated` and does not reproduce the window's key order at all, so
the position is unclaimed. *(Superseded 2026-12-18, `bl-7658`: the engine has
a `DOMException` after all, and every DOM error is now one — js.md §23.)*

---

### 3.21 The DOM interface chain: measured, decided, and split (`bl-9f79`, `bl-fcdd`, 2026-11-20)

`bl-9f79` — *`document` owns 37 properties; a real one owns exactly one* — was
deferred from `bl-643d` with two options: (a) make the document a real arena
node so it can inherit `Node.prototype`, or (b) hang it off `EventTarget` and
record the missing link. This section measures further, **decides (a)**, and
shows why (a) is three prerequisite changes rather than one ball. No code
landed with it.

**Measured** (same rig as §3.19, a page served from a loopback address;
frot is `main` at `1d998c8`):

| question | Firefox 153.0esr | frot |
|---|---|---|
| `document.documentElement.parentNode` | the document | `null` |
| `document.appendChild`, `.childNodes`, `.firstChild`, `.contains` | present (from `Node.prototype`); `childNodes.length` 2 | **absent** — `document.contains(document.body)` throws `not a function` |
| `document instanceof Node` | `true` | `false` |
| `document.textContent` / `.ownerDocument` | `null` / `null` | `undefined` / `null` |
| `Object.getOwnPropertyNames(document).length` | 1 (`location`) | 32 |
| `Object.prototype.toString.call(document)` | `[object HTMLDocument]` | `[object Object]` |
| `Object.getOwnPropertyNames(Node.prototype).length` | 48 — tree operations, tree attributes, the node-type and document-position constants; **no element member** | 75 — `getAttribute`, `className`, `style`, `innerHTML`, `getContext`, `width`… included |
| `Object.getOwnPropertyNames(Element.prototype).length` | 144 | 1 (`constructor`) |
| `HTMLElement.prototype → Element.prototype → Node.prototype` | each link holds | neither holds |
| a text node's prototype; `typeof textNode.getAttribute` | `Text.prototype`; `undefined` | the one `Node.prototype`; `function` |
| `DocumentFragment.prototype` | `getElementById, prepend, append, replaceChildren, moveBefore, querySelector, querySelectorAll, children, firstElementChild, lastElementChild, childElementCount, constructor` — the tree operations are inherited | `appendChild, insertBefore, removeChild, nodeType, nodeName, ownerDocument, childNodes, firstChild, constructor`, hand-written |
| `new DocumentFragment().parentNode` | `null` | `undefined` |

So the ball's title understates it. The own-property count is the visible
symptom of two structural facts:

1. **The document is not in the arena.** `Document { nodes, roots }` (`src/dom.rs`)
   has no entry for itself: `NodeKind` is `Element | Text | Comment | Doctype`
   and a root's `parent` is `None`. No syscall can name the document, so its
   prelude object is hand-built, and the tree operations a page calls on it do
   not exist at all — a *functional* gap, not only a shape.
2. **frot has one prototype for every node.** Each element, text node and
   comment is `Object.create(Node.prototype)`, and that prototype carries the
   element members too. `Element`, `HTMLElement`, `Text` and the tag-keyed
   interfaces are `Symbol.hasInstance` predicates over empty prototypes.

**Decision: (a), and in this order.** Option (b) is rejected: it would get the
count to 1 while leaving `document.appendChild` absent and asserting that
`nodeType`/`textContent` live on `Document.prototype`, which the binary
contradicts. But (a) *as the ball states it* is not safe to build alone:
because of fact 2, a document that inherited today's `Node.prototype` would
gain `getAttribute`, `style`, `innerHTML` and `getContext`. That trades "37
own properties" for "a document with element members" — a louder tell than
the one being fixed. Hence three prerequisites, each a complete change that
leaves frot coherent by itself:

| step | ball | what changes | visible to a page when it lands |
|---|---|---|---|
| 1 | `bl-196a` | **Host.** The document becomes an arena node: a `NodeKind::Document` entry whose children *are* the roots (one list, not two), and every root's parent is it. The generic syscalls then work on its id with no special case. | a root's `parentNode` can be answered; nothing else yet |
| 2 | `bl-de06` (needs 1) | **Host.** The staging fragment becomes an arena node (`NodeKind::Fragment`); inserting a fragment moves its children in `src/dom/mutate.rs`, replacing the private JS `drain` and the two `nodeType === 11` branches. | nothing |
| 3 | `bl-78cb` (independent) | **Prelude.** One prototype per node kind — `Node.prototype` holding only what Gecko's holds, `Element.prototype`/`HTMLElement.prototype` holding the element members, `CharacterData.prototype` under `Text`/`Comment` — chosen by `wrap(id)` from the node's kind. Member placement is captured from the binary first, never taken from the specification. | text nodes lose element members; `Element.prototype` is populated |
| 4 | `bl-9f79` (needs 1–3) | **Prelude.** `document = wrap(<document id>)` over `HTMLDocument.prototype → Document.prototype → Node.prototype → EventTarget.prototype`; the members the six modules assign onto `g.document` move to `Document.prototype` in the captured order (`~/.cache/frot-capture/cap11.json`, 232 names; frot defines the ones it implements, in that order); `DocumentFragment.prototype` likewise shrinks to its measured own members. The instance owns `location` alone. | the row-by-row table above closes |

Sizing, so nobody rediscovers it: about 70 `NodeKind::` sites outside tests
gain a case in step 1 (most are `if let Element` and need nothing), spread
over `src/dom`, `src/js/syscall.rs`, `src/views`, `src/ax`, `src/layout`,
`src/css` and `src/needs`; about 16 prelude files define members on the flat
prototype and are touched by step 3 (`elem2.js` 24 definitions, `canvas.js`
12, `elem.js` 9, `webgl.js` 6, and smaller). Step 1 must also decide whether
the document entry is index 0 or a reserved id outside `nodes`; that decision
is recorded under *Step 1 landed* below. (The sizing proved pessimistic: five
exhaustive matches needed an arm, and no view prints a `NodeId`.)

**Step 3 landed (`bl-78cb`, 2026-11-21).** The capture is
`tests/fixtures/js/dom-interfaces.json` — 82 interfaces (the chain above plus
all 71 `HTML*Element`), each with its parent, the parent of its interface
object and its prototype's own members in order with descriptor shape; and the
interface `document.createElement(tag)` yields for 144 tags. Same rig. One test
(`src/js/tests/domiface.rs`) holds frot to it: every member frot defines on an
interface is one the binary defines there, with the same shape, in the
binary's order.

| question | Firefox 153.0esr | frot before | frot now |
|---|---|---|---|
| `Object.getOwnPropertyNames(Node.prototype).length` | 48 | 75 | 41 — the 48 less `normalize`, `isEqualNode` *(built 2026-11-24, `bl-d5dc`)*, `compareDocumentPosition`, `lookupPrefix`, `lookupNamespaceURI`, `isDefaultNamespace`, `baseURI` |
| …`Element.prototype` / `HTMLElement.prototype` / `CharacterData.prototype` | 144 / 138 / 14 | 1 / 1 / absent | 27 / 9 / 4 |
| `HTMLElement.prototype → Element.prototype → Node.prototype → EventTarget.prototype`; `Object.getPrototypeOf(Node) === EventTarget` | holds | no | holds |
| a text node's prototype; `typeof textNode.getAttribute` | `Text.prototype`; `undefined` | `Node.prototype`; `function` | `Text.prototype`; `undefined` |
| `String(document.createElement('p'))` | `[object HTMLParagraphElement]` | `[object Object]` | `[object HTMLParagraphElement]` |
| `typeof div.value`, `typeof div.getContext`, `typeof div.href` | `undefined` ×3 | `string`, `function`, `string` | `undefined` ×3 |
| `document.body === document.body`; a property set on a node, read back | `true`; kept | `false`; lost | `true`; kept |
| `new Text('a').data`; `new Node()`, `new HTMLDivElement()` | `a`; `TypeError: Illegal constructor.` | not constructors | as measured |
| `select.type`, `textarea.type`, `fieldset.type`, `output.type` (read-only) | `select-one` / `select-multiple`, `textarea`, `fieldset`, `output` | the `type` attribute, writable | as measured |
| `Node.TEXT_NODE` descriptor | value 3, enumerable, not writable, not configurable; on `Node` and `Node.prototype` | absent | as measured |
| `el.textContent = null` / `= ''` | no child left | a text node `"null"` / an empty text node | no child left |
| `comment.cloneNode().nodeType` | 8 | 3 | 8 |
| `document.doctype.cloneNode()` (`bl-ad2d`, 2026-11-24) | a `DocumentType`: nodeType 10, its name, publicId and systemId | a `Text` (nodeType 3) | as measured (`__frot_copy_node`) |

Decided with the capture in hand:

- **The tag-keyed interfaces are real prototypes, all 71**, not predicates.
  A member such as `value`, `href`, `src`, `type`, `disabled`, `getContext` or
  `naturalWidth` exists on a handful of `HTML<Tag>Element` prototypes and on no
  shared one, so the only place to put it without inventing a member on
  `HTMLElement.prototype` is the interface the binary names. `wrap(id)` picks
  the prototype from the tag by one table (`dom.js`), measured per tag.
- **One wrapper per node.** frot made a new wrapper at every read, so `el ===
  el` was false and a property a page set on a node was gone at the next read.
  The arena is append-only and a node's kind never changes, so the wrapper of an
  id is made once and kept; that is also what makes choosing a prototype free
  after the first read. Listeners key by that object, so `Node.prototype` no
  longer carries its own listener trio — it inherits `EventTarget`'s.
- **Order is one pass.** The members of `Element.prototype` are implemented in
  nine modules; the final sweep (`nativebrand.js`) puts each prototype in the
  measured order, rather than threading a definition order through the files.

Not closed by step 3, each a row in §11: the members frot does not implement;
element namespaces (closed since by js.md §22, `bl-5f05`: the arena stores each
element's namespace; what remains is that SVG has the one interface, `SVGElement`);
the WebIDL receiver and argument errors (`'get nodeType' called on an object
that does not implement interface Node.`, `Node.appendChild: Argument 1 is not
an object.`), where frot's are the engine's; a doctype's `nodeName`
(`html` on the binary, `#doctype` in frot — the arena keeps no doctype name).
*(2026-11-23, `bl-3d15`: the arena now keeps the doctype's name, public and
system identifiers; `nodeName`, `name`, `publicId`, `systemId` and
`document.doctype` read as on the binary, and a comment's `data` is writable.)*

**Step 1 landed (`bl-196a`, 2026-11-21).** The document is entry 0 of every
arena (`Document::ROOT`, `NodeKind::Document`).

- **Index 0, not a reserved id.** "Node 0 is the document" is a constant, so
  nothing stores where the document is; a reserved id outside `nodes` would
  need a branch in `node()` and in every `NodeId`-keyed side table. Every
  other id shifts by one, which costs nothing: no view prints a `NodeId`
  (`views/bboxes.rs` numbers elements by its own walk), and the fidelity suite
  is byte-identical.
- **One list.** `roots()` *is* the document node's children; the `roots`
  field is gone, and with it the "parentless means root" branch in `unlink`
  and in the selector matcher's sibling lookup. A node with no parent is now
  only ever a detached one.
- **The views do not meet the node.** They walk from `roots()`, so the
  document node is never entered; the `dom` view is defined as the document
  node's serialization (its children, no wrapper). A parent chain now ends on
  it, and every chain reader in `src/ax`, `src/layout`, `src/dom/conceal.rs`
  and `src/css` asks for an element by tag, which it is not.
- **Syscalls.** `__frot_document` is the id; `__frot_roots` and
  `__frot_query_doc` are deleted (`__frot_children(doc)`, `__frot_query(doc,
  sel)`). A query walks down from its scope node, so a subtree in no document
  is queried like any other; `__frot_matches(id, sel)` asks the selector
  matcher about one element where it stands, which is what `element.matches`
  is. The MutationObserver's `'doc'` sentinel is gone: the document registers
  under its id and is found by the same parent-chain walk as any ancestor.
- **The tree refuses what a browser's does** (`src/dom/hierarchy.rs`). Read off
  the binary — each is a `HierarchyRequestError` whose message is `Node.<method>: `
  plus:

  | attempt | message after the method name |
  |---|---|
  | a child under a text node, a comment, a doctype | `Cannot add children to a Text` / `a Comment` / `a DocumentType` |
  | a node under itself or its own descendant (the document under anything connected) | `The new child is an ancestor of the parent` |
  | the document under a detached element | `May not add a Document as a child` |
  | a doctype under an element | `Cannot insert a DocumentType as a child of an Element` |
  | text under the document | `Cannot insert a Text as a child of a Document` |
  | a second element under the document — **the one already there included** (`document.appendChild(document.documentElement)` throws) | `Cannot have more than one Element child of a Document` |
  | a second doctype, likewise | `Cannot have more than one DocumentType child of a Document` |
  | an element before the doctype | `Cannot insert a root element before the doctype` |
  | a doctype after the element | `Cannot have a DocumentType node after the root element` |
  | `replaceChild`: the same rules with the replaced child set aside (`replaceChild(newHtml, html)` succeeds; `replaceChild(text, html)` gives the text row) | |

  A comment may sit anywhere among the document's children. The rule in the
  second row is also what keeps the arena a tree: before it, `el.appendChild(
  anAncestor)` built a cycle and the next walk did not end. A reference
  sibling that is not a child of the parent appended (a deliberate mercy)
  until `bl-140d`; it is now the binary's `NotFoundError` (js.md §23.1 step
  5).
- **Also read, and now true of frot:** `el.outerHTML = …` on an element in no
  tree is a no-op, and on the document's child throws
  `NoModificationAllowedError: Modifications are not allowed for this document`;
  `detached.matches('div')` and `detached.querySelector(…)` answer from the
  detached subtree (frot answered `false`/`null`: it searched the document).

What a page sees from step 1 alone: `html.parentNode === document` (was
`null`), `html.previousSibling` is the doctype, `getRootNode()` of a connected
node is the document by walking, the refusals above, and the two detached
answers. `html.parentElement` stays `null`.

**Step 2 landed (`bl-de06`, 2026-11-21).** A fragment is an arena node
(`NodeKind::Fragment`): parentless, never a child. `insert_child` given one
moves its children, in order, to where it was aimed and leaves it empty — the
DOM's own "insert", one rule in `src/dom/mutate.rs` in place of the prelude's
`drain` and its two `nodeType === 11` branches. `parse_fragment` returns one
fragment, so `innerHTML`/`outerHTML` are one insertion each. The step-4 half of
the fragment's shape landed here too, because the wrapper could not stay
hand-written once the node was real.

| question | Firefox 153.0esr | frot before | frot now |
|---|---|---|---|
| `Object.getPrototypeOf(DocumentFragment.prototype)` | `Node.prototype` | `EventTarget.prototype` | `Node.prototype` |
| `DocumentFragment.prototype` own members | `getElementById, prepend, append, replaceChildren, moveBefore, querySelector, querySelectorAll, children, firstElementChild, lastElementChild, childElementCount, constructor` | nine hand-written (`appendChild`…`firstChild`) | `getElementById, prepend, append, querySelector, querySelectorAll, children, constructor` |
| `new DocumentFragment().parentNode` / `.nodeValue` / `.textContent` / `.isConnected` | `null` / `null` / `''` / `false` | `undefined` ×4 | as measured |
| a child appended to a fragment: `.parentNode`, `.getRootNode()` | the fragment ×2 | `null`, itself | the fragment ×2 |
| `frag.querySelector`, `frag.getElementById`, `frag.cloneNode(true)`, `frag.textContent = 'x'`, `frag.contains(kid)` | work | absent (`not a function`) | work |
| `el.appendChild(frag)` | returns `frag`, now empty; the children are `el`'s | same | same, moved by the arena |
| `fragB.appendChild(fragA)` | `fragB` gains `fragA`'s children | `fragA` itself was pushed into `fragB`'s list | as measured |
| `Element.prototype.append === DocumentFragment.prototype.append` | `false` | — | `false` |
| `frag.appendChild(frag)`, `kid.appendChild(itsFragment)` | `…The new child is an ancestor of the parent` | no error | as measured |
| `frag.appendChild(doctype)` | `…Cannot insert a DocumentType as a child of a DocumentFragment` | no error | as measured |
| a fragment into the document: holding text; holding an element when the document has one, or two elements | `…Cannot insert a Text as a child of a Document`; `…Cannot have more than one Element child of a Document` | — | the same, from `src/dom/hierarchy.rs`, which asks the rules of the fragment's children |

A MutationObserver sees a fragment insertion as one record for the run of
nodes moved (and one removal on the fragment, if it is observed), as the DOM
specifies; that order between two observers is frot's first-queued order and
was not read off the binary. The staging fragment's negative ids are gone.

**Step 4 landed (`bl-9f79`, 2026-11-22).** `document` is `wrap(<document
id>)` over `HTMLDocument.prototype → Document.prototype → Node.prototype →
EventTarget.prototype`. The members six modules assigned onto the object are
on `Document.prototype` in the captured order; the instance owns `location`.

| question | Firefox 153.0esr | frot before | frot now |
|---|---|---|---|
| `Object.getOwnPropertyNames(document)` | `["location"]` | 32 names | `["location"]` |
| `Object.prototype.toString.call(document)` | `[object HTMLDocument]` | `[object Object]` | `[object HTMLDocument]` |
| `document instanceof Node` | `true` | `false` | `true` |
| `document.appendChild`, `.childNodes`, `.firstChild`, `.contains`, `.removeChild`, `.replaceChild` | present, from `Node.prototype`; `childNodes.length` 2 | absent | present, from `Node.prototype`; 2 |
| `document.textContent` / `.nodeValue` / `.ownerDocument` / `.parentNode` | `null` ×4; `document.textContent = 'x'` changes nothing | `undefined`, `undefined`, `null`, `undefined` | `null` ×4; no change |
| `Object.getOwnPropertyNames(HTMLDocument.prototype)` | `["constructor"]` | interface absent | `["constructor"]` |
| `Object.getOwnPropertyNames(Document.prototype).length` | 232 | interface absent | 30 — the 29 below and `constructor` |
| `document.implementation === document.implementation` | `true` | `true` (a stored object) | `true` |
| `document.appendChild(document.createTextNode('x'))`, `(document.documentElement)`, `replaceChild(text, html)` | the §3.21 step-1 refusals | not callable | the same refusals |

frot's 29 `Document.prototype` members, in the binary's order:
`getElementsByTagName, getElementsByClassName, createElement, createElementNS,
createDocumentFragment, createTextNode, createComment, getElementsByName,
hasFocus, getElementById, prepend, append, querySelector, querySelectorAll,
implementation, compatMode, documentElement, cookie, readyState, body, head,
scripts, defaultView, onreadystatechange, currentScript, hidden,
visibilityState, activeElement, children`. The listener trio is no longer the
document's own: it inherits `EventTarget`'s through `Node`.

Left, each in §11: the 203 `Document.prototype` members frot does not
implement (`title`, `URL` *(built 2026-11-24, `bl-09c8`, with `documentURI` and `forms`)*, `referrer`, `createEvent`, `createRange`,
`doctype` *(built 2026-11-23, `bl-3d15`)*, … — a page that calls one gets `undefined`, as before);
~~`document.cloneNode()` returns an empty text node where the binary returns a
second `HTMLDocument` (frot has one document); `document.implementation` is a
plain object, not a `DOMImplementation`, and `createHTMLDocument()` returns a
plain object, not a document.~~ *(Built 2026-11-29, `bl-f7f0`, js.md §17:
each is the binary's object.)*

### 3.22 Referrer, site and cookies across redirects (`bl-b298`, 2026-11-24)

**Method.** The §3.19 rig (Firefox 153.0esr, fresh profile, Marionette
`Navigate` = a typed navigation) against a local server logging every
request's headers, reached as `127.0.0.1` (site B) and `localhost` (site A,
cross-site with B). `SameSite=Strict` and `Lax` cookies were set on A first.

| case | Firefox 153.0esr, landing request | frot before |
|---|---|---|
| typed → B `/r` 302 → B `/land` | no `Referer`; `Sec-Fetch-Site: none`; `Sec-Fetch-User: ?1`; `document.referrer` `''` | `Referer: B/r`, site `same-origin`, `document.referrer` `B/r` |
| typed → B 302 → A `/land` | as above; cookie `lx=1` only (Strict withheld) | `Referer` B's origin, site `cross-site` |
| typed → B 302 → A `/r` 302 → A `/land` | both A hops: site `none`, Strict withheld (one cross-site hop taints the rest) | landing sent Strict (only the previous hop was judged) |
| meta refresh F → `/r` 302 → `/land` | `Referer` F (both hops); site `same-origin`; **no `Sec-Fetch-User`** | `Referer: /r`; `Sec-Fetch-User: ?1` on every followed hop |
| subresources of a redirected landing | `Referer` the landing; site against it | same |
| page A → `img` A `/x` 302 → B 302 → A `/img.png` | B hop: `Referer` A's origin, `cross-site`; back on A: **`Referer` still A's origin, `cross-site`, no cookies** | A hop sent the full page URL, `same-origin`, and every cookie |
| `location.reload()` | the document's URL (the post-redirect one), no `Referer`, site `none`, no `Sec-Fetch-User` | see below |
| `location.replace(location.href)` / `location.href = location.href` | `Referer` the document, site `same-origin`, no `Sec-Fetch-User` | see below |

**Rule, as built.** `src/fetch/request.rs` `Lineage`: a request carries its
initiator (the document, or none for the user's navigation), the URLs its
redirect chain already requested, and the `Referer` the previous hop sent. A
hop's `Referer` is that previous value re-trimmed for the new target (so once
cut to an origin it stays cut); a hop never becomes the referrer.
`Sec-Fetch-Site` is `none` at every hop of the user's navigation, else the
worst relation of the initiator and every earlier hop to the target; the
cookie jar judges SameSite (and fetch's same-origin credentials) against the
same chain. `Sec-Fetch-User` rides only the user's navigation, never a hop the
document directed.

**Fixed 2026-12-18 (`bl-819a`).** frot's re-issue (a challenge round or a
script-asked reload, `challenge.md` §12) was a second *typed* navigation of
the caller's URL: it walked the caller's redirects again and sent
`Sec-Fetch-User: ?1`. It now GETs the document's own URL as the two rows
above: `Lineage::reload()` (no initiator, not user-activated) for
`location.reload()` and for a declared challenge whose script asked nothing,
the document as initiator for `location.replace`/`assign`/`href =` of itself.

### 3.23 Which first-request signal earns Cloudflare's challenge (`bl-b53e`, 2026-11-29)

**Question.** `frames.md` §3.1 measured frot served Cloudflare's managed
challenge — a 403 carrying `cf-mitigated: challenge` — on medium.com and
npmjs.com/package/react, where the pinned Firefox 153.0esr from the same
machine is not. Cloudflare answers the first request before any script runs,
so the difference is in that request. Which part of it decides?

**Answer.** The TLS ClientHello, first. Stock rustls's ClientHello is
challenged whatever follows it — with Firefox's HTTP/2 preface byte for byte
it was still challenged 6 times in 8. Firefox's ClientHello was never
challenged, whatever followed it (0 in 32). A ClientHello that is neither
Firefox's nor stock rustls's was challenged only when the HTTP/2 preface was
not Firefox's either. `Accept-Encoding` decides nothing.

**Method.** One machine, one egress (not verified to be the §3 reference
egress; no address is recorded to compare against), six sessions between
18:53 and 20:23 UTC on 2026-11-29. In each session every variant made one
request per round to each site, four rounds, variants in shuffled order, the
two sites alternating so one site saw a request at most every ~38 s. Every
session carried the real Firefox as its same-hour control. Every request is a
fresh client: no cookie, no session ticket. About 135 requests per site in
all, plus ~20 fingerprint reads from `tls.peet.ws`.

- **rig** — the Firefox 153.0esr tarball of §3.10, headless, a fresh profile
  per request, Marionette with page-load strategy `eager`. Challenged = the
  navigation's `responseStatus` is 403 or the title is "Just a moment…".
- **frot** — the release build of `main` at `70645d5`, `--out text`, no
  `--js`; challenged = `http.status` 403 with `cf-mitigated: challenge`.
  Variants are throwaway builds in the session scratchpad, never committed
  (what each changed is in §3.23.4).
- **curl** — `curl_cffi` 0.17.0 (curl-impersonate over BoringSSL), installed
  in the session scratchpad only. Its `firefox153` target reads byte-identical
  to the rig on `tls.peet.ws` (JA3 hash, JA4, peetprint, akamai-h2). Each
  layer can then be set on its own: TLS by a JA3 string plus frot's signature
  algorithms, permuted extensions, no GREASE; HTTP/2 by an akamai string plus
  the `PRIORITY` flag on or off; headers by an ordered list. Headers were
  always Firefox's navigation set in Firefox's order (which is frot's order
  too, §3.23.3); only `Accept-Encoding` varied.

The curl stand-in for frot's TLS is **close, not equal**, and that turned out
to matter: BoringSSL sends `renegotiation_info` (65281) where rustls sends the
`00ff` cipher, and omits `status_request` (5). Its JA4 is
`t13d911h2_f91f431d341e_cd9b308b991c`; frot's is
`t13d1011h2_61a7ad8aa9b6_f9531d972513`.

#### 3.23.1 Challenge rate per variant

"F" = that layer as Firefox sends it, "f" = as frot sends it, "~f" = the curl
stand-in for frot's TLS, "t" = frot's TLS with the two stock-rustls changes of
§3.23.4. Challenged / requests.

| # | client | TLS | HTTP/2 | `Accept-Encoding` | medium.com | npmjs.com |
|---|---|---|---|---|---|---|
| 0 | **rig — real Firefox** | F | F | F | **0/24** | **0/24** |
| 1 | **frot, `main`** | f | f | f | **8/16** | **14/16** |
| 2 | frot `-H "Accept-Encoding: gzip, deflate, br, zstd"` | f | f | F | 2/4 | 3/4 |
| 3 | frot, throwaway: Firefox's SETTINGS set | f | SETTINGS F | f | 1/4 | 3/4 |
| 4 | **frot, throwaway: Firefox's whole HTTP/2** (akamai hash equal) | f | **F** | f | **2/4** | **4/4** |
| 5 | frot, throwaway: TLS changed | t | f | f | 2/4 | 4/4 |
| 6 | **frot, throwaway: TLS changed + Firefox's whole HTTP/2** | t | **F** | f | **0/4** | **1/4** |
| 7 | curl, everything Firefox | F | F | F | 0/4 | 0/4 |
| 8 | curl | F | F | f | 0/4 | 0/4 |
| 9 | curl | F | f | F | 0/4 | 0/4 |
| 10 | curl | F | f | f | 0/4 | 0/4 |
| 11 | curl | ~f | F | F | 0/4 | 0/4 |
| 12 | curl | ~f | F | f | 0/8 | 1/8 |
| 13 | curl | ~f | f | F | 2/4 | 4/4 |
| 14 | curl, everything frot-shaped | ~f | f | f | 6/12 | 12/12 |

Inside frot's HTTP/2 (curl, TLS ~f, `Accept-Encoding` f), one component set
to Firefox's at a time; and inside the TLS stand-in, one ClientHello
component:

| # | changed to Firefox's | medium.com | npmjs.com |
|---|---|---|---|
| 15 | SETTINGS set `1:65536;2:0;4:131072;5:16384` (id 1 added *and* id 6 dropped) | 0/8 | 3/8 |
| 16 | id 6 `MAX_HEADER_LIST_SIZE` dropped only | 1/4 | 4/4 |
| 17 | id 1 `HEADER_TABLE_SIZE=65536` added only | 3/4 | 4/4 |
| 18 | pseudo-header order `m,p,a,s` only | 2/4 | 4/4 |
| 19 | HEADERS `PRIORITY` weight 42 only | 2/4 | 4/4 |
| 20 | extension order fixed, not permuted | 1/4 | 4/4 |
| 21 | signature algorithms in Firefox's order, `ed25519` dropped | 3/4 | 4/4 |

#### 3.23.2 What decides — and how sure that is

1. **Firefox's ClientHello is sufficient.** Rows 7–10: 0/32, with frot's
   HTTP/2 preface and frot's `Accept-Encoding` included. With the rig's 0/48
   that is 80 unchallenged requests. *Strong.*
2. **Stock rustls's ClientHello is sufficient to be challenged, on
   npmjs.com.** Rows 1–4 — frot's own TLS under four different HTTP layers,
   row 4 being Firefox's preface exactly — are challenged on npmjs.com
   24/28, and never fewer than 3 in 4 for any one of them. *Strong* for
   npmjs.com. medium.com challenges about half the time under every frot-TLS
   variant (13/28) and separates nothing.
3. **An unfamiliar ClientHello is challenged only together with a
   non-Firefox HTTP/2.** The curl stand-in (rows 11–14) and frot with two
   TLS changes (rows 5–6) both pass with Firefox's preface (1/24 and 1/8)
   and fail with frot's (24/32 and 6/8). *Moderate:* the real-frot half is
   8 requests a side.
4. **One reading fits all three:** Cloudflare scores the request, stock
   rustls's JA4 (`t13d1011h2_61a7ad8aa9b6_f9531d972513` — the fingerprint of
   every stock-rustls client, reqwest's included) scores high on its own, and
   an unknown ClientHello scores high only with a second non-browser signal.
   That is inferred from the pattern; Cloudflare states none of it.
5. **`Accept-Encoding` decides nothing** (row 2 against row 1; row 8 against
   row 7; row 10 against row 9).
6. **Inside HTTP/2 no single component is enough** (rows 16–19). The
   SETTINGS set moves the most (row 15, 3/16 against row 14's 18/24), and
   only with id 1 added *and* id 6 dropped together.
7. **Not tested:** IP reputation (every variant shared one egress within a
   round, so it cancels within a session but could shift between sessions);
   TCP (one kernel for all); anything after the first response; HTTP/2 first
   stream 3 alone (curl's Firefox preface uses stream 1 and passed, so
   stream 3 is at least not required).

The small-sample caveat is real: rows of 4 rank, they do not measure, and a
1/8 against a 6/8 is suggestive, not proven. The two strong findings (1 and
2) rest on 80 and 28 requests.

#### 3.23.3 Byte-level diff, frot `main` against the rig, first request

Read through `tls.peet.ws/api/all` by each client in the same hour.
Normalized out: `client_random`, session id, key-share bytes, ECH payload,
`padding`.

**TLS ClientHello.**

| field | frot (rustls 0.23.42 + aws-lc-rs 1.19.0) | Firefox 153.0esr |
|---|---|---|
| ciphers | 9 + `00ff` (SCSV): `1301,1303,1302,c02b,c02f,cca9,cca8,c02c,c030,00ff` | 16: the same 9 in the same order, then `c00a,c013,c014,009c,009d,002f,0035` |
| extensions (set) | 11: `0,5,10,11,13,16,23,35,43,45,51` | 17: adds `65281` renegotiation_info, `34` delegated_credentials, `18` SCT, `28` record_size_limit `4001`, `27` compress_certificate (zlib, brotli, zstd), `65037` ECH |
| extension order | **a new random order on every connection**; three reads: `11-35-45-10-5-43-0-51-23-13-16`, `13-0-11-5-35-10-16-43-23-51-45`, `5-13-11-10-23-51-35-43-16-45-0` | fixed: `0,23,65281,10,11,35,16,5,34,18,51,43,13,45,28,27,65037` |
| supported_groups | `4588,29,23,24` | `4588,29,23,24,25,256,257` |
| key_share | `4588,29` | `4588,29,23` |
| signature_algorithms | 10: `0503,0403,0603,0807,0806,0805,0804,0601,0501,0401` | 11: `0403,0503,0603,0804,0805,0806,0401,0501,0601,0203,0201` |
| ALPN, GREASE | `h2,http/1.1`; none | `h2,http/1.1`; none |
| JA4 | `t13d1011h2_61a7ad8aa9b6_f9531d972513` | `t13d1617h2_86a278354501_3cbfd9057e0d` |
| JA3 | a different hash on every connection (the order row) | `6447ab086255d194909d4013b1a89e87` |

**HTTP/2.**

| field | frot (h2 0.4.14, hyper 1.9.0, hyper-util 0.1.20) | Firefox 153.0esr |
|---|---|---|
| SETTINGS | `2:0;4:131072;5:16384;6:16384` | `1:65536;2:0;4:131072;5:16384` |
| WINDOW_UPDATE | 12517377 | 12517377 |
| first HEADERS stream | 1 | 3 |
| HEADERS `PRIORITY` flag | absent | set: weight 42, depends on 0, not exclusive |
| pseudo-header order | `m,s,a,p` | `m,p,a,s` |
| akamai-h2 hash | `1d26549f3d56dddb439e170ebb802ae1` | `6ea73faa8fc5aac76bded7bd238f6433` |

**Request headers** (after the pseudo-headers): identical names, order and
values but one — `user-agent`, `accept`, `accept-language`,
`accept-encoding`, `upgrade-insecure-requests`, `sec-fetch-dest`,
`sec-fetch-mode`, `sec-fetch-site`, `sec-fetch-user`, `priority: u=0, i`,
`te: trailers`. `accept-encoding` is `gzip, br` against
`gzip, deflate, br, zstd`.

**Four statements elsewhere in this document are wrong on this evidence**,
each marked where it stands:

- §3.2 "signature algorithms — identical, in order" was craftls's
  ClientHello. Stock rustls sends the list above.
- §11/§12 say the extension *order* is left free because it is rustls's. It
  is not a fixed rustls order: rustls 0.23.42 **re-randomizes it on every
  connection** (`msgs/handshake.rs`, `order_insensitive_extensions_in_random_order`,
  seeded per handshake by `random_u16`; no knob). No Firefox does that.
  Row 20 says it is not what decides here.
- §12 says rustls has no API for `compress_certificate` (27). It has one:
  `ClientConfig::cert_decompressors` is a public field.
- §6.5/§11 say dropping SETTINGS id 6 "needs a fork of `h2`". `h2` sends id 6
  only when `client::Builder::max_header_list_size` is called; it is hyper
  that calls it unconditionally. A 6-line patch to hyper (row 3's build)
  sends exactly `1:65536;2:0;4:131072;5:16384`.

#### 3.23.4 What closing each difference would take

Versions are `Cargo.lock`'s; each API was read in that version's source.
"Throwaway" is what rows 3–6 ran.

| difference | measured weight | what closes it | size |
|---|---|---|---|
| **stock-rustls JA4**, made *unfamiliar* | decisive with row 6's HTTP/2 | Two stock-rustls changes, no fork (row 5/6's build): `cert_decompressors` = zlib and brotli decompressors over `flate2`/`brotli`, both already linked (sends 27 with `zlib, brotli`); and the provider's `signature_verification_algorithms.mapping` in Firefox's order without `ed25519` (the two SHA-1 schemes stay out — I2, webpki cannot verify them). JA4 becomes `t13d1012h2_61a7ad8aa9b6_aeebea899f2f`. Production: a static mapping needs `rustls-webpki`'s algorithm statics as a direct dependency (already in the tree; not a new crate) | throwaway ~45 lines; production ~70 + tests; the §12 recorder's "27 absent" assertion flips |
| **HTTP/2 preface = Firefox's** | decisive with row 6's TLS; not alone (row 4) | (a) SETTINGS: patch hyper's `proto/h2/client.rs` `new_builder` — drop the unconditional `max_header_list_size`, set `header_table_size(65536)` (throwaway: 6 lines). Upstream form: hyper's `max_header_list_size` as `Option` and a hyper-util `http2_header_table_size` passthrough. (b) pseudo-order and `PRIORITY`: fork `h2` — `frame/headers.rs` `Iter::next` emits pseudo-headers in a fixed `method, scheme, authority, path`, and no client API sets `PRIORITY` (throwaway: 14 lines, weight 42 on every request). Production needs a per-request weight — Firefox sends 42 on a navigation and 22 on a `fetch`/XHR (§3.10) — so an API through hyper too. (c) stream 3: not shown to matter | two `[patch.crates-io]` forks (hyper, h2) until upstream takes them; tens of lines each |
| ClientHello byte-exact (ciphers, 65281/34/18/28/65037, third key share, groups 25/256/257, fixed order) | sufficient (rows 7–10) | rustls implements no CBC or RSA-key-exchange suite, has no API for 65281/34/18/28 or a third key share, and randomizes order unconditionally: a rustls fork. Or BoringSSL, blocked by §1's missing musl C++ toolchain. (P-521 alone could be a custom `SupportedKxGroup` over aws-lc-rs, ~60 lines; ECH GREASE exists as `EchMode::Grease` but `with_ech` forces TLS 1.3 only.) | the §1/§6.3 trade |
| `Accept-Encoding: gzip, deflate, br, zstd` | none (rows 2, 8, 10) | `deflate` is `flate2::read::ZlibDecoder`, already linked; `zstd` needs a decoder. Measured with `ruzstd` 0.8.3 (pure Rust) in a throwaway build: **+122,720 B** stripped release for both | ~10 lines + one new crate |

#### 3.23.5 Options for Mark

What this reopens is §1's ruling and §6.3's: coherent, not byte-identical, and
no fork.

- **A. Declare it.** frot is challenged on these two sites about half the
  time (medium.com) to nearly always (npmjs.com), and says so
  (`needs:["human"]`). Nothing built.
- **B. Unfamiliar ClientHello + Firefox's HTTP/2** (rows 5–6). The two
  stock-rustls changes plus §7's stage C (hyper and `h2` patches, offered
  upstream, carried as `[patch]` forks meanwhile). Measured 1/8 on real
  frot against 22/32 for `main`. Every change moves a field *to* the pin, so
  nothing becomes less coherent. **Its weakness is that it works by being
  unknown, not by being Firefox**: the new JA4 is frot's alone, and a
  defence that learns it closes this route again. It also needs two forks,
  which §6.3 and §7 said to avoid; §7 already planned stage C via upstream.
- **C. Byte-exact ClientHello.** The only route measured to be *sufficient*
  on its own and durable (0/32). It needs a rustls fork or BoringSSL — the
  trade §1 and §6.3 refused; nothing here lowers its price.
- **Not recommended in any option:** changing `Accept-Encoding`. It costs a
  crate and 120 KiB and moved nothing.

**Recommendation: B, staged, with A's honesty kept.** Do stage C of §7 as
§7 already says (upstream first), and the two stock-rustls changes, which are
Firefox facts frot currently gets wrong and need no fork. Re-measure with this
same method when both are in; if it holds near row 6, stop there. Revisit C
only if the unfamiliar fingerprint gets learned (row 6's rate climbing back
toward row 1's) — that is the trigger, and it is measurable with this
harness.

> **Ruled 2026-12-01 (`bl-c4c8`): C, by forking rustls** — Mark: *"I think we
> just gotta do the fork of the library."* The recommendation above was not
> taken. Design: §16. One correction to this section from that pass: "nothing
> here lowers its price" was untested; the fork's price turned out to be 168
> lines (§16.3). And "Firefox's ClientHello" in rows 7–10 was
> curl-impersonate's, whose encrypted-client-hello placeholder length is
> random where Firefox's is fixed (§16.1).

### 3.24 The challenge rate with Firefox's ClientHello (`bl-e5c7`, 2026-12-21)

**Question.** §3.23 found Cloudflare challenging frot for its ClientHello.
frot now sends Firefox 153's, byte for byte (§16, `bl-b225`). Is it still
challenged?

**Answer.** Not more than Firefox is. On medium.com the build before the
switch was challenged 13 times in 16 and the build after it 0 in 32. On
npmjs.com/package/react: 16 in 16 before, 3 in 32 after. The pinned
Firefox, in the same rounds, was challenged 0 in 33 and 4 in 31. So the
ClientHello was the cause, and what is left on npmjs.com is a rate the real
browser shares from this egress at this hour.

**Method.** §3.23's: one machine, one egress (no address recorded), every
request a fresh client with no cookie and no session ticket, variants in
shuffled order within a round, the two sites alternating 20 s apart, so one
site saw a request every 40 s. Script: `identity-evidence/capture/measure.py`.

- **before** — the release build (static musl) of `main` at `a6f6d34`, the
  last commit on stock rustls 0.23.42. `--out text`, no `--js`.
- **after** — the same build of the tree `bl-b225` landed (`71adbb7`), on
  `frot-rustls` 0.23.4900.
- **rig** — the Firefox 153.0esr tarball, headless, a fresh profile per
  request, Marionette, page-load strategy `eager`.

Challenged, for frot: HTTP 403 with `cf-mitigated: challenge` (frot reports
it `status: "needs"`, `needs: ["js"]`). For the rig: the navigation's
`responseStatus` is 403 or the title starts "Just a moment".

Two runs. **Run 1**, 10:41–11:13 UTC: all three variants, 16 rounds, 96
requests. **Run 2**, 11:28–11:58 UTC, after a 15-minute pause: after and
rig only, 16 rounds, 64 requests — to see the two without the before build's
29 challenged requests arriving from the same address in the same minutes.

Challenged / requests:

| client | TLS | medium.com | npmjs.com |
|---|---|---|---|
| **rig — real Firefox**, run 1 | Firefox | 0/16 | 1/15 |
| **frot before** (stock rustls), run 1 | rustls's own | **13/16** | **16/16** |
| **frot after** (fork), run 1 | Firefox's, byte for byte | **0/16** | **2/16** |
| rig, run 2 | Firefox | 0/17 | 3/16 |
| frot after, run 2 | Firefox's, byte for byte | 0/16 | 1/16 |

One rig request to npmjs.com in run 1 was lost (Firefox did not open its
control port in time), hence 15. Run 2 hung on a rig start after 57
requests and was stopped; two more rounds at 11:57 completed it, which is
why the rig has 17 on medium.com.

**What it shows, and how sure that is.**

1. **The before row reproduces §3.23** (8/16 and 14/16 there; 13/16 and
   16/16 here). The egress still earns the challenge for stock rustls's
   hello, three weeks on. *Strong.*
2. **The ClientHello was the cause.** Same binary but for the TLS library,
   same rounds: 29 of 32 challenged before, 2 of 32 in the same run (3 of 64 over both) after. *Strong.*
3. **frot is not told apart from Firefox.** 3 in 32 against
   4 in 31 on npmjs.com, 0/32 against 0/33 on medium.com. The samples are
   too small to say the two rates are equal — only that this measurement
   cannot separate them. *Moderate.*
4. **Firefox itself is challenged sometimes**, which §3.23 never saw (0 in
   48). Run 2, without the before build, did not make it
   rarer (rig 3/16, against 1/15 in run 1), so the before build's traffic is
   not the explanation; this egress, on this day, is. Whatever Cloudflare
   scores there — the address's history most plausibly — is outside the
   request and so outside frot.
5. **Not tested:** a second egress; `--js` (the challenge frot does meet is
   declared, `needs: ["js"]`, and the round trip is `challenge.md`'s); any
   site but these two.

**Against the pass line.** `bl-e5c7` asked for frot 0 of 16 on each site
with the rig at 0 of 16. On medium.com that holds. On npmjs.com neither frot
nor the rig was at zero, so the line as written is not met and cannot be:
it assumed Firefox is never challenged. The ball's fallback — "if frot is
still challenged, that is the trigger for §7 stage C" (Firefox's HTTP/2
preface) — is read here as **not fired**: stage C would be justified by frot
doing worse than Firefox, and that is not what was measured.

## 4. The one profile

`BrowserProfile` is a single `const` (proposed home: `src/fetch/profile.rs`).
**Every fact below has exactly one definition site.** Nothing here is stored
twice, and nothing derived from it is stored at all.

Today these facts are scattered across four files, which is the defect:
`USER_AGENT` at `src/fetch.rs:26`, `FIREFOX_105` in `src/fetch/firefox_tls.rs`,
`productSub`/`platform`/`language` at `src/js/prelude/env.js:111-115`, and
`Accept-Language` in `fetch.rs` disagreeing with `language` in `env.js`.

### 4.1 Stored — the profile constant

| fact | value (Firefox 153.0esr) |
|---|---|
| `version_major` | `153` |
| `pinned` / `eol` | `2026-08-11` / `2027-09-07` — the last **published** 153.x release (153.27; calendar read 2026-11-17), never an estimate (§2) |
| `user_agent` | `Mozilla/5.0 (X11; Linux x86_64; rv:153.0) Gecko/20100101 Firefox/153.0` |
| `platform` | `Linux x86_64` — the UA's second comment segment, and `navigator.platform`/`.oscpu` |
| `window_system` | `X11` — the UA's *first* comment segment, and the whole of `navigator.appVersion` (`5.0 (X11)`). Not computable from `platform`: mapping an OS to its windowing token is a table, not a rule |
| `locale` | `en-US`, fallback `en` |
| `ciphers` (16, wire order) | `1301,1303,1302,c02b,c02f,cca9,cca8,c02c,c030,c00a,c013,c014,009c,009d,002f,0035` — 140esr's `c009` is gone (§2) |
| `extensions` (17, wire order) | `0,23,65281,10,11,35,16,5,34,18,51,43,13,45,28,27,65037` |
| `extension_order` *(`bl-b225`)* | the row above with the two extensions only a later hello carries, at NSS's positions: `42` after `51`, `44` after `13` |
| `supported_groups` | `4588,29,23,24,25,256,257` |
| `key_share_groups` | `4588,29,23` — **3 shares** |
| `signature_algorithms` (11) | `0403,0503,0603,0804,0805,0806,0401,0501,0601,0203,0201` |
| `alpn` | `["h2","http/1.1"]` |
| `record_size_limit` | `16385` (`0x4001`) |
| `cert_compression` | `zlib(1), brotli(2), zstd(3)` |
| `delegated_credentials` *(measured 2026-12-01, §16.1)* | `0403,0503,0603,0203` |
| `ech_placeholder` *(same)* | extension 65037 on every hello: KDF `0001`, AEAD `0001` or `0003`, 32-byte key, payload 239 bytes on a first hello |
| `grease` | **none** |
| `h2_settings` (4, in order) | `HEADER_TABLE_SIZE=65536, ENABLE_PUSH=0, INITIAL_WINDOW_SIZE=131072, MAX_FRAME_SIZE=16384` |
| `h2_window_update` | `12517377` |
| `h2_initial_stream_id` | `3` |
| `h2_headers_priority` | `PRIORITY` flag set, `weight=42, depends_on=0, exclusive=0` |
| `h2_pseudo_order` | `m,p,a,s` |
| `nav_headers` (order) | `Host, User-Agent, Accept, Accept-Language, Accept-Encoding, Connection, Upgrade-Insecure-Requests, Sec-Fetch-Dest, Sec-Fetch-Mode, Sec-Fetch-Site, Sec-Fetch-User, Priority` |
| `accept_document` | `text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8` |
| `accept_image` | `image/avif,image/webp,image/png,image/svg+xml,image/*;q=0.8,*/*;q=0.5` — every `<img>` request (`bl-49f1`, §3.20); it advertises AVIF, so frot sizes AVIF (I2) |
| `accept_encoding` | `gzip, deflate, br, zstd` — **subject to I2**, see §6.3 |
| `js_build_id` | `20181001000000` — Gecko's *privacy-frozen* constant, not the real BuildID |
| `js_hardware_concurrency` | `8` — a pinned low-entropy constant, see §8 |
| `screen` | `1920×1080`, `avail*` equal (no taskbar), the window at `screenX/Y` 0 — a pinned common desktop, see §8 (`bl-ca20`) |

**Where this table lives (`bl-7523`, 2026-08-12): `src/fetch/profile/pin.rs`,
and nothing else is in that file.** It was split out of `profile.rs` — which now
holds only the shapes and the derivations — so the claim below that "a pin change
is an edit to §4.1 and nothing else" is literally true of the tree: it is an edit
to one file. The same ball moved four rows that were declared here but stored
nowhere into the const, because a fact the oracle must read cannot live only in a
document: `ciphers` and `extensions` (the full 17-entry ordered lists, which JA4
hashes), `record_size_limit`, and `cert_compression`. `h2_initial_stream_id`
moved in for the same reason. `cipher_count` was **deleted** in exchange — with
the list stored, a count beside it was the same fact twice (I1/I6).

### 4.2 Derived — computed, never stored

| derived fact | from |
|---|---|
| `Accept-Language: en-US,en;q=0.9` | `locale` (the q-value is Gecko's rendering of `en-US, en`; 153esr raised it from the `q=0.5` 140esr sent) |
| `navigator.language` / `.languages` | `locale` — **the same source as the header**, which is why they can no longer disagree |
| `user_agent` | `version_major` + `window_system` + `platform` + `product_sub` — the `Gecko/20100101` trail *is* `productSub`, so the UA cannot drift from the `navigator` fact |
| `navigator.userAgent` | the **effective** UA — the same string the transport sent, which is why they can no longer disagree |
| `navigator.appVersion` | `window_system` alone: **`5.0 (<window system>)`**, i.e. `5.0 (X11)`. Gecko freezes it at the platform token and it does *not* track the version or the UA |
| `navigator.platform` / `.oscpu` | `platform` (§4.1), the same token the UA's second comment segment carries |
| every JA4/JA4_r/JA4_ro and the akamai-h2 fingerprint | **computed from the capture** by `ja4.rs` / `h2_wire.rs`, never hand-written (§12). JA3/JA3N/peetprint are **not** computed — §12's 2026-08-12 correction says why |
| h1 header casing | the profile's canonical names — Title-Cased for h1, lowercased for h2, by the *one* serializer |
| ALPN offer | intersected with what the transport can actually speak (I2) |

*Corrected 2026-08-12 (`bl-6491`).* The `appVersion` row read "`user_agent`
(`appVersion` = UA minus the `Mozilla/` prefix)" — a rule that was **wrong the
day it was written**, and §8's measured table said so on both ESR lines: Gecko
returns `5.0 (X11)`, never the UA. The code followed the rule, so any page
comparing `navigator.appVersion` with `navigator.userAgent` saw the two
self-descriptions disagree in a way no Firefox produces — the exact
self-contradiction §1 exists to refuse, and worse than a residual, because a
residual is a declared difference from Firefox while this was frot differing
from *itself*. Two consequences settled with it:

- **`appVersion` is a derivation, and `window_system` is the fact it derives
  from.** `5.0 (X11)` is not computable from anything §4.1 already held — the
  OS→windowing-token map is a table, not a rule — so the token is stored (§4.1)
  and `appVersion` falls out of it. A re-pin still edits one file and
  regenerates nothing: 153esr→160esr moves `major`, and `appVersion` correctly
  does not move.
- **It derives from the *pin*, not from the effective UA — which is I5.** A `-H
  "User-Agent: …"` override "replaces the UA string … and changes **nothing
  else**". `navigator.userAgent` still echoes the override (the shim never lies
  about who fetched); `appVersion` does not, because Gecko would not have
  changed it either.

Note what §4.2 buys: `firefox-esr140.md` lists "8 hash values that must be
regenerated" if the pin changes. Under this design there is **nothing to
regenerate** — the ordered capability lists are authoritative and the hashes fall
out. A pin change is an edit to §4.1 and nothing else.

---

## 5. Invariants

Each is a testable assertion, not a guideline.

- **I1 — One definition site.** No version literal, UA substring, cipher/group/
  extension id, HTTP header value, or `navigator` fact appears anywhere but the
  profile constant. `env.js` receives its facts through a syscall
  (`__frot_env_profile`), the way it already receives the UA — there is no second
  copy in JS.
- **I2 — Never advertise what you cannot speak.** Three sub-rules, one principle:
  ALPN ⊆ protocols the transport implements; `Accept-Encoding` ⊆ encodings the
  transport can decode; every group in `supported_groups`/`key_share` genuinely
  negotiable by the crypto provider. **This is not a preference — it is what
  makes the client coherent rather than a costume**, and it is why `bl-abca` may
  not flip ALPN to `h2` before h2 works (§7). The existing `Accept-Encoding`
  comment in `fetch.rs` already states this rule for content-encoding; I2
  generalizes it.

  **Amended 2026-12-18 (Mark, on `bl-97c8`; proposed by `bl-29b5`).** A
  byte-exact ClientHello cannot satisfy I2 as first written: Firefox offers 7
  cipher suites, 2 key-exchange groups, 2 signature schemes and delegated
  credentials that rustls cannot perform. I2 now reads: **never advertise
  what you cannot speak, except an entry on the profile's advertised-only
  list; choosing one of those ends the handshake with an error that names
  it.** The list is §16.5 and has no other home; nothing is ever accepted
  unverified. ALPN and `Accept-Encoding` get no exception. In force on the
  wire since `bl-b225` (2026-12-21): each of the four refusals is tested
  against a server that makes the choice (`transport/refusal_tests.rs`).
- **I3 — Identity is scheme- and transport-invariant.** The same profile yields
  the same header names, order, and values over `http` and `https`, and over h1
  and h2 (modulo h2's mandatory lowercasing and its pseudo-header block). This
  invariant is exactly what §3.4 violates today.
- **I4 — Identity is destination-derived, not seam-derived.** The header set is a
  pure function of `(profile, destination)` where destination ∈ `{document,
  style, script, empty}`, computed in one place. It is never a function of which
  connector, agent, or call site the request happened to traverse.
- **I5 — `-H` is a value override, not a profile switch.** A caller's
  `-H "User-Agent: …"` replaces the UA string in *both* the request and
  `navigator.userAgent` (already true via `fetch::user_agent` — the shim never
  lies about who fetched) and changes **nothing else**. There is no second,
  hidden profile system and no `--profile` flag.
- **I6 — Derived facts are computed.** Anything in §4.2 that appears as a stored
  literal is a bug.
- **I7 — Profile selection is a constant.** No flag, no env var, no config file.
  Severability: removing a capability deletes config, never edits core.
- **I8 — The profile expires.** `tests/hygiene/persona.rs` asserts
  `today < profile.eol` against the **wall clock**, and — as a negative control —
  that the pin *does* go stale one ESR horizon out, so the gate cannot be
  snoozed by pushing `eol` past the calendar. When the pinned ESR line goes
  end-of-life, `cargo test` fails, forcing a re-capture. No calendar, no
  reminder, no knob.

  *Corrected 2026-08-11 (`bl-04ab`): this read "the build fails", and nothing
  fired at all — `is_current` had no production caller and every test caller
  passed a fabricated `SystemTime`, so no code ever asked whether the pin was
  stale today. The gate now exists and it is a **test** failure, matching §2's
  wording. It is deliberately not a build-script clock read: that would make
  every compile consult the calendar to catch, later, exactly what the test run
  catches now, and `cargo build` is the one command that must not depend on what
  day it is.*

---

## 6. Transport route

### 6.1 Decision

> **Superseded in part 2026-12-01 (`bl-29b5`, §16); built 2026-12-21
> (`bl-b225`).** Option C's "no fork" is reversed for the ClientHello; the
> stack below (rustls 0.23 + aws-lc-rs, hyper, tokio) stays, with rustls
> replaced by a fork of itself (`frot-rustls`) and
> `hyper-rustls`/`tokio-rustls` by a connector of frot's own (§16.4). The
> text below is the record of Option C as it stood from 2026-07-21 to
> 2026-12-21; where it says the ClientHello's lists, order or JA4 are a
> declared residual, that is no longer so. The price is §6.3's: a rustls
> security fix reaches frot by the fork's rebase (§16.6), not by
> `cargo update`.

**SELECTED and LANDED (Mark's Option-C ruling, 2026-07-21; `bl-abca`): retire
`craftls`, move to STOCK `rustls 0.23 + aws-lc-rs`, and add real `h2` over hyper
behind the `firefox_tls.rs`/`FetchSession` seam (§7).** The pure-Rust ML-KEM
path, config (c) below, is **preserved as the size-optimized fallback**.

> **Correction (2026-07-21, as-built).** The 2026-07-20 framing said "port the
> craft layer into frot's own repo." When `bl-abca` came to implement it, the
> escalation the ball was designed around fired: **stock rustls 0.23 has no
> ClientHello-crafting API** (upstream issues #1932/#1421/#2498 remain open —
> that is *why* craftls exists), and "porting the craft layer" would mean frot
> owning a rustls fork — re-creating the exact maintenance/CVE liability §6.3
> gives as the whole reason to leave craftls. Mark ruled **Option C**: ship stock
> rustls and **demote the ClientHello order/set to a declared §12 residual**
> rather than fork. frot's handshake is now coherent, current and `cargo
> update`-maintained; it is **explicitly not byte-identical to Firefox** (§1),
> and **JA4 does not match the pin** — accepted, and asserted as a residual, not
> hidden.
>
> **What stock rustls + aws-lc-rs *does* reproduce from the profile:** ALPN order
> `h2, http/1.1`; kx-group order with X25519MLKEM768 first; cipher wire order;
> absence of GREASE (no ESR line sends any); the h2 SETTINGS initial-window / max-frame
> values. **Declared residuals (asserted in §12, never silent):** the cipher
> *list* is rustls's 9 AEAD suites, not Firefox's 17 (so the JA4 *cipher*
> component also differs, not only the extension component); the ClientHello
> extension order/set; secp521r1 + the two FFDHE groups; ≤2 key shares not 3;
> h2 pseudo-order `m,s,a,p` not `m,p,a,s`; no HEADERS PRIORITY.
>
> **Async, as-built.** Mark's async ruling illustrated "current-thread tokio";
> the transport uses a **multi-thread** runtime because `run/gather.rs` calls the
> blocking fetch API concurrently from up to six OS threads (a current-thread
> runtime cannot be `block_on`'d concurrently). The observable contract is
> unchanged — blocking API, runtime owned by the session and dropped at
> invocation end, no work escapes the call.

**Measured, static-musl stripped, verified 2026-07-21 (`bl-abca`):**

| stage | stack | binary | crates | vs today (craftls 7,328,856 B) |
|---|---|---|---|---|
| Stage A | stock rustls 0.23 + aws-lc-rs, ureq kept, ALPN h1 | **7,304,472 B** | 95 | **−24 KiB, −16 crates** |
| Stage B — SHIPPED | hyper h1+h2 + tokio, ureq dropped, ALPN h2 | **7,820,696 B** | 118 | **+480 KiB, +7 crates** |

Stage A confirms the doc's "seam-swap ≈ −32 KiB" thesis (measured −24 KiB).
Stage B is the honest full-h2 figure the §6.1-item-3 caveat said was owed: real
h2 (hyper + hyper-util + hyper-rustls + tokio + h2) plus the gzip/br decoders
that replace ureq's cost **+480 KiB over today**, at **7.46 MiB — comfortably
inside the 5–15 MiB envelope** (close to the §6.2 spike's projected +291 KiB).

The checkpoint this section once carried gated three items. Two are now settled
by Mark's rulings of 2026-07-20 (async, and the C-stack choice, both below); the
third — content-encoding decoders — is an owed *measurement*, not an open
*approval*. So the dependency checkpoint is discharged with evidence here rather
than left pending. `bl-abca` unblocks once the decoder measurement (item 3) lands.

#### Item 1 — the C stack: `aws-lc-rs`, measured 2026-07-20

> **Correction (Mark's ruling, 2026-07-20). `ring` is not pure Rust**, and the
> earlier framing of this move as "pure Rust → C" was wrong. ring 0.17.14 carries
> **17 C files (5,413 lines), 90 pregenerated asm files (156,641 lines) and 38
> perlasm generators** against 28,240 lines of Rust — most of it BoringSSL-derived.
> The migration is **C+asm → C+asm**, not "pure Rust → C". (The same error is
> corrected in `Cargo.toml`'s comment and in `ARCHITECTURE.md`.)

frot was built **for real in three configurations**, static musl, stripped, each
verified fetching live sites 2026-07-20:

| config | stack | binary | crates | vs today |
|---|---|---|---|---|
| **(a)** today | ureq + craftls/`ring` | **7,328,856 B** | 111 | — |
| **(b) — SELECTED** | rustls 0.23 + `aws-lc-rs` at `firefox_tls.rs` | **7,296,312 B** | 96 | **−32 KiB, −15 crates** |
| **(c)** preserved fallback | rustls 0.23 + `ring` + `libcrux-ml-kem` custom kx group | **5,538,872 B** | — | −1.71 MiB |

**Mark selected (b)** on 2026-07-20. So the selected path is **32 KiB smaller
than today and sheds 15 crates.** The earlier
"+2.1 MiB for aws-lc-sys" / "+291 KiB for the route" figures were arithmetically
right and both misleading: `aws-lc-sys` genuinely costs ~2.1 MiB in isolation,
but retiring craftls sheds ~2.13 MiB of baggage (`zstd-sys` + `zstd` +
`zstd-safe` + `brotli 3.5` + a second `brotli-decompressor` + `ring` +
`rustls-webpki 0.102`), almost exactly cancelling it.

Config **(c)** — the pure-Rust ML-KEM path — **works and is preserved as a
fallback, not a hypothesis.** A ~90-line custom `SupportedKxGroup` over the ring
provider backed by `libcrux-ml-kem` links static-pie musl and completes real
handshakes against google.com and cloudflare.com with
`negotiated_kx: X25519MLKEM768`. `libcrux-ml-kem` is formally verified **and
vendored by NSS**, so it is the ML-KEM implementation Firefox itself uses. It was
**not selected** (it is the preserved fallback) because it keeps semi-abandoned
`ring` (self-described "an
experiment", no release in 16 months) and takes permanent custody of hybrid-KEM
glue plus an unbuilt HPKE shim for ECH — the craftls failure mode one layer down.

#### Item 2 — async runtime: **SETTLED** (Mark's ruling, 2026-07-20)

> **Superseded — the old position.** `ARCHITECTURE.md` recorded *"Blocking I/O,
> no async runtime — a single-shot process fetching a handful of resources gains
> nothing from tokio and pays startup + size for it."* Mark superseded it in part
> on 2026-07-20; it is not deleted, it is amended.

Mark ruled: *"it's okay to run async internally to resolve a request more
efficiently, just the returns to the user must be posix-compliant,
lifecycle-deterministic."* An internal `tokio` current-thread runtime is
therefore **permitted** where it buys real concurrency (h2 multiplexing,
`bl-08f6`). The constraint is on the **observable contract**, not the
implementation — and it is **testable, so assert it** (a new I-class invariant
for `bl-d66b`'s oracle):

- the public fetch API stays **blocking**;
- **no work escapes the call** — no detached tasks;
- **no runtime outlives the invocation** — no background reactor surviving return;
- process lifecycle stays **deterministic**.

Startup + RSS delta is still **unmeasured** and stays a **live cost to record
once the runtime lands** — that half of the old rationale is a real cost, not a
prohibition. Measure it in `bl-abca`/`bl-08f6` and record it here.

**Landed (`bl-08f6`).** The concurrency this ruling permits is now exercised: one
bounded primitive (`fetch::fetch_many`) fans a wave of subresource fetches over
the shared pool from `std::thread::scope`, which **joins every worker before it
returns** — the "no work escapes the call" invariant, asserted directly (a wave
against a dead host with a short deadline returns promptly with nothing, no
request left running). It drives both the CSS gather and the JS initial-script
preload warm; the runtime still lives on the `Transport` inside the
`FetchSession`, so it dies with the invocation. h2 multiplexing is proven by a
barrier oracle: four requests that each wedge until all four are present come
back over **one** accepted connection — reason 3 of the §7 h2 call confirmed,
overturning-condition (c) not met.

#### Item 3 — content-encoding decoders: RESOLVED (Mark's steer, 2026-07-21)

**Decision: keep advertising only `gzip, br` — what frot actually decodes — and
leave `zstd`/`deflate` a declared residual (§14 item 6).** This satisfies I2 (do
not advertise what you cannot inflate) without incurring the size of extra
decoders. As-built, `bl-abca` reimplemented the gzip/br decoders (`flate2` +
`brotli`) that ureq used to provide, and the transport sets `Accept-Encoding:
gzip, br` on every request. So the settled Stage-B figure **7,820,696 B**
(measured, table above) already includes the decoders; the earlier "−32 KiB" was
the seam-swap only and is superseded. The Firefox persona's fuller
`gzip, deflate, br, zstd` offer is the residual — a coherent *subset*, honestly
advertised, not a false claim.

### 6.2 Route table (measured 2026-07-19; `lto=fat, codegen-units=1, strip, panic=abort`)

> **Superseded on the size axis by the 2026-07-20 remeasurement (§6.1 item 1).**
> The `+291,040 B (+284 KiB)` route figure and the `+1 crate net (51 → 52)` delta
> below are the 2026-07-19 spike's `r1b` numbers; the three-config rebuild of
> 2026-07-20 supersedes them with **config (b) at −32 KiB / −15 crates vs today**.
> The rows are kept for provenance and for the *qualitative* verdicts (which are
> unchanged); read §6.1 for the authoritative sizes and crate counts. The
> `7,111,056 B` baseline here was also remeasured to **7,328,856 B** (§6.1).

frot today: **7,111,056 B (6.78 MiB)**, **111 crates** *(remeasured 2026-07-20 to
7,328,856 B — see §6.1)*.

| route | pure Rust? | last release | static musl | Δ vs current transport (musl) | crates | new C/C++ | verdict |
|---|---|---|---|---|---|---|---|
| **R1 as-is** — keep `craftls` | **no** — `ring` is C+asm, `zstd-sys` is C | **2024-01-16**, sole release | yes (ships today) | 0 | 51 | yes (`ring`, `zstd-sys`) | **REJECT** — no ML-KEM, no ECH, rustls 0.22, abandoned |
| **R1-mod** — rustls 0.23 + aws-lc-rs + `h2` | **no** — `aws-lc-sys` vendors C+asm (as `ring` already did) | 2026-07-13 / 07-17 / 06-15 | **YES — built and ran** static-pie; printed `X25519MLKEM768(4588) present: true` | **−32 KiB / −15 crates** *(config (b), §6.1; supersedes the spike's +284 KiB)* | 96 total | yes (`aws-lc-sys`) | **SELECTED** (Mark, 2026-07-20), decoders owed |
| **R2** — `wreq` | **no — BoringSSL C++** | active | **NO — build fails**, no `x86_64-linux-musl-g++` | +1.29 MiB (glibc); musl n/a | **115** *(> frot's entire tree)* | yes, + cmake | **REJECT on constraints** — best fidelity, fails static musl + blocking I/O |
| **R3** — curl-impersonate | no (C) | active | not verified — no Rust crate | not measured | n/a | whole C stack + own BoringSSL | **REJECT** — heaviest possible escalation |
| **R4** — `warpsock` | no — `boring` + `tokio` | 2026-07-07 | **NO** — same C++ blocker | not verified | 84 | yes | **REJECT** — 480 downloads, 11 stars, **2 contributors**, renamed mid-flight; unacceptable for a TLS stack |

Raw stripped musl sizes (2026-07-19 spike): `cur` (frot's transport today)
4,227,800 → `r1b` (ureq + rustls 0.23/aws-lc-rs + h2 + tokio) 4,518,840, both
`static-pie, statically linked`, both **ran OK**. *(These are the superseded
spike figures; the 2026-07-20 whole-binary rebuild in §6.1 is authoritative and
lands config (b) 32 KiB **below** today.)* Projected frot total is inside the
5–15 MiB envelope with room on every config.

Tree delta (`cargo tree --edges normal`, unique name+version): the spike reported
**+1 crate net** (51 → 52 transport-subtree crates); the 2026-07-20 whole-binary
rebuild reports **−15 crates** (111 → 96) — the seam swap removes `craftls`,
`ring`, `rustls-webpki 0.102`, `brotli 3.5`, a second `brotli-decompressor`, and
`zstd`/`zstd-safe`/`zstd-sys`, and adds `aws-lc-rs`/`aws-lc-sys` plus (under
stage B) `h2` + `tokio`. *Caveat unchanged: neither figure includes the
content-encoding decoders I2 requires (§6.1 item 3), so the settled number is
(b) + decoders and has not been measured.*

### 6.3 Security maintenance — the independent argument

**`craftls` must be retired on security grounds alone, regardless of every other
decision in this document.**

| stack | last release | maintainers | CVE path to frot |
|---|---|---|---|
| **`craftls`** | **2024-01-16**, sole release ever; last commit 2024-01-19, **~2.5 yr stale**, 27 stars | effectively 1 | **BROKEN — none.** It is a fork of rustls **0.22**. A rustls CVE does not reach frot *at all*; frot would have to hand-port the fix into a dead fork. |
| `rustls` | 0.23.42, 2026-07-13, ~monthly | 7.5k stars, RustSec-wired | `cargo update` |
| `aws-lc-rs` | 1.19.0 (1.17.3 until `bl-4ba0`, 2026-11-24), ~biweekly | AWS-backed, 51 contributors | `cargo update`; AWS advisories |
| `h2` | 0.4.15, 2026-06-15 | hyperium, 98 contributors | `cargo update` |
| `wreq` | very active | **essentially one person**, over **`boring2`** — that author's *personal fork* of Cloudflare's `boring` | **two single-maintainer hops** to a vendored BoringSSL |

This is the single worst fact in the current design and the one item here that
does not depend on the corpus, the persona, or the h2 question.

**ACHIEVED (2026-07-21, `bl-abca`).** craftls is retired; the transport is stock
`rustls 0.23` + `aws-lc-rs` + `h2`/hyper, all on crates.io with the maintenance
posture above. A rustls CVE now reaches frot by `cargo update`. Crucially, this
property survives *because* Option C did **not** fork rustls to craft the
ClientHello — a frot-owned fork would have re-created the exact CVE-hand-porting
liability this section exists to remove. The price paid to keep it is the
byte-exact handshake, demoted to a declared §12 residual (§6.1).

> **Reversed 2026-12-01 (`bl-29b5`, §16.6).** frot will own a rustls fork, by
> Mark's ruling. The liability named here is real and is now a cost to be
> paid, not avoided: an upstream fix reaches frot only after a rebase.
> Measured, that rebase is 2 failing hunks of 25 across four upstream
> releases, and upstream ships about monthly. What separates this from
> craftls is not the word "fork" but the rebase being scheduled and a
> tripwire failing when it lapses (`bl-c060`). craftls had neither and was
> two years stale.

### 6.4 What R1-mod still cannot do

Stated plainly so no reader mistakes the recommendation for a match:

- **Two key shares, not three.** rustls emits the hybrid plus its "free"
  component; Firefox emits 4588, 29, **and** 23. Closing this needs a rustls
  patch. *(JA4 does not encode key-share count; a deep inspector sees it.)*
- **Pseudo-order and HEADERS PRIORITY** — see §7.
- *(Wrong since craftls was retired — corrected 2026-12-01, `bl-29b5`: stock
  rustls sends no `padding(21)`, and neither does Firefox; §16.2. The third
  key share above is a 35-line fork patch, §16.2.)*
- `padding(21)`: frot sends it where neither the 140esr nor the 153esr capture does. Padding is
  ClientHello-length-dependent and varies with SNI in real browsers too
  (frot's own extension hash differs between peet and browserleaks for this
  reason) — **not a defect**, and normalized out of the oracle (§12).

---

### 6.5 The connection pool stays rented — decided 2026-07-24 (`bl-fa12`)

**The question.** `hyper_util`'s pooled `Client` does not check an HTTP/1.1
connection back into the idle pool inline. It spawns a task
(`client/legacy/client.rs`):

```rust
if pooled.is_http2() || !pooled.is_pool_enabled() || pooled.is_ready() {
    drop(pooled);                                   // h2: checked in inline
} else {
    let on_idle = poll_fn(move |cx| pooled.poll_ready(cx)).map(|_| ());
    self.exec.execute(on_idle);                     // h1: checked in eventually
}
```

So a next same-origin request that arrives before that task is scheduled finds
an empty pool and dials a second socket. **Measured** (`bl-df88`, 16-core box,
48 spinning threads, 200 sequential same-origin pairs): 16/200 opened a second
connection; with a 5 ms gap, 0/200. No `hyper-util` knob makes check-in
synchronous — searched, it is not a config fix. The only route is to drop
`hyper_util::Client` and drive `hyper::client::conn` over a pool frot owns —
which would *also* unlock h2 SETTINGS id 1 `HEADER_TABLE_SIZE` (§11), since
`hyper::client::conn::http2::Builder` has `header_table_size` while
`hyper-util`'s `h2_builder` field is private.

**Decision: no. frot keeps `hyper_util::Client` and declares both residuals.**
The h2 half buys a fingerprint field that still will not match, and the h1 half
is behaviour a real Firefox also exhibits — so the trade is a wide correctness
surface bought with nothing.

#### The h2 half buys less than it looks like — verified against the sources

Read against `hyper-1.9.0` and `h2-0.4.15` rather than assumed:

| akamai-h2 fingerprint component | frot | Firefox ESR (140esr and 153esr, identical) | owning the pool fixes it? |
|---|---|---|---|
| SETTINGS id 1 `HEADER_TABLE_SIZE` | absent | `65536` | **yes** — `http2::Builder::header_table_size(impl Into<Option<u32>>)` |
| SETTINGS id 6 `MAX_HEADER_LIST_SIZE` | `16384` | *omitted* | **no** — hyper types it `u32` and applies it unconditionally (`proto/h2/client.rs`: `.max_header_list_size(config.max_header_list_size)`); `h2`'s own `client::Builder::max_header_list_size(u32)` can only set `Some`. Omission needs a fork of `h2`. |
| WINDOW_UPDATE increment | 12517377 | 12517377 | already matches (`bl-f312`) |
| HEADERS `PRIORITY` (weight 42) | absent | present | **no** — `h2` exposes no client PRIORITY |
| pseudo-header order | `m,s,a,p` | `m,p,a,s` | **no** — `h2`'s `frame::headers::Pseudo` is a struct whose *field order* is the wire order (`method, scheme, authority, path`) |

So owning the pool takes the akamai fingerprint from **four** mismatched
components to **three**. The hash still differs; every consumer that compares
the hash sees exactly what it saw before. That is the same trade §6.3 already
refused for the ClientHello — *a partial improvement to a hashed field that
still cannot hash equal is worth nothing*, and there the price was merely
keeping a fork alive, where here the price is a bespoke pool. The falsification
rule (§1) fires the same way it did for TLS: no route inside frot's constraints
reaches a byte-exact Firefox h2 preface, so the goal stays **coherent, not
byte-identical**, and id 1's absence stays a declared residual asserted in the
oracle (§12, `src/fetch/transport/h2_preface.rs`).

Note also what *is* coherent here. Omitting id 1 is not a lie: it means "my
HPACK decoder table is the 4096-byte default", which is true of frot's `h2`
decoder. The §5 invariant — *never advertise what you cannot speak* — is
satisfied by the omission, not violated by it. Only the *match* is missing.

#### The h1 half is inside the persona's own distribution

The re-dial is not a tell, for three independent reasons:

1. **Firefox opens up to six h1 connections per host.** That is where
   `POOL_PER_HOST = 6` comes from (`src/fetch.rs`; `concurrent.rs` calls it "the
   Firefox per-server limit"). A page load that opens one socket and then a
   second is *inside* the behaviour the persona is copying, not outside it.
   Contrast the §3.5 finding this design was filed on: N+1 connections for N
   requests, **never** reusing, is outside every browser's behaviour. An
   occasional extra socket is not the same class of fact.
2. **It cannot fire on h2, which is what the origins that fingerprint speak.**
   h2 takes the `drop(pooled)` branch above and checks in inline. Every
   defence frot actually meets — Cloudflare, Akamai, AWS WAF, DataDome — is
   ALPN-h2 (§3.8: frot negotiates h2 in the field). The residual is confined to
   legacy h1 origins, which by construction are not the ones hashing prefaces.
3. **The extra socket resumes the TLS session, exactly as Firefox's would.**
   `firefox_client_config` (`src/fetch/firefox_tls.rs`) does not override
   `ClientConfig::resumption`, and rustls 0.23's default is
   `Resumption::in_memory_sessions(256)`. One `ClientConfig` is built per
   `Transport`, i.e. per invocation, and shared by every connection, so a
   re-dial to an origin already visited in this invocation offers the ticket
   and takes the abbreviated handshake. The §3.5 worry — *"the TLS fingerprint
   is presented N+1 times per page"* — is therefore already answered on this
   path: the second presentation is a resumption, which is precisely what a
   browser does. **This is measured, not assumed** (`bl-17e7`):
   `src/fetch/transport/resumption.rs` makes one `Transport` dial the same
   throwaway-CA origin twice and asserts the origin's own
   `ServerConnection::handshake_kind()` — `Full` on the first connection,
   `Resumed` on the second. The re-dial is *forced*, not raced: the origin
   negotiates `http/1.1` by ALPN and answers `Connection: close`, so hyper
   retires the socket and the next request must dial afresh. The test goes red
   if `firefox_client_config` ever sets `Resumption::disabled()` or a
   dependency bump changes rustls's default.

It is also worth being exact about *what frot's contract observes*. The
re-dial changes the wire, never the envelope: the `--out *` payload, `needs`,
and the `http` block are byte-identical either way. So this does not fall under
the standing rule that host load must not decide frot's output (`bl-8dc0`) —
connection count is not an output.

#### What owning the pool would cost

Four behaviours `hyper_util::Client` supplies today would have to be rebuilt,
each with a live failure mode if it is rebuilt wrong:

- **ALPN-h2 connect dedup.** `Pool::connecting(&key, ver)` takes a per-key
  connecting lock and `Connecting::alpn_h2` converts it when ALPN comes back h2,
  so a six-wide wave to an h2 origin makes **one** connection. That number is
  measured (§3.8: `wiki --css` = 1) and asserted in CI
  (`run/gather/tests.rs`). A frot pool without this dedup opens six — a
  *regression on the very axis this ball is trying to improve*, and a louder
  tell than the one being fixed.
- **Liveness at checkout.** `pool.rs` drops idle entries whose `is_open()` is
  false (three separate sites) and expires on a 90 s timer. A pool that hands
  out a socket the origin has already closed turns a working fetch into an
  error — a user-visible correctness regression traded for a fingerprint
  nicety.
- **Checkout racing the dial.** `Client::connect_to` runs the pool checkout and
  the connect concurrently and takes whichever wins, cancelling the other; the
  pool holds a waiter queue for the losers.
- **Retry of canceled requests.** `retry_canceled_requests: true` re-issues a
  request that a reused connection dropped before it was ever sent — the
  ordinary keep-alive race every h1 client must handle.

Against `~/AGENTS.md`'s *build less* and *if it can't be tested, it mustn't be
built*: the coverage gate is 100% lines **and regions**, and every arm above is
a race. Reaching region coverage on "both threads missed the pool
simultaneously", "the dial failed with a waiter queued", "the idle socket died
between check-in and checkout" needs injected seams for each — mechanism added
to test mechanism added to match one SETTINGS entry that does not change a hash.
That is the definition of a compromise this repo says to push back on.

#### What frot does instead

Nothing new is built. The posture is *declare and assert*, which is what the
rest of this document does with every unreachable field:

- **h1 check-in is eventual** — a §11 residual row (added by this ball), the
  behaviour documented on `Transport::request_once`, and the invariant tests
  assert reuse as *eventual* (`session/tests.rs::same_origin_requests_reuse_a_
  pooled_connection`, `bl-df88`), never as "the second request rides the
  first's socket". A test that asserts a scheduler outcome is a flaky test, and
  it was one.
- **SETTINGS id 1 absent / id 6 present** — the existing §11 row, asserted *as
  residuals* in `src/fetch/transport/h2_preface.rs` so neither can drift
  silently. That row's claim that closing id 1 means *"dropping the pool or
  forking hyper"* was half wrong and is corrected there: dropping
  `hyper_util::Client` closes id 1; **id 6 needs a fork of `h2` either way.**
  *(Corrected 2026-11-29, `bl-b53e`, §3.23.3: `h2` sends id 6 only when
  `max_header_list_size` is called; hyper calls it. A 6-line hyper patch
  drops id 6 and sends id 1 — no `h2` fork.)*

#### The trigger that flips this decision

Recorded so "revisit later" means something checkable:

1. **Upstream makes it free.** If `hyper-util` gains synchronous h1 check-in or
   an `h2_builder` passthrough, take it — it becomes a config edit at zero
   correctness cost, and both residuals close. This is the outcome to watch for,
   not to work around.
2. **A measurement, not a story.** If a field-corpus run shows the extra h1
   socket changing an *access outcome* — the §14 standard, evidence over
   folklore — the cost calculus changes and this section is rewritten. No such
   case exists today.
3. **Subsumption.** If frot ever forks or vendors `h2` for pseudo-order and
   PRIORITY (§7 stage C), id 6 and id 1 come along for that ride and the pool
   question is decided by that larger call, not this one.

#### What this decision does not solve

- frot's akamai-h2 fingerprint still does not match Firefox's, and after this
  decision it never will without a fork. Stated, not hidden (§11, §14 item 4).
- On a saturated host frot still occasionally opens a second h1 socket. The
  claim is that this is *unremarkable*, not that it is *absent*.
- The resumption argument above rests on rustls's defaults, which a future
  dependency bump could change silently. That is exactly why it needs the pin
  test, and why it is filed rather than merely written down.

---

## 7. The h2 decision — **add it, staged**

The evidence does not settle this; the two agents disagree. Reasoning in full.

**The case against (the spike's position):** `h2`'s `Pseudo` struct is hardcoded
`m,s,a,p` and it exposes no client API for the HEADERS `PRIORITY` flag. Getting
Firefox's `m,p,a,s` and weight-42 priority needs a fork — and forking is how frot
acquired `craftls`. *Do not fork speculatively.* Adding `h2` also drags `tokio`,
reversing an explicit architectural decision.

**The case for:** ALPN h1-only is the single dominant tell. A Firefox-shaped
ClientHello that refuses h2 is a combination **no real Firefox produces**.

**Weighing them.** The tempting framing — "is a nearly-right h2 fingerprint
better than an impossible ALPN?" — is a trap, because *both* are deterministic
tells. Firefox always negotiates h2; Firefox always sends `m,p,a,s`. Neither
residual hides. Three things break the tie:

1. **The oracle is unreachable without h2.** JA4 *embeds ALPN*:
   `t13d1617**h2**_…` vs `t13d1617**h1**_…`. An h1-only frot can **never** match
   the pinned profile's JA4 — not approximately, but by construction. §12's test
   oracle would be unsatisfiable on its most-cited field.
2. **The residuals are not equally shaped.** ALPN h1-only is a *contradiction*
   between two layers of the same client — the cheapest possible check, and
   unfixable while h1-only. `m,s,a,p` is a *deviation in one field* of an
   otherwise byte-exact h2 profile (SETTINGS, WINDOW_UPDATE, stream id, priority
   weight all match), and it is fixable by a small, well-scoped upstream API.
3. **h2 buys non-fingerprint value that h1 cannot.** §3.5 measures 3 requests →
   3 connections → 3 full handshakes → **the fingerprint presented 3 times**.
   Multiplexing collapses that to one, which is both what `bl-08f6` needs for
   concurrency and what removes the "never resumes a session" anomaly. This
   benefit is real whether or not the h2 fingerprint is perfect.

**Three stages — A and B LANDED in `bl-abca` (2026-07-21):**

| stage | ships | ALPN | status |
|---|---|---|---|
| **A** | stock rustls 0.23 + aws-lc-rs (no craft layer — Option C, §6.1); PQ group first, cipher/kx order from the profile | `["http/1.1"]` | **LANDED** (commit `17fed75`). Also landed the `BrowserProfile` single-source-of-truth. The ClientHello order/set is a declared residual, not crafted. |
| **B** | `h2` over hyper wired; ALPN flipped to `["h2","http/1.1"]`; ureq dropped | `["h2","http/1.1"]` | **LANDED** (commit `337a6f0`). ALPN-selected h2 and h1 fallback both verified against local TLS servers. `m,s,a,p` and the ClientHello residuals are asserted, not hidden (§12). |
| **C** (follow-up ball) | `m,p,a,s` + HEADERS PRIORITY | unchanged | **Prefer upstreaming** a small API to `h2` (`pseudo_order`, `headers_priority`). Fork only if upstream declines, and record it here if so. *(2026-12-01, `bl-29b5`, §16.8: not part of the byte-exact ClientHello work — Firefox's ClientHello passed with frot's HTTP/2, 0 of 16. Its trigger is `bl-e5c7` still showing challenges after the switch. 2026-12-21, §3.24: it did not fire — frot is challenged no more often than the Firefox control.)* |

**The reframe that removes the flag.** Do not ask "should we offer h2?". The
profile *declares* `alpn: ["h2","http/1.1"]` (§4.1), and **I2 makes it a build
failure to declare a protocol the transport cannot speak**. Stage A satisfies I2
by intersecting the declared ALPN with implemented protocols; stage B widens the
implemented set. There is no policy decision left at the seam and no special
case — the general rule with a smaller input.

**What would overturn this call:** (a) upstream `h2` refusing the pseudo-order
API *and* a measured corpus A/B showing `m,s,a,p` scores worse than no-h2-at-all
— which would mean a wrong h2 fingerprint is more detectable than a missing one;
(b) a musl C++ cross-toolchain landing, making `wreq` viable and this entire
staging moot; (c) evidence that h2 multiplexing does **not** deliver `bl-08f6`'s
concurrency goal, removing reason 3 and leaving the decision on fingerprint
grounds alone.

---

## 8. The allowed JS surface (`bl-3972`)

**In: low-entropy, coherent, correct branding.** Facts a real Firefox ESR
reports that frot can report truthfully or plausibly, all derived from §4.

Measured stock values to adopt, and frot's current gaps:

**Every row carries its own provenance** (`bl-b128`, 2026-08-11). A fact's source
is a property *of that fact*, not of the table, and the previous whole-table
footnote is exactly why a re-pin could leave half these rows quietly describing a
Firefox nobody was running any more. `read` = taken from a running binary on the
stated line(s); `pinned` = a deliberate constant that is NOT a measurement,
because the real value is host or device entropy (these are the only two kinds,
and a row may never claim to be both).

| fact | value | provenance | frot today | action |
|---|---|---|---|---|
| `userAgent`, `appVersion`, `appName`, `appCodeName`, `product`, `productSub` | `…rv:153.0…`, `5.0 (X11)`, `Netscape`, `Mozilla`, `Gecko`, `20100101` | read — 140esr + 153esr, identical but the `rv:`/version | present, but **UA is 121** | derive from profile. `appVersion` is `bl-6491`: frot sends the whole UA where Gecko sends `5.0 (X11)` |
| `vendor` / `vendorSub` | `""` / `""` | read — both lines | `vendor` only | add `vendorSub` |
| `platform` / `oscpu` | `Linux x86_64` / `Linux x86_64` | read — both lines | `platform` only | add `oscpu` |
| `language` / `languages` | `en-US` / **`["en-US","en"]`** | read — both lines | `en-US` / **`["en-US"]`** | **fix** — derive both from `locale`, same source as `Accept-Language` |
| `doNotTrack` | **`"unspecified"`** | read — both lines | **`null`** | **fix** |
| `buildID` | **`20181001000000`** | read — both lines; Gecko's privacy-frozen constant, unchanged across them | **absent** | add — reporting the *real* BuildID would itself be a tell |
| `pdfViewerEnabled` | `true` | read — both lines | absent | add |
| `plugins.length` / `mimeTypes.length` | `5` / `2` (the Gecko PDF shims: `PDF Viewer`, `Chrome PDF Viewer`, `Chromium PDF Viewer`, `Microsoft Edge PDF Viewer`, `WebKit built-in PDF`; `application/pdf`, `text/pdf`) | read — both lines | absent | add |
| `deviceMemory`, `userAgentData` | **absent** (`in navigator` → false) | read — both lines | absent | correct — keep absent |
| `maxTouchPoints`, `cookieEnabled`, `onLine` | `0`, `true`, `true` | read — both lines | matching | keep |
| **`webdriver`** | capture shows `true` on both lines — **Marionette's distortion, not stock** | read, and *rejected* as an artefact of the harness | **`false`** | **keep `false`. Real Firefox reports `false`; frot is under no remote control. Do not copy `true` into a golden capture.** |
| `hardwareConcurrency` | `16` on the capture box | **pinned** — host entropy, so the read is discarded, not adopted | `1` | **pin `8`** — see below |
| `screen.colorDepth` / `pixelDepth` | `24` / `24` | read — both lines | matching | keep |
| screen geometry | `1366×768` on the capture box | **pinned** — a *headless* default, not a persona fact | frot's `1280×720` | keep frot's (see below; *superseded 2026-11-24, `bl-ca20`: pinned 1920×1080*) |

**`hardwareConcurrency`: pinned, not reported.** The real value is host-dependent
(this box: 16). Reporting the true host count would leak host entropy *and* make
frot's output non-deterministic across machines, which breaks VISION principle 1
(*calls are cacheable, reproducible*). Determinism decides it. But `1` is
implausible for a desktop Linux x86_64 in 2026 and contradicts the persona, so it
is not the honest choice either — pin a common desktop constant.

**Screen geometry stays frot's, not the capture's.** The 140esr capture reports
1366×768 — a *headless default*, not a persona fact. frot keeps its 1280×720
viewport constant (`layout.rs`), and `screen.*`/`window.*` derive from **it**, not
from the profile. Two viewport constants would be exactly the duplication this
design exists to prevent, and the existing `inner == outer` (no chrome) choice
stays as documented in `js.md` §7. *(Superseded 2026-11-23, `bl-9663`: the
viewport stays the one constant and `innerWidth`/`innerHeight`/`outerWidth`
report it, but `outerHeight` is now that plus `chrome_height`, a pinned 86 —
what 153.0esr reports at the persona's own window size, read on the §3.19 rig:
`--width 1280 --height 806` gives inner 1280×720, outer 1280×806, and the
toolbar is 86px at 1366×768 and 1280×720 windows alike. `inner == outer` was a
window no real browser has. The screen is untouched (still the 1280×720
viewport), so `outerHeight` 806 exceeds `screen.height`/`availHeight` 720 —
as on the reference itself, whose headless screen (1366×768) is shorter than
that window too; a coherent screen is a change to the screen pin, `bl-ca20`.)*

*(Superseded 2026-11-24, `bl-ca20`, Mark: the screen is 1920×1080, the window
stays 1280×806.)* The screen is now its own persona pin (`BrowserProfile.screen`,
`pin.rs`), no longer the viewport: no desktop maximized window is taller than
its screen, and 1920×1080 is the commonest desktop. Read on the §3.19 rig with
the headless screen set to that size (`MOZ_HEADLESS_WIDTH=1920
MOZ_HEADLESS_HEIGHT=1080`, `--width 1280 --height 806`): `screen.width/height`
1920×1080, `availWidth/availHeight` **1920×1080** (the headless rig has no
desktop, so no taskbar or panel to subtract — the rig's value, chosen as the
pin; a headful desktop would report less), `availLeft/availTop` 0, `left/top`
0, `screenX/screenY` and `screenLeft/screenTop` **0** (the window at the
screen's top-left corner), inner 1280×720, outer 1280×806,
`mozInnerScreenX/Y` 0/86, `colorDepth`/`pixelDepth` 24, DPR 1,
`orientation.type` `landscape-primary`. frot reports every one of those
except `mozInnerScreenX/Y`, which it does not publish. The viewport is
still the one layout constant (`layout.rs`); only `screen.*` reads the new
pin, and CSS media queries still see the viewport. Pinned in the
persona golden (`tests/fixtures/js/persona-navigator.html`).

**LANDED (`bl-3972`, the Phase-5 framework task).** The whole supported subset
above is built and gated. All facts flow through **one** channel —
`__frot_env_profile()` returns a JSON payload the prelude parses once — so no
identity literal lives in `env.js` (I1), and `userAgent` + `language`/`languages`
derive from the *effective* UA / `Accept-Language` (the same source as the HTTP
headers, `bl-20ec`), closing the UA-coherence gap. `appVersion` deliberately does
**not** ride the effective UA — it is `5.0 (<window system>)` off the pin, per
§4.2's 2026-08-12 correction and I5. The
surface is **Firefox-shaped, not just correct in value**: `navigator`/`screen`/
`crypto` are branded interface instances (`[object Navigator]`, `instanceof`,
`@@toStringTag`) with facts as enumerable accessors on the prototype, and every
frot web API reads `function name() { [native code] }` through one
`Function.prototype.toString` wrapper + registry (`bl-3926`). Absorbed alongside:
`screen`/`devicePixelRatio`/visibility (`bl-1cb7`, geometry from the 1280×720
layout viewport, depth/DPR from the profile), the minimal `Intl.DateTimeFormat`
`resolvedOptions()` locale/UTC surface (`bl-ac8d`), and `crypto.getRandomValues`/
`randomUUID` from OS randomness (`bl-cf3a`). The golden oracle is
`tests/fixtures/js/persona-navigator.html` (brand/prototype/descriptor/function-
source checks, not only values). The registry (`__frot_brand`/`__frot_iface`) is
the extension point the six later capability balls (canvas/WebGL/audio/indexedDB/
Worker/permissions) plug into.

**High-entropy rendering signals: in scope where they match what the server
requires; unbuilt today, so filed as gaps.** *(Superseded 2026-07-20 by Mark's
masquerade ruling — the previous line read "Out, permanently: fabricated
high-entropy rendering … `getContext()` continues to return `null`"; it is
amended, not deleted.)* Canvas, WebGL, audio, font metrics, and media-device
enumeration are the surfaces fingerprinters read, and Mark's ruling is that
**masquerading a capability to match what the server requires is in scope**.
frot cannot *render* today, so `getContext()` still returns `null` — but that is
now a **filed gap** (`bl-bd4e` capability-gap measurement, plus its follow-ups),
not a permanent non-goal. The bar these must clear is coherence: a masqueraded
value must be a **coherent, profile-derived simulation** (a canvas hash that
varies across pages that should differ, a GPU string that fits the persona), not
noise — an *incoherent* fabricated value is a **louder** tell than absence (§10).
See §10 for the scope; the VISION principle-5 question this once raised is
**resolved** (Mark, 2026-07-20 — no conflict; §10).

---

## 9. Cookies and clocks

**Cookies (`bl-6dad`) — LANDED.** One per-invocation jar
(`src/fetch/cookie.rs`, `CookieJar`), born empty, owned by the `FetchSession` and
discarded at exit — the single authority for `Set-Cookie` (redirects, the final
document, subresources), the applicable `Cookie` header on later requests, and
`document.cookie` (previously an isolated in-memory string in `env.js`). This is
**state within a call**, which VISION principle 1 explicitly permits (*"State
within a call — redirects, JS event loop, etc. — is fine; nothing persists across
calls"*). It is not a session model: nothing is written to disk, nothing survives
the process, and there is no `--cookie-jar` flag. The coherence win is realised: a
server that sets a cookie on the document GET now sees it returned on subresource
fetches, and a JS `document.cookie` write feeds a later same-origin GET.

*As-built specifics:*

- **The jar threads explicitly, no globals.** `FetchSession` holds
  `Arc<Mutex<CookieJar>>`; `dispatch` reads/writes it per hop; the JS layer reaches
  the *same* jar through `FetchSession::cookie_jar()` → the `Host` → the
  `__frot_cookie_get`/`set` syscalls (`src/js/syscall/cookie.rs`). One authority,
  race-safe under the mutex across the concurrent gather threads.
- **The `Cookie` header** is computed by `CookieJar::header_for` and threaded into
  `request::derive_headers` as its `cookie: Option<&str>` argument, placed after
  `Referer` and before `Upgrade-Insecure-Requests` (Firefox's position). It
  honours Domain, Path, Secure (https only), Expires/Max-Age, and SameSite against
  a site context derived once per hop: a **navigation** is a top-level context
  (Lax/Strict ride; a first hop is same-site with itself); a **fetch/XHR** is
  same-origin only; **style/script/module** subresources are credentialed
  cross-origin but SameSite still gates a third-party context to `SameSite=None`.
  The registrable-domain "same-site" test reuses `request::registrable` (one
  definition), and Expires reuses `profile::CivilDate::days_since_epoch` (one
  civil→epoch algorithm).
- **Caller `-H Cookie` policy, decided once:** the jar supplies the default
  `Cookie` line; `request::apply_caller` layers the caller's `-H Cookie` *last* as
  a same-origin value override, replacing that one line in place — never a
  duplicate, never sent cross-origin, never stored in the jar.
- **`document.cookie`:** `CookieJar::document_cookie` at the final document URL
  omits HttpOnly and non-applicable cookies; `CookieJar::write_script` parses
  browser-allowed attributes but can never mint an HttpOnly cookie — so **HttpOnly
  never enters JS**, while the wire still carries it.
- **No new dependency.** A focused hand-rolled RFC 6265 parser (Path, Domain,
  Secure, HttpOnly, Max-Age, Expires, SameSite) replaced the option of a `cookie`
  crate — smaller, coverage-friendly, and it needs none of the crate's transitive
  tree. Declared residuals: the relaxed RFC 6265 §5.1.1 date tokenizer and
  2-digit-year mapping (an unparseable `Expires` degrades to a session cookie, as
  browsers do); schemeful-same-site and the `SameSite=None`-requires-`Secure`
  storage rule are not enforced.
- **Challenge cookies are not replayed:** `dispatch` may `store` a `Set-Cookie` received with
  a declared challenge, but `run.rs` still exits at the `needs:["human"]` verdict
  before parse/JS/subfetch, and the session (hence the jar) then drops. frot never
  retries, so a challenge cookie is never replayed.
  > **Superseded 2026-11-17 (`bl-15ff`, `challenge.md` §4).** Under `--js` a
  > declared challenge's script now runs, and if it changes the request frot
  > would send, the caller's URL is re-issued once **with** the jar's cookies —
  > that is the round trip. What still holds: a cookie the challenge *response*
  > set, with no script changing anything, earns no second request; nothing is
  > re-sent unchanged; and the jar still dies with the invocation.

**Clocks (`bl-e707`, LANDED).** Clocks derive from the profile plus the existing
virtual clock (`js.md` §5), not from a second source. The two facts that ball
settled: **timer-precision clamping** — `performance.now()`/`Date.now()` are
floored to `BrowserProfile::timer_precision_us` (1 ms, Firefox's default
`privacy.reduceTimerPrecision`; an unclamped sub-millisecond timer is itself a
tell), the one literal the observable clock reads, never a second hardcode; and
**timezone/locale**, where the capture showed host-dependent values
(`America/Los_Angeles`, offset 420) — locale is pinned to the profile and
timezone to `UTC` (the persona payload, §9), on the same determinism argument as
`hardwareConcurrency`, "a UTC browser is unusual" accepted as a declared residual
(§11) because non-deterministic output is the worse failure. The observable clock
is now one injectable monotonic source (real elapsed + a virtual timer offset)
feeding `timeOrigin`/`performance.now`/`Date.now` coherently from one origin —
the same clock the §5/§6 deadline bounds the run with (`js.md` §5).

---

## 10. Identity scope

The line is drawn on a principle, not a list:

> **Matching what the server requires is in scope, including by masquerading a
> capability frot does not physically have. A signal frot cannot yet interpret
> or produce is a *filed gap*, not a permanent non-goal.**

**In scope:**

- Deriving TLS, ALPN, HTTP version, headers, cookies, `navigator`, and clocks
  from one profile, mutually consistent.
- Genuinely negotiating everything advertised (I2).
- Low-entropy coherent facts and correct Gecko branding (§8).
- **Masquerading a capability to match what the server requires** — including the
  high-entropy rendering surfaces (canvas/WebGL/audio/font metrics/media-device).
  The bar is **coherence, not abstinence**: a masqueraded value must be a
  coherent, profile-derived *simulation*, because an
  *incoherent* fabricated value (a GPU string that contradicts the persona, a
  canvas hash that never varies across pages that should differ) is a **louder**
  tell than absence. "Masquerade" therefore means a deterministic, profile-derived
  simulation, never noise. *(This coherence bar is an engineering/detectability
  requirement, not an honesty one — VISION principle 5 is separately resolved as
  not conflicting, see the box below.)*

**Filed gaps — in scope, not yet built** (cross-referenced to the tasks filed
alongside this one):

- Every rendering/interpretation signal frot cannot yet produce or read is a
  **backlog item**, per Mark's ruling: canvas/WebGL/audio/font-metric/media-device
  simulation is owned by **`bl-bd4e`** (capability-gap measurement) and its filed
  follow-ups. `getContext()` returns `null` **today** because the simulation is
  unbuilt.

> ### ✔ RESOLVED — VISION principle 5 does not conflict (Mark, 2026-07-20)
>
> VISION principle 5 is *"Honest capability signals … Never silently produce a
> degraded result that looks complete."* The question raised here — is a
> fabricated canvas hash a dishonest *impression*? — was **put to Mark and
> answered: no conflict.** Verbatim: *"principle 5: no, it doesn't [conflict]. be
> honest to the user about what happened. How that got done is fine. Private
> browser windows do the same thing all the time; so long as you're safe on the
> wire, it's up to the client (frot in this case) what you do with what you're
> delivered."*
>
> **The resolution — two audiences, two contracts, one process:**
> - Principle 5 governs the **delivered impression** to the caller/user — honesty
>   about *what happened* (the `--out *` payload, `needs`, the `http` block). It
>   does **not** constrain the **wire persona** frot presents to obtain that
>   impression.
> - A masqueraded wire identity is a legitimate client-side choice, analogous to a
>   private browsing window, provided frot is *safe on the wire*. It does not make
>   the delivered result dishonest.
> - Therefore **no exception clause is added to principle 5** — VISION.md carries
>   only a short dated clarifying note (2026-07-20) saying principle 5 is about the
>   delivered impression, not the wire persona.
> - **The coherence constraint stands — but as engineering, not honesty.** A
>   masqueraded value must be a **deterministic, profile-derived function** (never
>   random/incoherent), because an incoherent fabricated value is a *louder* tell
>   than absence. That is a detectability requirement, independent of principle 5.

**The honest-outcome half is unchanged.** If a page defeats the shim, the outcome
is an honest `needs:["js"]`, `needs:["human"]`, or `error.kind: http.<code>` —
never a degraded result that looks complete.

> **Extended 2026-11-17 (`bl-15ff`, `challenge.md` as built; signed off by Mark
> 2026-11-17, "build the round trips").** Scope now also includes **answering a
> declared challenge the way an unattended browser does**: running the page's
> own challenge script and re-issuing the navigation once if that script changed
> the request. The line it does not cross is origination — frot synthesizes no
> submission, click or input, and only a page script can issue the one non-GET
> request frot can send (a text-bodied POST, ≤ 64 KiB). CAPTCHAs and every
> interactive gate stay out. Whatever happened is reported: the envelope's
> `challenge` block. The first live measurement is a null (§3.18).

---

## 11. Residuals — stated, not papered over

Permanently out of reach, by design or by constraint:

| residual | status |
|---|---|
| **IP / ASN reputation** | Out of scope entirely. Likely dominates real outcomes (§14). |
| **TCP/IP OS fingerprint** (TTL, window size, options) | Host kernel's, not frot's. Coherent by accident on Linux; **incoherent on any non-Linux host**, since the profile claims `X11; Linux x86_64`. Unfixable without raw sockets. |
| **Required POST telemetry** | Not supported — the navigation is GET-only (the frottage rule). Sites that gate on a beacon POST cannot be served. `sendBeacon` returns `false` (a legal denial). *(2026-11-17, `bl-15ff`: a page script's own `fetch`/XHR **POST** with a text body is now sent — `challenge.md` §3. The navigation is still GET-only and `sendBeacon` still returns `false`.)* |
| **Proof-of-work challenges** | Not performed — frot computes no token of its own; `docs/design/challenge.md` is the proposed path (running the page's own challenge script). *(2026-11-17, `bl-15ff`: built. The page's own script is run under the unchanged `EXEC_CPU_MS`/`NET_BUDGET_MS`; a proof-of-work that outruns them is an honest stop. Measured on Amazon the script cannot finish for want of `crypto.subtle` — §3.18.)* *(2026-11-17, `bl-6eb9`: with `crypto.subtle` and `FormData` built, Amazon's AWS WAF challenge is passed live — §3.18, `challenge.md` §11.4.)* |
| **Behavioural challenges** (mouse paths, dwell time, scroll) | Not met — frot dispatches only the `DOMContentLoaded`/`load` lifecycle pair and synthesizes no input. |
| **High-entropy rendering** (canvas/WebGL/audio/font metrics) | **In scope since 2026-07-20.** In scope as a coherent masquerade. **Canvas 2D (`bl-05e6`), WebGL (`bl-f624`), and Web Audio (`bl-8733`) are now BUILT (LANDED)** — see their own rows below. Only font metrics remain an **unbuilt filed gap** — `bl-bd4e` and follow-ups (§10). Not a permanent residual. |
| **Font metrics via `offsetWidth` measurement loops** | The `document.fonts` / FontFaceSet API is a filed gap (a follow-up of `bl-bd4e`), but the **`offsetWidth`-based glyph-width channel is a residual**: frot's layout is a structural approximation (`layout.md` §6), so per-glyph text widths cannot be reproduced faithfully, and a *wrong* width is a louder tell than a missing font (§10's coherence bar). It is also unobservable to the `bl-bd4e` instrument (indistinguishable from ordinary layout reads), so no page can be cited as probing it — it is out by the no-folklore rule, not measured in. |
| **`crypto.getRandomValues` / `randomUUID`** | **Provided (`bl-3972`/`bl-cf3a`, LANDED)** — real OS randomness, not a fake, with the browser argument/quota/error contract. |
| **Worker / SharedWorker message delivery** | **Constructors provided (`bl-342a`, LANDED)** — `typeof Worker === 'function'`, `new Worker(url)` returns a Firefox-shaped, branded-native instance (`postMessage`/`terminate`/`onmessage`, `[object Worker]`, inheriting the one `EventTarget` interface — `Worker.prototype`'s own-property list matches Firefox's measured six exactly, `bl-6438`/§3.14); `SharedWorker` likewise, with a `MessagePort` `port`. Presence is the coherence requirement (§10). **The residual is delivery:** frot spawns no thread (js.md §11), so a constructed worker never delivers a message — `postMessage` is an honest no-op, `onmessage` never fires. Deterministic, fixed, no syscall. Actual worker-code *execution* is out of scope (js.md §11). |
| **IndexedDB open completion / persistence** | **Factory + zoo provided (`bl-8dde`, LANDED)** — `'indexedDB' in window`, `indexedDB instanceof IDBFactory`, `indexedDB.open` branded native; the `IDB*` interface zoo is Firefox-shaped (`[object …]` tags, "Illegal constructor" throws), `IDBVersionChangeEvent` is a constructable `Event` subtype, and `IDBKeyRange` is fully REAL (`bl-6438`/§3.14: a key range is a pure value object, so its statics and `includes` need no store). Presence is the coherence requirement (§10). **The residual is completion:** frot has no backing store (stateless, §7 / VISION §1), so `open()`/`deleteDatabase()` return a real, permanently-`pending` `IDBOpenDBRequest` whose `onsuccess`/`onupgradeneeded`/`onerror` never fire — synchronously byte-identical to a real request (result/error throw `InvalidStateError` while pending), only never completing. This silence is **less** detectable than firing an error, because a real fresh `open()` succeeds, so an error callback would contradict the persona. `databases()` honestly resolves to `[]`; `cmp()` is a real key comparison. Deterministic, fixed, no syscall. |
| **Observer deliveries beyond the seam** | **MutationObserver GENUINE, IO/RO initial-delivery genuine (`bl-07ab`, LANDED; the full argument is js.md §7)** — `MutationObserver` is a real implementation over the five mutation syscalls (childList/attributes/characterData records with oldValue, subtree by parent-chain walk, microtask delivery): not a masquerade, no residual beyond record *granularity* (`innerHTML`/`textContent` replacement emits per-node records where a browser coalesces one "replace all" record — the same mutations, finer sliced). `IntersectionObserver`/`ResizeObserver` deliver a genuine INITIAL batch computed from the real §8 geometry at scroll 0 — presence-but-never-firing was REJECTED for these two, because a real browser always delivers an initial batch, so the costume that defends Worker/indexedDB (silence a real fresh browser also shows) fails here, and a dead-but-present IO makes lazy-load libraries wait forever where absence made them load eagerly. **The residual is post-initial deliveries:** later DOM-mutation-driven geometry changes produce no further IO/RO entries. A real browser's own post-initial deliveries are driven by scroll/resize/animation, none of which frot ever produces (js.md §11), so the gap is exactly the mutation-driven slice; closing it would re-diff layout per observed target per generation — real §5 CPU cost for a trigger frot structurally never fires. Deterministic, no new syscall. |
| **Permissions grant / Notification prompt** | **Surface provided (`bl-1548`, LANDED)** — `navigator.permissions` is a branded `Permissions` instance whose `query({name})` returns a `Promise<PermissionStatus>` (branded, `[object PermissionStatus]`, `state`/`name`/`onchange`, EventTarget); an unrecognised name rejects with the Firefox-coherent `TypeError` (the `PermissionName` enum — geolocation, notifications, push, persistent-storage, midi, storage-access, screen-wake-lock, camera, microphone — re-verified against 153esr in `bl-1ab7`, not read from 140esr's WebIDL). `window.Notification` is a branded, constructable interface with static `permission`/`maxActions`/`requestPermission`. Presence is the coherence requirement (§10). **The residual is the grant:** frot raises no prompt and shows no notification, so — on a FRESH profile, deterministic, never random — every `query()` resolves the state a real Firefox resolves on a fresh profile — **measured 2026-08-11 (`bl-1ab7`, §3.12): `'prompt'` for the eight names a user must consent to, and `'granted'` for `screen-wake-lock`, which needs no consent** (the earlier "'prompt' across the board" was a belief, not a reading) — `Notification.permission` is `'default'`, and `requestPermission()` resolves an honest `'default'` (no grant); a constructed `Notification` fires no event, `onchange`/`onclick` never fire. This is exactly what a real, un-prompted page sees, so it is *coherent, not a wrong value* — asking for a grant frot cannot make would be the louder tell. Deterministic, fixed, no syscall. |
| **Canvas 2D pixel realism** | **Context + hash provided (`bl-05e6`, LANDED)** — `getContext('2d')` returns a branded, Firefox-shaped `CanvasRenderingContext2D`; the drawing API (`fillRect`/`fillText`/`arc`/`measureText`/…) is present and branded native, and the property/attribute surface was READ off the binary in `bl-d22f` (§3.13): `getContextAttributes()` answers `{alpha, colorSpace, desynchronized, willReadFrequently}`, the text-shaping five (`letterSpacing`/`wordSpacing`/`fontKerning`/`fontStretch`/`textRendering`) carry their measured defaults, `imageSmoothingQuality` is ABSENT because Gecko does not implement it, and `measureText()` returns all TWELVE `TextMetrics` fields as prototype accessors in Firefox's order; `toDataURL()` returns a well-formed, decodable `image/png` data URL and `getImageData()` a right-sized `ImageData`. Both are a DETERMINISTIC function of (the fixed profile `canvas_seed` + the exact draw sequence + dimensions): the SAME draws hash identically on every invocation (asserted across two runs in `persona_gold`), DIFFERENT draws diverge, and the hash is never random per call — which is precisely the tell a randomising privacy tool shows. Presence + determinism are the coherence requirement (§10). **The residual is pixel and metric realism:** the bitmap AND the twelve `TextMetrics` magnitudes are digest expansions (an xorshift PRNG / digest slices, seeded by the draw or font+string digest), not a glyph raster, so it is stable and content-varying (the fingerprint properties that matter) but would not survive a pixel-level comparison against a reference Firefox render — and no such reference exists for an arbitrary draw sequence, while determinism defeats the louder randomised-canvas tell. `toDataURL` encodes only PNG (Firefox's default); a `jpeg`/`webp` request returns a coherent PNG (a minor residual). WebGL is a separate ball (`bl-f624`) — `getContext('webgl')` stays null. Deterministic, profile-seeded, **no syscall** (determinism forbids host entropy). |
| **WebGL rendering realism** | **Context + fingerprint provided (`bl-f624`, LANDED)** — `getContext('webgl')`/`'webgl2'`/`'experimental-webgl'` return branded, Firefox-shaped `WebGLRenderingContext`/`WebGL2RenderingContext` (both published as interfaces; `[object …]` tags; "Illegal constructor" throws). `getParameter(VENDOR)` is Firefox's masked `"Mozilla"`; the RENDERER is **not** masked to `"Mozilla"` — **corrected 2026-08-11 (`bl-b128`, §3.11) against the running binary**, Gecko generalizes it to a bucketed class string and reports the SAME string in `getParameter(RENDERER)` and in `WEBGL_debug_renderer_info`'s `UNMASKED_RENDERER_WEBGL`. The persona's is the **coherent, deterministic, Linux-plausible SOFTWARE** one: `UNMASKED_VENDOR_WEBGL` = `"Mesa"`, renderer = `"llvmpipe, or similar"` in both slots — no driver or LLVM version reaches content at all, so the old `"llvmpipe (LLVM 19.1.7, 256 bits)"` was a string no Firefox emits. llvmpipe is chosen deliberately (Mark's ruling, 2026-07-20): it is common for real headless Linux Firefox and NEVER over-claims specific hardware — an NVIDIA/Intel string on this persona, or a value that varied per invocation, would be a LOUDER tell than absence. `VERSION`/`SHADING_LANGUAGE_VERSION` are Firefox's clean `"WebGL 1.0"`/`"WebGL 2.0"` + `"WebGL GLSL ES 1.0"`/`"3.00"`; the `MAX_*` limits, `getSupportedExtensions()`, and `getShaderPrecisionFormat` (all float qualifiers highp `{127,127,23}` — the desktop-GL signature) are ONE real llvmpipe build's set, **read from the binary** rather than reconstructed from docs (`bl-b128`): anisotropy present, and **ASTC present too** — the earlier "ASTC absent ⇔ software, not mobile" was a belief the measurement refuted. Every value is a deterministic function of the pinned profile — the SSOT const `src/fetch/webgl.rs`, delivered via the one `__frot_env_profile` channel `canvas_seed` uses, so `webgl.js` holds no identity literal (I1). `readPixels()`/`toDataURL()` are a deterministic, `canvas_seed`-derived digest expansion (shared with canvas via `webglpix.js`): the SAME draw sequence hashes identically on every invocation (asserted across two runs in `persona_gold`), a DIFFERENT one diverges, never random per call. Unknown enums return `null`, unsupported extensions `null` (Firefox's answers); a canvas binds ONE context type for life, so a cross-type `getContext` is `null`. **The residual is pixel realism:** frot runs no GL, so the pixels are a digest expansion, not a real llvmpipe raster — stable and content-varying (the fingerprint properties that matter) but not byte-equal to a reference render, for which no oracle exists for an arbitrary scene; determinism defeats the louder randomised tell. Deterministic, profile-seeded, **no syscall** (determinism forbids host entropy). |
| **Web Audio rendering realism** | **Context + fingerprint provided (`bl-8733`, LANDED)** — `AudioContext`/`OfflineAudioContext` are branded, constructable, Firefox-shaped (`[object …]` tags; `BaseAudioContext` is abstract — "Illegal constructor"); no `webkitAudioContext` alias (Firefox has none — an alias would be the tell). The node zoo (`OscillatorNode`/`DynamicsCompressorNode`/`GainNode`/`AnalyserNode`/`BiquadFilterNode`/`AudioBufferSourceNode`/`AudioDestinationNode`), `AudioParam`, and `AudioBuffer` are present and branded native; `create*` factories and `connect`/`disconnect` build a real graph. `destination.maxChannelCount` is `2` (measured, both ESR lines). `sampleRate` `44100` is **pinned, not measured** — the real rate follows the output device (48000 on the capture box), host entropy like `hardwareConcurrency` (§8). `baseLatency`/`outputLatency` stay DERIVED from the rate so it is their single source, and their numerators were **corrected 2026-08-11 (`bl-b128`, §3.11)**: `baseLatency` is `0` because a real Linux Firefox reports `0` with audio flowing (measured, both lines, four runs — the old `128` frames was a plausible-looking number no Firefox emits), and `outputLatency` is `1536` frames (34.8 ms), pinned inside the 33.6–43.3 ms band actually measured, since the real value moves run to run. The fingerprint — `OfflineAudioContext.startRendering()`'s rendered `AudioBuffer` float samples — is a DETERMINISTIC function of (the fixed profile `audio_seed` + the exact graph digest: every node create, param write, `connect`/`disconnect`, `start`/`stop` folded in order via FNV, exactly the canvas/WebGL digest model): the SAME graph hashes identically on every invocation (asserted across two runs in `persona_gold`), a DIFFERENT graph (e.g. a different oscillator frequency) diverges, never random per call — precisely the tell a randomising privacy tool shows. Samples sit in the plausible `[-1, 1]` range; a constructed (un-rendered) `AudioBuffer` is silent zeros, like a real one. The render digest is frozen at `startRendering()` so it is stable even if the graph is mutated afterward. Every value derives from the pinned profile — the SSOT const `src/fetch/audio.rs`, delivered via the one `__frot_env_profile` channel `canvas_seed`/`webgl` use, so `audio.js` holds no identity literal (I1). **The residual is waveform realism:** frot runs no audio DSP, so the samples are a digest expansion, not a real Gecko oscillator→compressor render — stable and graph-varying (the fingerprint properties that matter) but not sample-equal to a reference Firefox render, for which no oracle exists for an arbitrary graph; determinism defeats the louder randomised tell. Generic `AudioParam` min/max, realtime `currentTime` `0`, and no-op `AnalyserNode` data methods are minor accepted residuals. *(2026-11-24, `bl-bd3d`, measured on 153.0esr: `BaseAudioContext` and `AudioNode` inherit `EventTarget`, so `complete`/`statechange` listeners hear a context; `resume` is `BaseAudioContext`'s and `OfflineAudioContext` has no `suspend`; `startRendering` settles its promise first and fires `complete` as a task after it — listener then handler in registration order. Pinned in `src/js/tests/audioctx/`.)* Deterministic, profile-seeded, **no syscall** (determinism forbids host entropy). |
| **`crypto.subtle` (WebCrypto)** | **Built 2026-11-17 (`bl-0647`; decided in `bl-b0f8`) as a real implementation, not a costume — §3.19; the secret-key half completed 2026-11-20 (`bl-db8f`).** Why real: a page *awaits and consumes* the result (Amazon's challenge encrypts with it, §3.18), so presence-without-function — the Worker/IndexedDB pattern — would hang or poison the page; and Mark's §10 ruling puts a capability a server requires in scope. Real, and matching 153.0esr on 444 captured calls: SHA digests, HMAC, AES-CBC/CTR/GCM/KW, PBKDF2, HKDF, `wrapKey`/`unwrapKey`. The elliptic-curve half followed 2026-11-23 (`bl-0cae`, §3.19 "The public-key half"): ECDSA and ECDH over P-256/384/521, Ed25519, X25519, `spki`/`pkcs8`, `CryptoKeyPair`, matching 153.0esr on 331 more captured calls. RSA followed 2026-11-24 (`bl-2763`, §3.19 "The RSA half"): RSASSA-PKCS1-v1_5, RSA-PSS and RSA-OAEP on 2048–8192-bit keys, matching 153.0esr on 160 of 174 captured calls (155 until `bl-4ba0` lifted the PSS salt rows, 2026-11-24). **The residual is the other 14**, which Firefox performs and frot rejects with `NotSupportedError: Operation is not supported` (never a wrong value): keys outside 2048–8192 bits or malformed public keys, generating with another size or exponent, SHA-1 signatures, PSS with SHA-1. A page that feature-tests by *calling* one of those sees a Firefox that lacks it — a tell, accepted. **One frot-only bound:** PBKDF2 past 2 000 000 iterations × output blocks is refused `OperationError` (the provider cannot be interrupted by the CPU budget); a browser would compute it. The GCM tag check and GHASH are not constant-time. The shape (twelve methods, `CryptoKey`, `[SecureContext]`) and the error table are `read`. |
| **`FormData`** | Built 2026-11-17 (`bl-6eb9`, §3.20) because a measured challenge POSTs one. Residual: `new FormData(<form>)` throws a `frot:` `TypeError` — frot reads no form's controls, since it originates no submission (`challenge.md` §2) and an empty entry list would be a wrong answer; a `FormData` holding a `File` cannot be POSTed (the request path is text-only); `entries()`/`keys()`/`values()` are array iterators, not `FormData Iterator`s. |
| **`TextDecoder` legacy encodings** | `TextEncoder`/`TextDecoder` are built for UTF-8 (`bl-53b7`, §3.20). Firefox's `TextDecoder` also decodes some forty legacy encodings (`windows-1252`, `utf-16le`, `shift_jis`, …); frot's refuses every non-UTF-8 label with the `RangeError` Firefox gives an unknown one — a refusal, never mis-decoded text. A page that decodes a legacy encoding in script sees a Firefox that cannot. `encoding_rs` (Gecko's own decoder) is already linked, so closing this is a syscall, not a crate. |
| **`requestIdleCallback` `timeout`** | Built on the virtual clock (`bl-b584`, §3.20): an idle callback runs once every timer due at that instant has run. The idle period therefore always arrives, so `didTimeout` is always `false` and a `timeout` option is accepted and unused — where a busy real page can report `true`. A coherent value a real Firefox also produces, not a fabricated one. |
| **`FileReader`** | Built 2026-11-20 (`bl-8c46`, §3.20) over `Blob`, with `ProgressEvent`. Residual: `readAsText` decodes **UTF-8 only** — a legacy `encoding` argument, a `charset` in the blob's type or a UTF-16 byte-order mark is ignored, where Firefox honours each (the same gap as the `TextDecoder` row); `error` never fires (an in-memory read cannot fail); no `File`. |
| **`Image` / `<img>` loading** | `Image` and `HTMLImageElement` exist (`bl-1404`, §3.20). **No image is fetched** (so no beacon is sent). Since `bl-91a4` (2026-11-22) every `<img>` behaves as in a Firefox with images blocked — `error` on a task, `complete`, size 0 — except a whole `data:` image frot can size (PNG, GIF, JPEG, WebP, BMP, ICO, simple SVG), which loads with its real size (`js.md` §7 "Images"). Residuals: an unsized `data:` image (anything but those and, since `bl-49f1`, AVIF) fails where Firefox loads it; a whole-but-corrupt one loads where Firefox fails it; no EXIF orientation; `loading=lazy` images fail instead of never being requested. **Since `bl-49f1` (2026-11-24), `--images` (requires `--js`) sends the GET** — beacons included — with Firefox's image request headers, sizes the response (AVIF too) and defers `loading=lazy` by Firefox's 600 px margin; its own residuals (no resource-timing entry) are listed in `js.md` §7 "Images". Since `bl-0e4a` (2026-11-24) the URL is the `<picture>`/`srcset`/`sizes` candidate Firefox picks at DPR 1, and `currentSrc` names it (`srcset` was ignored before). |
| **DOM interface members** | The node interfaces are real and linked as on the binary (`bl-78cb`, §3.21): `EventTarget ← Node ← Element ← HTMLElement ← HTML<Tag>Element` (all 71), `Node ← CharacterData ← Text`/`Comment`, `Node ← DocumentType`; a node has one wrapper. Residual: each prototype holds the **subset** frot implements (27 of `Element.prototype`'s 144, 117 of `HTMLElement.prototype`'s 138 as of `bl-ee63`, `hidden` among them; most `HTML<Tag>Element` prototypes hold only `constructor`), always in the binary's order and on the binary's interface. Elements have no namespace: every SVG element is `SVGElement` (no `SVGSVGElement`/`SVGGraphicsElement`), every MathML one `MathMLElement`, which has no members (js.md §22.3). A call on the wrong receiver or with a non-node argument throws the engine's error, not WebIDL's. `input.type` reflects the attribute (`''` when absent, where the binary answers `text`); a doctype's `cloneNode()` is an empty text node (`bl-ad2d`). `document` is the document node's wrapper and owns `location` alone (`bl-9f79`), with 29 of `Document.prototype`'s 232 members; `document.cloneNode()`, `document.implementation` and `createHTMLDocument()` are the binary's objects since `bl-f7f0` (js.md §17). |
| **`PerformanceObserver` delivers `resource` only** | Built 2026-11-22 (`bl-b129`, §3.20). Genuine for `resource` (the subfetches frot measures). Residual: `navigation` is never delivered and `performance.getEntriesByType('navigation')` is empty, where a real Firefox always has one entry — frot does not measure the document fetch and will not invent its phases; `paint` and `largest-contentful-paint` never come (nothing is painted); ~~`mark`/`measure` never come (`performance.mark`/`measure` are absent)~~ — delivered since `bl-95e5` (§3.20, "User Timing"); ~~entries are plain objects, not `PerformanceResourceTiming`, and carry no `initiatorType`~~ — real instances with `initiatorType` since `bl-c378` (js.md §5 "Resource timing"); their DNS/connection/TLS phases, sizes and `nextHopProtocol` are the withheld-details `0`/`''`. |
| **`Blob` / blob: URLs** | `Blob`, `URL.createObjectURL` and `revokeObjectURL` are real (`bl-78c5`, §3.20). Residual: ~~no `Blob.prototype.stream`~~ (built, `bl-96f7`, js.md §16); a blob: URL cannot be loaded — `fetch`/XHR of one is a network error where Firefox answers 200, and a Blob-URL `Worker` never runs (the Worker row above); no `File`; a `FormData` holding a `Blob` cannot be POSTed. Each is a refusal or an absence, never a wrong value. |
| **`Intl` beyond `DateTimeFormat.resolvedOptions()`** | Residual. quickjs-ng ships without `Intl`; frot provides the low-entropy locale/timezone subset a page reads (`DateTimeFormat` + `resolvedOptions`, `timeZone` pinned UTC). `NumberFormat`/`Collator`/`RelativeTimeFormat`/real locale-aware formatting are unbuilt — a filed gap, not a permanent non-goal. |
| **Engine error messages** | Residual (measured 2026-11-23, `bl-3d15`). An error the *engine* raises carries quickjs-ng's wording, not SpiderMonkey's: `Promise()`, `Map()`, `Set()`, the typed arrays, `ArrayBuffer`, `DataView`, `Proxy`, `WeakMap`/`WeakSet` without `new` throw `must be called with new` (`WeakRef`, `FinalizationRegistry`, `Iterator`: `constructor requires 'new'`), where 153.0esr says `calling a builtin Promise constructor without new is forbidden` (`…typed array constructor…` for the eleven typed arrays); `new Symbol()` is `not a constructor` (Firefox: `Symbol is not a constructor`), and so on through `not a function`, `cannot read property …`. Not patched one message at a time: the only hook is a `Proxy` over each intrinsic, and for `Promise` that is measured to be wrong — `Promise.prototype.constructor` must then be the proxy, so `await` of a native promise no longer passes the intrinsic-constructor check and resolves two microtasks later (`await p` vs `p.then` chain: `abcd` → `bcad`). The class closes only in the engine. (Prelude-raised errors — DOM, WebIDL, WebCrypto — are frot's and match the binary.) |
| **`__frot_*` syscall names enumerable on `globalThis`** | Residual. `Function.prototype.toString` no longer leaks their source or the name (`bl-3926` branding), but the syscall **names** are still enumerable globals (`Object.getOwnPropertyNames(window)`). Making them non-enumerable touches every `bind!` site and is tracked as a separate concern. |
| **FFDHE2048/3072, 7 CBC/RSA cipher suites, 2 SHA-1 signature schemes, delegated credentials** | **Advertised only** (I2 as amended, §16.5): on the wire because Firefox sends them, with nothing behind them. A server that chooses one ends the fetch with `fetch.tls` and a message naming it. None of the 100 surveyed sites does (§16.7). *The three rows that stood here until 2026-12-21 — three key shares, extension order/set, cipher list breadth — closed with the fork (`bl-b225`): frot's hello equals Firefox's byte for byte.* |
| **`m,p,a,s` pseudo-order + HEADERS PRIORITY + first stream id** | Deferred to stage C (§7); the `h2` crate hardcodes `m,s,a,p`, exposes no client PRIORITY, and opens client streams at 1 where the persona's first request rides stream 3. **Asserted since `bl-7523` (2026-08-12)** in `src/fetch/transport/h2_request.rs`, off a real HEADERS frame: order `m,s,a,p` decoded from the HPACK block, `PRIORITY` flag clear (persona weight 42 named), stream 1 (persona `h2_initial_stream_id` 3 named). Before that ball, none of the three was asserted anywhere — §12 claimed all three, and the only mention of `pseudo_order`/`priority_weight` outside the const compared the const to its own literal. |
| **h2 SETTINGS id 1 `HEADER_TABLE_SIZE` absent; id 6 `MAX_HEADER_LIST_SIZE` present** | Blocked by `hyper-util` (`bl-f312`, 2026-07-22). frot sends `2:0; 4:131072; 5:16384; 6:16384`; Firefox ESR sends `1:65536; 2:0; 4:131072; 5:16384` (measured identical on 140esr and 153esr). ids 4 and 5 are enforced from the profile and the connection WINDOW_UPDATE increment now matches Firefox exactly (12517377). The two that do not: `hyper`'s conn builder has `header_table_size`, but `hyper-util`'s **pooled** `Client` builder — the one giving frot h2 connection reuse (§3.5) — exposes no passthrough and keeps its `h2_builder` private, so id 1 cannot be sent; and hyper types `max_header_list_size` as `u32`, not `Option<u32>`, so id 6 cannot be omitted. Both are asserted, with the persona's 65536 kept as the reference, in `src/fetch/transport/h2_preface.rs`. **Cost corrected 2026-07-24 (`bl-fa12`, §6.5)** — the earlier wording "closing either means dropping the pool or forking hyper" conflated two different prices, verified against `hyper-1.9.0`/`h2-0.4.15`: **id 1** closes by dropping `hyper_util::Client` for a frot-owned pool over `hyper::client::conn` (whose `http2::Builder` *does* have `header_table_size`); **id 6** closes for nobody short of forking `h2` — hyper applies `max_header_list_size` unconditionally and `h2::client::Builder` can only set `Some`. §6.5 declines the pool: it would leave three of the four akamai components still mismatched, so the hash still differs. *(2026-11-29, `bl-b53e`, §3.23.3: id 6 too is hyper's doing, not `h2`'s — a hyper patch closes both.)* |
| **h1 pool check-in is eventual, so a same-origin request can re-dial** | Declared 2026-07-24 (`bl-fa12`, §6.5; measured `bl-df88`). `hyper_util`'s `Client` checks an **HTTP/1.1** connection back in from a task it spawns, not inline, so a next same-origin request arriving before that task is scheduled dials a second socket: 16 of 200 sequential pairs on a saturated 16-core box, 0 of 200 with a 5 ms gap. **h2 is unaffected** (checked in inline via `drop(pooled)`), which is what the fingerprinting origins speak. Accepted rather than fixed because a second h1 socket is *inside* the persona's own behaviour — Firefox opens up to six per host, which is what `POOL_PER_HOST = 6` copies — and because the re-dial rides TLS session resumption (rustls's default `Resumption::in_memory_sessions(256)`, one `ClientConfig` per invocation), so it is an abbreviated handshake exactly as a browser's second connection is. No `hyper-util` knob makes check-in synchronous; owning the pool would, at the cost of rebuilding ALPN-h2 connect dedup, checkout liveness, the checkout/dial race, and canceled-request retry (§6.5). Invariant tests therefore assert reuse as **eventual**, never as a scheduler outcome. |
| **UTC timezone** | Deliberate — determinism over realism (§9). |
| **frot is identifiable *as frot*** | See §14 — this is accepted, not solved. |

**`bl-bd4e` measurement (dated evidence, `docs/design/probe-evidence.md`, 2026-07-21).**
The rows above that read *"filed gap"* are now backed by a live measurement of
**which capability surfaces the field corpus actually probes**, not a spec list.
The instrument records every watched surface a page touches while returning frot's
real value unchanged, and its follow-up balls are filed **only** for surfaces a
real page was measured probing — no speculative entries. Two facts from that pass
belong here as deliberate non-answers: (1) the `offsetWidth` font channel above is
**structurally unmeasurable** by the instrument; (2) the measurement **under-observes**
surfaces reached only inside external fingerprint bundles that fail `subfetch` or
throw early (frot records a probe only in scripts that execute), so absence of a
surface from the table is *not* evidence a browser would not probe it — only its
presence is load-bearing.

---

## 12. Test oracle — normalized golden captures

> **2026-12-01 (`bl-29b5`, §16.7); built 2026-12-21 (`bl-b225`).** For the ClientHello
> this section's "exact Firefox match where reachable, else a pinned
> residual" becomes one comparison: frot's hello against a recorded Firefox
> hello, every byte, with only the per-connection random fields masked
> (`bl-aaa7`, flipped to equality by `bl-b225`). The normalized list below
> gains the ECH placeholder's AEAD id and config id and loses `padding(21)`,
> which neither side sends. The extension **order** is pinned after all —
> it is no longer rustls's to change. Everything below that calls a
> ClientHello field a declared residual (the 9-suite list, absent 28, at most
> two key shares, the free extension order, JA4 asserted *unequal*) describes
> the oracle before that date; those assertions are deleted. The h2 residuals
> below are untouched.

One mechanism for all four layers (`bl-d66b`). A local TLS/h2 server in-repo
records the handshake and frames; the existing throwaway CA at
`src/fetch/firefox_tls/testdata/{ca.der,leaf.der,leaf.key.der}` already makes
this work with **no new dev-dependency** (proven — `frot-https-head.md` captured
frot's real HTTPS head this way through the unmodified production path).

**Normalized — excluded from comparison** (per-connection random or
environment-dependent; *not* identity):

- `client_random`, `session_id`
- `key_share` **payload bytes** (the *groups and their order* are not normalized)
- ECH payload bytes
- SNI hostname, `Host` value, ephemeral ports
- `padding(21)` presence and length — ClientHello-length-dependent, and it varies
  across real browsers too (§6.4)
- timestamps, `Date`/`Cookie` expiry values

**Reconciliation with Option C (2026-07-21).** The "must match exactly" list
below was written against a *crafted* ClientHello. Under Option C (§6.1) frot
ships stock rustls, so the fields it cannot shape are **asserted as declared
residuals** — the oracle pins frot's *actual* emission (rustls's 9-suite cipher
list, ≤2 key shares, `m,s,a,p`) with a pointer to §6.1/§11, exactly as §1
requires ("coherent… explicitly not byte-identical"). A field is either an exact
Firefox match *or* a residual asserted against frot's own stable output; neither
may drift silently. This is the honest bridge between this section's "match
exactly" and §1's "not byte-identical": the residuals are the difference, and
they are tested, not hidden.

> **Correction (2026-08-12, `bl-7523`): the extension *order* is not pinned, and
> should not be.** This paragraph used to list "rustls's extension order" among
> the things the oracle pins against frot's own emission. It never did, and
> `src/fetch/transport/recorder.rs` says why in as many words: pinning the order
> would couple the test to rustls **internals**, so an ordinary `cargo update`
> would fail the build — and keeping `cargo update` cheap is the entire reason
> Option C exists (§6.1/§6.3). The doc was wrong, not the test.
>
> What the oracle pins about the extension list instead is order-free and still
> identity-bearing, so nothing is given up but the coupling: the three
> fingerprint-load-bearing extensions (`supported_groups`, ALPN, `key_share`)
> are **present**; the two Firefox-only ones are **absent, asserted as declared
> residuals** with the persona's own values named in the failure message; and
> **GREASE is absent on both sides** — a real match, since 153esr sends none and
> rustls sends none, asserted by RFC 8701's `0x?a?a` *class* rather than by
> listing values. The extension **set** still reaches the JA4 hash below, so a
> set change is caught there even though the order is free to move.

**Not normalized — an exact Firefox match where reachable, else a pinned
residual.** Ordered capabilities are identity:

- cipher list **and wire order** (16; `0xc009`, which 140esr carried at index
  10, is **absent** — the one ClientHello fact the 153esr re-pin moved, so its
  absence is what `profile/tests.rs` pins)
- extension list **as a set** (17, ECH last in the persona). The *order* is
  deliberately unpinned — see the 2026-08-12 correction above.
- `supported_groups` **and order** (`4588,29,23,24,25,256,257`)
- `key_share` **groups and order** (4588, 29, 23)
- `signature_algorithms` **and order** (11)
- ALPN list and order; negotiated protocol
- `record_size_limit` = 16385; `compress_certificate` = zlib, brotli, zstd.
  **Built and dated (`bl-7523`, 2026-08-12):** both are now §4.1 fields of the
  profile const (they were declared in the table but stored nowhere), and
  `recorder.rs` asserts extension 28 and extension 27 are **absent from frot's
  wire** — declared residuals, since rustls has no API for either *(wrong for 27:
  `ClientConfig::cert_decompressors` is public — §3.23.3, 2026-11-29)* — quoting the
  persona's 16385 and zlib/brotli/zstd in the failure message so the gap stays
  legible. A residual's assertion is that it still differs in the declared way.
- absence of GREASE. **Built and dated (`bl-7523`, 2026-08-12):** asserted on
  frot's wire *and* on the persona's declared lists, by RFC 8701's `0x?a?a`
  class (`ja4::is_grease`, one definition site), so no GREASE value is written
  down anywhere. This one is a genuine **match**, not a residual.
- h2 SETTINGS: **the entry set, values and order**; WINDOW_UPDATE 12517377; first
  HEADERS on **stream 3**; `PRIORITY` flag with weight 42 / depends_on 0 /
  exclusive 0; pseudo-order. **Built and dated (`bl-f312`, 2026-07-22):
  `src/fetch/transport/h2_preface.rs`** captures frot's real preface off an
  ALPN-`h2` throwaway-CA origin and pins `2:0; 4:131072; 5:16384; 6:16384` plus
  the stream-0 WINDOW_UPDATE increment 12517377. The expectations are *derived
  from* `FIREFOX_140_ESR.h2`, so the profile stays the single source: ids 4/5 and
  the increment are enforced from it, id 2 is asserted against it (hyper hardcodes
  the same value, so the match is hyper's — pinned anyway), and the two §11
  residuals are asserted **as residuals** — id 1's absence, id 6's presence at
  hyper's default. A fifth entry, a missing one, or a changed value fails the
  build; no h2 SETTINGS fact is outside the declared set.

  **The request half was built later (`bl-7523`, 2026-08-12):
  `src/fetch/transport/h2_request.rs`.** The preface oracle stopped at SETTINGS
  and WINDOW_UPDATE and never captured a HEADERS frame, so the stream id, the
  `PRIORITY` flag and the pseudo-order in the line above were asserted **nowhere
  in the tree** — the only mention of `pseudo_order`/`priority_weight` outside
  the const was a struct-equality check of the const against its own literal,
  which is a drift guard on the *declaration*, not an observation of the wire.
  It now captures the first HEADERS off an origin that replies with its own
  SETTINGS (which the client waits for before opening a stream), and asserts all
  three **as declared residuals**, each with a pointer to §7 stage C: the frame
  rides **stream 1**, not the persona's 3 (`h2` opens client streams at 1, and
  `h2_initial_stream_id` is now a profile field so the persona value has a
  home); the `PRIORITY` flag is **clear**, with the persona's weight 42 named in
  the message; and the pseudo-order decoded out of the real HPACK block is
  `m,s,a,p`, not `m,p,a,s`. Frames are selected by kind, not index, because a
  replying origin puts the client's SETTINGS ACK in the stream.
- request header **names, order, and values**, per destination
- h1 header **casing**, asserted on **both** schemes (I3 — this is the regression
  test for §3.4)
- the §8 `navigator` fact set
- the envelope `http.headers` allowlist (`bl-acec`): `retry-after`,
  `cf-mitigated`, `x-amzn-waf-action`, `server`, `x-datadome`, `content-type` —
  lower-cased names, repeats preserved in wire order. Deterministic by
  construction (`set-cookie` and volatile per-request headers are excluded), so
  it is a golden field, not a normalized one; a surfaced header outside the
  allowlist is a drift. **Order across distinct names is not a contract**
  (measured, `bl-160d`): the capture is hyper's `HeaderMap::iter()`, whose
  cross-name order is documented as arbitrary, so the offline pin
  (`run::http_tests::surfaces_exactly_the_allowlist_and_nothing_else`) asserts
  the allowlist's *contents* as a multiset and pins sequence only for a
  repeated name.

**Hashes are assertions, not fixtures.** Fingerprint values are **computed from
the capture and compared to the value the same function computes from the
profile** — never stored as hand-written strings (I6). This is what makes a pin
change a one-table edit (§4.2): there is no fingerprint string anywhere in the
tree to regenerate.

> **Built and corrected (2026-08-12, `bl-7523`).** This paragraph named seven
> hash families and *nothing computed any of them* — `grep -ri "ja3\|ja4\|
> peetprint\|akamai" src/` returned doc comments only. It was the load-bearing
> claim under §4.2, so it is now built, but built for the families that can be
> honestly computed, and the list is corrected to say which:
>
> | family | status |
> |---|---|
> | **JA4, JA4_r, JA4_ro** | **Computed** — `src/fetch/transport/ja4.rs` is the FoxIO function; `recorder.rs` runs it over the real ClientHello *and* over §4.1's lists. SHA-256 comes from the TLS 1.3 suite rustls already links, so no dependency was added. |
> | **akamai-h2** | **Computed** — `h2_wire::akamai` builds `SETTINGS\|WINDOW_UPDATE\|PRIORITY\|PSEUDO` from the capture and from `FIREFOX_140_ESR.h2`; `h2_request.rs` compares them. |
> | **JA3, JA3N** | **Not computed, and the claim is withdrawn.** They are MD5, which nothing in the tree provides, so they would cost a new dependency (an AGENTS.md escalation) — for a deprecated fingerprint whose *only* variable input under Option C is the cipher list, which is already a declared residual and already reaches JA4's cipher component. Zero information for a dependency. |
> | **peetprint** | **Not computed, and the claim is withdrawn.** It is one service's format, defined only by `tls.peet.ws` and unversioned; pinning it in-repo pins a third party's undocumented output. §12 already puts peet in the opt-in live-check bucket below, which is where it belongs. |
>
> **What the JA4 comparison asserts, precisely.** §6.1 states plainly that "JA4
> does not match the pin", so a test demanding equality would be a test demanding
> a known failure. The oracle instead asserts the *shape* of the difference:
> equal on what Option C reproduces (TCP, TLS 1.3, SNI present, `h2` first in
> ALPN), different on both hashed halves and on both counts — the cipher-list and
> extension-set residuals. Both sides are computed, so a re-pin moves both and a
> silent drift in either moves only one.

**Connection-level facts pinned here too (`bl-fa12`, 2026-07-24).** They are not
handshake bytes, so they live in `src/fetch/session/tests.rs` rather than the
capture, but they are oracle facts by the same rule: one pool per session and
none across sessions (`separate_invocations_cannot_share_a_connection`), and
same-origin reuse asserted as **eventual** — a request that adds no connection —
because h1 check-in is a scheduler outcome (§6.5, §11). Asserting "the second
request rides the first's socket" is asserting the scheduler, and it flaked
(`bl-df88`). The resumption claim §6.5 leans on — a re-dial inside one
invocation offers the ticket and takes the abbreviated handshake — is pinned
separately (`bl-17e7`, `src/fetch/transport/resumption.rs`): one `Transport`
dials the throwaway-CA origin twice and the origin's own `handshake_kind()` must
read `Full` then `Resumed`, so a dependency bump that changed rustls's
`Resumption` default could not flip it silently. That pin does *not* assert the
scheduler either — the second dial is forced by an ALPN-`http/1.1` origin
answering `Connection: close`, which hyper may not pool.

**Declared residuals are asserted too.** Stage B's `m,s,a,p` is written into the
oracle *as the expected value with a pointer to §7 stage C*, so it cannot drift
silently and cannot be mistaken for a match. A residual that isn't in the oracle
is a residual that will be forgotten. **True since `bl-7523` (2026-08-12), not
before** — `m,s,a,p` appeared in no test at all until `h2_request.rs` decoded it
off the wire.

**A literal in the oracle is not a second copy of a persona fact.** I1 forbids a
persona value having two definition sites; it does not forbid the oracle writing
down *what frot's own dependencies emit*. `recorder.rs`'s nine-suite cipher list
and `h2_request.rs`'s `m,s,a,p` are observations of rustls and `h2`, and pinning
them is the whole point — a `cargo update` that changes either must fail the
build. Every value that comes from the **persona** is read from the const.

**Live checks are opt-in.** A network-gated test against `tls.peet.ws` /
`tls.browserleaks.com` (the two services that cross-validated the 140esr capture)
stays out of the default run — CI has no network, and determinism is the point.

---

## 13. Migration order → the eight siblings

```
bl-5191 ──► bl-20ec ──► bl-abca ──┬──► bl-3972 ──┐
(session)   (profile)   (TLS+h2)  ├──► bl-6dad ──┼──► bl-08f6 ──► bl-d66b
                          ▲       └──► bl-e707 ──┘   (scheduling)  (capstone)
              checkpoint DISCHARGED (§6.1, 2026-07-20); decoder measurement owed
```

| # | task | delivers | why here |
|---|---|---|---|
| 1 | **`bl-5191`** per-invocation fetch session | one `Agent` per invocation, not per URL | Prerequisite for everything. Root cause of §3.5 (`fetch_within()` builds a fresh agent per URL). **Needs no new dependency — not blocked by the checkpoint.** |
| 2 | **`bl-20ec`** request metadata | the `BrowserProfile` constant + the *one* ordered request description, handed to both serializers | The single-source-of-truth core. Dissolves §3.4 by construction and fixes §3.3 rows 1–3, 5, 7, 8. **Also not blocked by the checkpoint** — it is a refactor plus value fixes. |
| 3 | **`bl-abca`** TLS + h2 | stage A then stage B (§7) | **Checkpoint discharged** (§6.1, 2026-07-20 — async settled, C-stack measured). Still owes I2's content-encoding decoders, or `Accept-Encoding` stays a declared residual at `gzip, br`. |
| 4 | **`bl-3972`** JS persona | `env.js` facts via one syscall from the profile (§8) | After 2 (the profile must exist). Independent of 3. |
| 5 | **`bl-6dad`** cookie jar | one per-invocation jar shared by transport and `document.cookie` (§9) | After 1 (needs the session) and 2. |
| 6 | **`bl-e707`** clocks | precision clamping, locale/TZ (§9) | After 2. Independent of 3–5. |
| 7 | **`bl-08f6`** resource scheduling | concurrency over multiplexed h2 | **Hard dependency on stage B.** Cannot start before 3. |
| 8 | **`bl-d66b`** capstone | golden captures (§12) + corpus re-run | Last. Its corpus re-run is the **only** thing that can answer §14's open question. |

Steps 1, 2, 4 and 6 deliver real coherence wins **without touching the dependency
tree**, so the checkpoint blocks less than half the epic. If the checkpoint is
declined, they still land and §1's ceiling statement simply becomes the shipped
position.

---

## 14. What this design does not solve

Attacking it before committing it, per `~/AGENTS.md`.

1. **It changes no measured access outcome — the falsifier ran and this is the
   result (`bl-d66b`, 2026-07-21, §3.8).** The corpus re-run after every sibling
   landed is **outcome-identical** to the pre-transport baseline: no gate that
   failed now succeeds, none that succeeded now fails. StackOverflow still does
   not reproduce its gate from this IP; Amazon 202 is still a withheld body, not
   fingerprint-caused. **This null belongs here, not in a drawer** — recorded as
   promised. The justification standing on measured ground is *coherence* (the
   §3.8 tells are gone) and *security maintenance* (§6.3), **not** access
   improvement; that was always the honest claim (§1) and the measurement holds
   it to it. The A/B instrument is `examples/ab_harness.rs` (`bl-46f5`) and the
   capability-gap measurement is `docs/design/probe-evidence.md` (`bl-bd4e`);
   both report the null as measured.

   > **Amended 2026-07-22 (`bl-017a`) — this verdict is no longer universal in
   > scope, and must be re-measured, not left standing.** The null above is
   > correct **for the Phase 5 identity work** and stays as written: nothing in
   > the transport/persona epic changed an access outcome. But `bl-017a` proposes the
   > challenge round trip (`docs/design/challenge.md`), and its whole premise is that a
   > *different* class of change — executing a declared challenge and completing
   > the round trip it poses — may change an outcome that no persona improvement
   > could. **The scope of the null is therefore narrowed to the identity epic**,
   > and the challenge design owes its own measurement (`challenge.md` §8), on the
   > same egress IP and the same corpus, with the same standing obligation to
   > record a null as loudly as a win. Until that measurement runs, the honest
   > statement is *"no measured access improvement from identity work; the
   > challenge path is unmeasured"* — not *"no measured access improvement,
   > period."* If the challenge path also nulls, item 2 below is the likely cause
   > and the result belongs in a new §3.10.

   > **Measured 2026-11-17 (`bl-15ff`) — the challenge path also nulls, and item
   > 2 is *not* shown to be the cause.** Recorded in **§3.18** (§3.10 was taken).
   > Amazon ×3 with the round trip built: still `needs:["human"]`, 202,
   > `challenge:{rounds:0, passed:false}`. The second navigation was never
   > issued, because AWS WAF's script cannot complete inside frot's JS
   > environment — it stops at `crypto.subtle` (`bl-0647`), with four smaller
   > absent APIs beside it. So the honest statement is now: ***no measured access
   > improvement from identity work, and none yet from the challenge round trip;
   > the round trip's blocker is a named capability gap, and IP reputation
   > remains untested for this target.*** A null, recorded as loudly as a win
   > would have been.

   > **Re-measured 2026-11-17 (`bl-0647`) — still a null, one gap further on.**
   > With a real `crypto.subtle` the script's key import and AES-GCM encryption
   > succeed, and it stops at `FormData` (`bl-6eb9`) and `document.scripts`
   > (`bl-c296`). Still `rounds:0`. Run-by-run: `challenge.md` §11.4.

   > **Changed 2026-11-17 (`bl-6eb9`) — the first measured access improvement
   > in this document.** With `FormData` beside `crypto.subtle`, Amazon's
   > challenge script completes, mints its token, and frot's one re-issue gets
   > the home page: `status:"ok"`, `challenge:{rounds:1, passed:true}`, 4 runs
   > of 5 (`challenge.md` §11.4, run 3). The honest statement is now: ***no
   > measured access improvement from identity work; one from the challenge
   > round trip, on one target, from one egress — Amazon.*** reddit and the
   > Cloudflare-at-403 class (`bl-a7c5`) are unchanged, and item 2 below was
   > not the cause *here*.

2. **IP/ASN reputation probably dominates.** Everything here is client identity.
   If a target scores the egress IP, a perfect profile changes nothing.
3. **Determinism makes frot a cohort.** Pinning `hardwareConcurrency`, timezone,
   and screen means *every frot install looks identical*. That is itself a
   fingerprint — just a *consistent* one rather than a *self-contradictory* one.
4. *(2026-12-01, `bl-29b5`: "permanent" no longer holds for the key shares —
   the ClientHello residuals close with the fork, §16; the two HTTP/2 ones
   stay, §16.8.)*
   **Most residuals in §11 are permanent under the current constraints**, and
   three of them (key shares, pseudo-order, and the h2 SETTINGS set — `bl-f312`
   added that row on 2026-07-22, and its absence from this list was itself the
   §12 drift that ball closed) are inside the fingerprint a serious defence
   actually hashes. *(One row is no longer permanent: high-entropy
   rendering became an in-scope, unbuilt gap on 2026-07-20 — §10, `bl-bd4e`.)*
5. **Profile staleness is silent without I8.** CI has no network, so nothing
   notices Firefox moving. I8's build-time expiry is the mitigation and it is
   coarse — it catches EOL, not mid-line drift.
6. **`Accept-Encoding` may not reach parity.** The transport checkpoint is now
   discharged (§6.1: async settled by Mark, C-stack measured), but the
   zstd/deflate **content-encoding decoders I2 requires are still owed and
   unmeasured**. Until `bl-abca` lands them, I2 forces `gzip, br` to stay — an
   honest but non-matching value. I2 is not negotiable; the *value* is. This is
   also why config (b)'s −32 KiB is a floor, not the settled size (§6.1 item 3).

---

## 15. Adjacent defects surfaced here, owned elsewhere

Recorded so they are not lost, and **not** silently absorbed into a sibling.
Each needs its own ball.

1. **The envelope discards response headers. — DELIVERED (`bl-acec`,
   2026-07-20).** The `http` block was `{"status": N}` and nothing else. It is
   now `{status, headers}`, `headers` a bounded, ordered allowlist —
   `retry-after`, `cf-mitigated`, `server`, `x-datadome`, `content-type` — that
   surfaces *exactly the evidence needed to tell a bot refusal from a genuine
   one* (§3.7). Surfaced from the *same* header capture `needs::challenge`
   decides on (single source, `src/envelope/http.rs`). `set-cookie` is
   **excluded** here — session material the cookie jar (`bl-6dad`) owns — and so
   are volatile per-request headers, to keep golden captures deterministic
   (§12). The **oracle allowlist** here is that same set; a golden capture that
   surfaces a header outside it, or omits a challenge marker inside it, is a
   drift. Additive: the output-schema change was escalated and approved (Mark,
   2026-07-20).
2. **Amazon's 202 is mislabelled `needs:["js"]`** (§3.6). — **DELIVERED
   (`bl-7e34`, 2026-07-22; evidence §3.9).** The defect was real; its stated
   *cause* was not. The body is not withheld — Amazon serves a 2007-byte AWS WAF
   `challenge.js` page and declares it with **`x-amzn-waf-action: challenge`**.
   So this was never a starvation-detector ambiguity needing a new taxonomy: it
   is a **declared challenge** (§3.7) whose vendor spelling `needs.md` §3 did
   not yet recognize. Adding that one declaration reclassifies it to
   `needs:["human"]` pre-parse, with **no new `needs` kind and no third envelope
   shape** (defect 3 unaffected). Note the correction to defect 1's parting
   suggestion: the separating signal is *not* `server: CloudFront` — a CDN name
   is not a refusal — it is the vendor **action** header, now allowlisted.
3. **Two envelope shapes for one condition** (§3.7): reddit's declared challenge
   is `needs:["human"]`, g2's is `error{http.403}`. Both mean "a bot defence
   refused us". A consumer must handle both.
4. **`ARCHITECTURE.md`'s StackOverflow justification is stale** — corrected in
   this pass. The underlying question (does the TLS masquerade earn its keep?)
   is now **answered** by `bl-d66b` (§3.8/§14 item 1): **not on access** (a
   measured null), but **yes on coherence and security maintenance** — the axis
   the epic was actually filed on. It earns its keep as engineering, not as a
   gate-opener; the docs now say that plainly rather than implying access value.

---

## 16. A byte-exact ClientHello — the rustls fork (`bl-29b5`, 2026-12-01)

**Status: built (`bl-b225`, 2026-12-21).** frot runs on `frot-rustls`
0.23.4900 (rustls 0.23.49 plus the patch of §16.3) and its ClientHello equals
the recorded Firefox 153.0esr hello byte for byte (§16.7). What a section
below proposes and what was built differ in three places, each marked where
it stands: three key shares needed no patch (§16.3), stock rustls is not a
dev-dependency (§16.4), and the freshness check asks OSV, not `cargo-audit`
(§16.6).

**The ruling.** §3.23 measured that Cloudflare challenges frot for its TLS
ClientHello (the first message a client sends when opening an encrypted
connection; it lists everything the client can do). Mark, 2026-12-01, on
`bl-c4c8`: *"I think we just gotta do the fork of the library."* frot will
send Firefox 153 ESR's ClientHello byte for byte, from a fork of rustls. That
overturns §1 ("explicitly not byte-identical to Firefox") and §6.3's refusal
to own a fork. Static musl and the blocking fetch API are unchanged, and no
C++ toolchain is needed.

Everything in this section was measured or built on 2026-12-01 unless it says
otherwise. The captures, scripts, survey results and the prototype patch are
tracked in `docs/design/identity-evidence/`, except the first-hello fixture,
which the oracle reads from `src/fetch/transport/recorder/` (§16.7).

### 16.1 The target, read off the wire

**Method.** The pinned Firefox 153.0esr (§2, BuildID `20260716160951`; its
`libnss3.so` reports NSS 3.125), headless, a fresh profile, driven by
Marionette at `https://localhost:<port>/`, where a loopback listener writes
down the bytes each connection sends (`capture/proxy.py`, `capture/ff.py`).
Behind the listener: nothing (it reads one message and closes), or
`openssl s_server` (3.5.5) in TLS 1.3, TLS 1.2-only, P-384-only (to force a
HelloRetryRequest — the server asking for a second ClientHello with a
different key) and early-data modes. 15 first ClientHellos and 14 others.

**The first ClientHello to a host** — a 1,892-byte record for the name
`localhost`; only the name's length changes the size.

| field | bytes on the wire |
|---|---|
| record version / hello version | `0301` / `0303` |
| session id | 32 bytes, new on every connection |
| cipher suites (16) | `1301 1303 1302 c02b c02f cca9 cca8 c02c c030 c00a c013 c014 009c 009d 002f 0035` |
| compression | `00` |
| extension order (17) | `0, 23, 65281, 10, 11, 35, 16, 5, 34, 18, 51, 43, 13, 45, 28, 27, 65037` |
| 0 server name | the host |
| 23 extended master secret | empty |
| 65281 renegotiation info | `00` (and no `00ff` cipher) |
| 10 supported groups | `11ec 001d 0017 0018 0019 0100 0101` — X25519MLKEM768 (the post-quantum hybrid), X25519, P-256, P-384, P-521, ffdhe2048, ffdhe3072 |
| 11 point formats | `00` |
| 35 session ticket | empty |
| 16 ALPN | `h2`, `http/1.1` |
| 5 status request | `01 0000 0000` |
| 34 delegated credentials | `0403 0503 0603 0203` |
| 18 signed certificate timestamp | empty |
| 51 key shares (3) | X25519MLKEM768 (1,216 bytes), X25519 (32), P-256 (65). The hybrid's last 32 bytes **are** the X25519 share (15 of 15) |
| 43 supported versions | `0304 0303` |
| 13 signature algorithms (11) | `0403 0503 0603 0804 0805 0806 0401 0501 0601 0203 0201` |
| 45 PSK modes | `01` |
| 28 record size limit | `4001` (16385) |
| 27 certificate compression | `0001 0002 0003` — zlib, brotli, zstd |
| 65037 encrypted client hello | a placeholder ("GREASE": random bytes shaped like the real thing): type `00`, KDF `0001`, AEAD `0001` or `0003`, config id, 32-byte key, 239-byte payload |

No padding extension (21) and no GREASE cipher, group or extension value in
any capture.

**What varies between two connections to the same host — the whole list.**
The client random (32 bytes); the session id (32); the three key-share
payloads; and inside extension 65037 the AEAD id (`0001` 9 times, `0003` 6
times of 15), the config id, the key and the payload. With those masked, all
first ClientHellos are byte-identical. This list is the oracle's mask
(§16.7) and has no other home.

The placeholder's length is a rule, not a random number. NSS 3.125
`tls13_MaybeGreaseEch` (`lib/ssl/tls13ech.c`) fills it from random bytes —
`aead = (rawData->data[0] & 1) ? HpkeAeadAes128Gcm : HpkeAeadChaCha20Poly1305`
— and sizes the payload as a real inner hello padded by `tls13_PadChInner`
to one byte under a multiple of 32 (with the name padded to 100 bytes), plus
a 16-byte tag. Measured: 239 for names of 9, 11 and 65 bytes.

**The other ClientHellos Firefox sends.**

| when | what changes |
|---|---|
| second hello after a HelloRetryRequest | record version `0303`; key shares replaced by the one group asked for; everything else, the placeholder's bytes included, repeated |
| resuming a TLS 1.2 session | extension 35 carries the ticket |
| resuming a TLS 1.3 session | 35 is dropped; 41 (pre-shared key) is added **last**; the placeholder payload grows with it (495 bytes with a 192-byte ticket) |
| the same, when the ticket allows early data | also 42 after 51; payload 335 with a 32-byte ticket |
| a new connection after one that failed | 27 is dropped (9 of 9) |

The order comes from one table in NSS, `clientHelloSendersTLS`
(`lib/ssl/ssl3ext.c`), which also places the extensions not seen here
(cookie 44 after 13).

**A correction to §3.23.** Its "Firefox's ClientHello" rows were
curl-impersonate's rendering. Read again from Prober's four saved captures,
that client's placeholder payload was 144, 176, 208 and 240 bytes — a random
length, where the real Firefox sends 239 every time. So the 0-in-32 was
earned by a ClientHello that was already not byte-identical in that one
length, and byte-exact is stricter than what was measured to be enough.

### 16.2 Gap list against rustls 0.23.42

"Stock" = reachable through rustls's public configuration. "Fork" = needs a
source change. "Sites" = of the 100 well-known hosts in `survey/hosts.txt`,
contacted once each by the real Firefox (`survey/firefox-153.0esr.tsv`), by
the prototype fork (`survey/prototype-fork.txt`) and by stock rustls.

| field | stock | fork | can frot then negotiate it? | sites that use it |
|---|---|---|---|---|
| versions, session id, compression, extensions 0/23/11/35/16/5/43/45 | already equal | — | yes | — |
| the 9 AEAD cipher suites, in order | yes (today) | — | yes | 100 of 100 chose one of these |
| 7 legacy suites `c00a c013 c014 009c 009d 002f 0035` | no — rustls has no CBC cipher and no RSA key exchange | list override | **no** | 0 |
| `00ff` cipher removed, 65281 sent instead | no | 3 lines; rustls already reads the reply | yes | — |
| extension order | no — rustls shuffles it on every connection, no switch | 9 lines | — | — |
| groups X25519MLKEM768, X25519, P-256, P-384 | yes (today) | — | yes | hybrid 82, X25519 13, P-256 5 |
| group P-521 | yes — a custom group over `aws_lc_rs::agreement::ECDH_P521` | — | yes | 0 |
| groups ffdhe2048, ffdhe3072 | no — the provider has no finite-field DH | list override | **no** | 0 |
| third key share (P-256) | no — one share plus the hybrid's free half | ~35 lines; a real key, the server may pick it | yes | 5 (on those five, stock rustls ended on P-256 twice, P-384 twice and X25519 once) |
| signature algorithms: Firefox's order, no ed25519 | yes | — | yes | — |
| `0203` ecdsa_sha1, `0201` rsa_pkcs1_sha1 | no verifier for either in webpki | list override | **no** | 0 |
| 34 delegated credentials | no | sent in 8 lines; verifying one is unbuilt (upstream PR #2646 closed) | **no** | 0, Meta's five included |
| 18 signed certificate timestamps | no | sent; the reply must be accepted — stock rustls rejects it in a TLS 1.3 certificate (`UnknownCertificateExtension`) | yes (read and ignored, as frot ignores CT today) | 5 of 95 send one |
| 28 record size limit | no | sent; a server's own limit must be obeyed (~15 lines) | yes | 0 of 95 reply |
| 27 certificate compression | yes — `ClientConfig::cert_decompressors` | — | zlib and brotli yes (linked); **zstd needs a decoder frot does not have** | zstd 5 (all Meta), brotli 17, zlib 1, none 77 |
| 65037 placeholder | no — rustls's own (`EchMode::Grease`) turns TLS 1.2 off and sizes it differently | 20 lines | nothing to negotiate | — |
| 41 last, 35 dropped on TLS 1.3 resumption | already equal | — | yes | — |
| 42 early data on resumption | not sent — frot sends no early data | — | declared residual, resumed connections only | — |
| padding (21) | neither side sends it | — | — | — |

§6.4 said frot sends padding where Firefox does not. That described the
retired craftls; stock rustls sends none (§3.23.3's extension list has no 21).

> **Built on stock rustls, 2026-12-18 (`bl-beec`): P-521 and certificate
> decompression.** Both rows marked "stock" above that frot did not yet use.
>
> - `src/fetch/firefox_tls/p521.rs`: secp521r1 (group 25) as a rustls
>   key-exchange group over `aws_lc_rs::agreement::ECDH_P521`. frot's group
>   list on the wire is now 5 of Firefox's 7 (`11ec 001d 0017 0018 0019`).
>   Proof: the persona client completes a handshake with a server whose only
>   group is P-521 (`firefox_tls/handshake_tests.rs`).
> - `src/fetch/firefox_tls/decompress.rs`: `ClientConfig::cert_decompressors`
>   = zlib, brotli, zstd, in Firefox's order, over `flate2`, `brotli` and
>   `ruzstd` (the dependency Mark accepted in §16.5). Extension 27 is now on
>   the wire with Firefox's exact bytes (`0001 0002 0003`). Proof: a TLS 1.3
>   server that compresses its certificate with each algorithm in turn is
>   verified; a corrupt stream ends the handshake with rustls's
>   `InvalidCertCompression`.
> - The oracle's ledger of declared residuals (§16.7) lost its `extension 27`
>   row — 13 rows remain — and the §12 recorder asserts 27 present, 28 absent.
> - Release binary (static musl, stripped): 9,250,200 bytes before,
>   9,368,984 after (+118,784 bytes, 1.3%).

### 16.3 The fork

**It is small, and the first hello is already exact.** A prototype patch on
rustls 0.23.42 — `rustls-0.23.42-hello-shape.prototype.patch`, **168 added
and 8 removed lines in 9 files**, of the crate's 38,797 lines in 107 files —
adds one optional field to `ClientConfig`:

```rust
pub hello_shape: Option<&'static ClientHelloShape>,
```

`ClientHelloShape` is ten plain lists and flags (extension order, cipher
list, group list, extra key shares, signature schemes, delegated-credential
schemes, record size limit, SCT, renegotiation info, placeholder). With it
set from the §16.1 table, the patched client's first ClientHello compared
equal to Firefox's in 4 of 4 runs, all 1,892 bytes, with only §16.1's mask
applied (`capture/mask.py`). With it unset, rustls behaves as before.

The prototype advertises several things without handling the reply. The
real patch adds: the placeholder's length rule for resumed hellos, obeying a
server's record size limit, the fail-closed errors of §16.5, and tests —
estimated 300 to 400 more lines, most of them tests.

> **Published 2026-12-21 (`bl-4784`).** The real patch is the crate
> `frot-rustls` 0.23.4900 (<https://crates.io/crates/frot-rustls>), library
> name still `rustls`, from <https://github.com/mudbungie/frot-rustls>:
> upstream tag `v/0.23.49`, one patch commit, one commit of fork files, one
> generated identity commit (`main` at `976f0639`, tag
> `frot-rustls/0.23.4900`). The fork's test suite passed before publication
> (600 tests), and its GitHub workflow's first run, on that push, passed.
> What changed against the plan above:
>
> - **Upstream moved.** rustls 0.23.49 added `ClientConfig::kx_selector`
>   ("Allow the client to send several TLS1.3 key shares"), so Firefox's
>   three key shares are stock configuration and the "extra key shares" patch
>   is gone. The shape is nine lists and flags, not ten.
> - **Size.** 443 added and 3 removed lines across 13 upstream files, plus
>   the new `client/shape.rs` (278 lines); about 1,200 more are tests and the
>   six fixtures. Every call site in an upstream file is one call into `shape.rs`.
> - **The placeholder's length rule is code**, read from NSS 3.125
>   (`tls13_ConstructInnerExtensionsFromOuter`, `tls13_PadChInner`) and held
>   to all five recorded lengths (239, 239, 495, 335, 239).
> - **Proof.** The fork's first ClientHello and its second after a
>   HelloRetryRequest are byte-identical to Firefox's under §16.1's mask; the
>   three resumption hellos have Firefox's extension order and bodies (the
>   tickets differ in length, being another server's) and resume; each of the
>   three key shares is one the server may pick; every fail-closed case and
>   both tolerated replies are tested with hand-written server messages. 23
>   tests. Upstream's own suite (577 tests) passes with three lines added to
>   two test struct literals that gained fields.
> - **Version scheme.** `0.23.(100 × upstream patch + series)`, so the
>   upstream base is readable from `Cargo.lock` (`bl-c060` needs that).
> - **Errors a server can provoke**, for `bl-b225` to map:
>   `PeerIncompatible::SelectedAdvertisedOnlyCipherSuite`,
>   `SelectedAdvertisedOnlyKxGroup`,
>   `SignedWithAdvertisedOnlySignatureScheme`, `SentDelegatedCredential`.
> - Not done: no clippy step in the fork's gate (upstream 0.23.49 itself
>   fails a current stable clippy); the scheduled rebase job is written and
>   has never run, there being no repository.

**Upstream will not take it.** rustls issue #1932, maintainer ctz,
2024-05-03: *"the goals of parroting other TLS implementations for the
benefit of fingerprinting is at odds with other goals we have, such as not
contributing to the ossification of TLS on the internet. That is why we
randomise extension orders."* #2498, djc, 2025-06-16: *"rustls doesn't
support the fingerprinting use case and doesn't intend to in the near
future."* PR #1564 (a ClientHello hook) and PR #2646 (delegated credentials)
were closed unmerged. Neither 0.23.46 nor the development branch has a
fixed-order switch, raw extensions or a third key share.

**Two published forks exist; neither is the answer.**

| crate | state | why not |
|---|---|---|
| `primp-rustls` 0.23.43 | one owner, 5 releases since 2026-04 | browsers are baked into the crate; its Firefox is 140esr (JA4 `t13d1717…`); its placeholder length is `128 + random % 97`, so not byte-exact |
| `shaped-rustls` 0.23.4600 | one owner, one release, 2026-11-23 | 5,104 changed lines against upstream; extra key shares are raw bytes with no key behind them; nothing for delegated credentials or record size limit |

Depending on either is the craftls position again (§6.3): one stranger
between frot and a security fix.

### 16.4 How it ships

frot is published on crates.io. A published crate cannot carry a `[patch]`
section or a git dependency, and `hyper-rustls` and `tokio-rustls` — how
frot reaches rustls today (`src/fetch/transport.rs`, `HttpsConnector`) —
depend on the crate *named* `rustls`. So:

1. **The fork is its own published crate**, in its own repository: upstream's
   tag plus the patch series, rebased per release. frot depends on it under
   the name `rustls` (`rustls = { package = "…" }`), so frot's source does
   not change where it says `rustls::`.
2. **frot stops using `hyper-rustls` and `tokio-rustls`** and connects
   hyper to rustls itself (`bl-51a6`). That is the connector (dial, TLS,
   report ALPN to hyper) and the byte stream between an async socket and
   rustls's synchronous `ClientConnection`. Landed on stock rustls, with no
   change on the wire (below).
3. ~~Stock rustls stays as a **dev-dependency** for the loopback test
   servers, so every transport test is also the fork's client against
   upstream's server.~~ **Not built (`bl-b225`).** The fork does not touch
   rustls's server, so the fork's server *is* upstream's; a second copy of
   rustls would have bought no interop and cost a generic layer in
   `connector/stream.rs` (its test servers run the same stream as the
   server), a second P-521 group for the P-521-only test server, and a
   second compile of rustls in every test build. Interop with servers frot
   did not write is the 100-site survey (§16.7).

**As built (`bl-51a6`, 2026-12-01).** `src/fetch/transport/connector.rs`
and `connector/stream.rs`. The connector dials with hyper-util's
`HttpConnector`, as `hyper-rustls` did, and keeps its rules: `http://` is a
plain socket, `https://` gets TLS with the SNI taken from the URI host (an
IPv6 literal unbracketed), any other scheme is refused before the dial, and
`h2` from ALPN is reported through hyper-util's `Connected`. The ALPN offer
now lives on the persona `ClientConfig` (`firefox_tls.rs`, from the
profile), where `hyper-rustls` used to write the same `h2, http/1.1`
itself.

The sketch above — a pump task per connection over `tokio::io::duplex` —
was not built. A duplex carries bytes but not errors: a reset socket or a
rejected record mid-response would have reached hyper as a plain EOF, which
moves it from `fetch.connect` to `fetch.body` in the error taxonomy. What
was built is a poll-based stream, about 160 lines of code: the socket is driven
through tokio's readiness calls (`poll_*_ready` + `try_*`), so rustls's
`read_tls`/`write_tls` run against it directly. A write first sends
whatever an earlier write queued, then hands its bytes to rustls. A
`flush` sends them. The stream is generic over rustls's client and server
connections, so the loopback test servers run it as the server, which is
how `tokio-rustls` also left the dev-dependencies. Nothing is spawned: the
stream lives inside hyper's connection task, which dies with the
per-invocation runtime as before.

Being a hyper-util connector means implementing
`tower_service::Service<Uri>`, which hyper-util does not re-export, so
`tower-service` became a direct dependency. It was already in the tree under
hyper-util, so the lockfile gains nothing; it loses `hyper-rustls` and
`tokio-rustls`. Mark accepted the direct dependency on 2026-12-18
(`bl-e0b2`: *"yes"*), which is when this landed.

*No wire change, measured.* Before and after, over loopback, twenty
captures each: the ClientHello record (1478 bytes), and the decrypted HTTP/2 client
stream up to the first HEADERS frame, read by a throwaway-CA origin through a
recording proxy that also kept the ciphertext record framing. After masking
what changes on every connection anyway — the client random, the legacy
session id, the key-share bytes, rustls's per-connection shuffle of the
extension order, the origin's port inside `:authority`, and where the
SETTINGS ACK falls — every capture was identical: the same ClientHello
fields and extensions, the same preface, SETTINGS, WINDOW_UPDATE and
HEADERS, and the same first client records (ClientHello 1473, CCS 1,
Finished 53, preface 41). The stream accepts vectored writes as
`tokio-rustls` did, so h2's frame batches still go out as one record.
Past those four records, how SETTINGS, WINDOW_UPDATE, HEADERS and the
SETTINGS ACK group into records depends on task scheduling in both builds:
the same groupings occur before and after, in different proportions (the
ACK rode with the first frames in 10 of 20 captures before, 0 of 20 after —
`tokio-rustls` kept reading after its handshake finished, so it more often
had the origin's SETTINGS in hand before hyper's first flush).

Release binary (static musl, stripped): 9,266,584 bytes before,
9,250,200 after (−16,384 bytes, 0.18%). Re-measured at delivery, 2026-12-18,
on `main` and on this tree with `main` merged in: the same two numbers.

Release dependency count: minus `hyper-rustls`, `tokio-rustls` and stock
`rustls`, plus the fork and a zstd decoder.

**The switch, as built (`bl-b225`, 2026-12-21).** `Cargo.toml`:
`rustls = { package = "frot-rustls", version = "0.23.4900" }`; the lockfile
loses `rustls 0.23.42` and gains `frot-rustls 0.23.4900`
(`rustls-webpki` moves 0.103.13 → 0.103.17 with it). `firefox_tls.rs` builds
the `ClientHelloShape` and the key-share selector from `profile/pin.rs` and
writes no id of its own: the suites and groups frot implements are found by
looking the profile's ids up in the provider. The profile gained one field,
`extension_order` — the first hello's 17 extensions plus the two only a
later hello carries, at NSS's positions (42 after 51, 44 after 13) — and a
test holds it equal to `extensions` once those two are removed. Release
binary (static musl, stripped), same toolchain, `main` at `a6f6d34` against
this tree: 9,528,728 bytes before, 9,586,072 after (+57,344 bytes, 0.60%).

**Gates.** The fork is a dependency, like hyper: frot's 300-line cap and
100% coverage do not reach into it. Its own gate is upstream's test suite,
unmodified and passing, plus fixtures of the six recorded hellos. Vendoring
it inside frot's tree was rejected: it would still have to be published to
be depended on, and 38,797 lines would need a standing exemption from both
gates.

### 16.5 Advertising what frot cannot do — ruled (`bl-97c8`, 2026-12-18)

> **Ruled, Mark, 2026-12-18, on `bl-97c8`'s three questions: *"a, yes, yes"*.**
>
> 1. **Who owns the fork — option a.** frot's own fork of rustls: one crate,
>    its own repository, a patch series on the current rustls 0.23.x tag
>    (§16.3, §16.4). Not an existing fork, not three crates. Named the same
>    day: the crate is **`frot-rustls`** (free on crates.io, checked
>    2026-12-18), published 2026-12-21 on the owner's word, under the
>    account that owns `frot` (`bl-4784`, §16.3).
> 2. **zstd decoder — yes.** `ruzstd` is accepted as a dependency; frot
>    offers and decodes zlib, brotli and zstd certificate compression
>    (`bl-beec`).
> 3. **The split below — yes, as recommended.** Fail closed with a named
>    error: the 7 legacy cipher suites, ffdhe2048/ffdhe3072, the two SHA-1
>    signature schemes, delegated credentials. Implemented for real: the
>    P-256 third key share, P-521, record_size_limit, certificate
>    decompression, tolerating SCT replies. Delegated-credential
>    verification is not built.
>
> This amends invariant I2, "Never advertise what you cannot speak" (§5,
> amended in place): the four fail-closed rows of the table below are its
> only exception.

A byte-exact ClientHello offers things rustls cannot perform. That
contradicts invariant I2 as written — "**Never advertise what you cannot
speak.**" — and §1's "a client that genuinely negotiates what it
advertises". It cannot be had both ways; the ruling chose the bytes.

What happens if a server takes frot up on an offer it cannot honour: the
handshake stops with an error naming the feature ("fail closed"). Nothing
is ever accepted unverified.

| offered, not performed | when a server would choose it | measured | recommendation |
|---|---|---|---|
| 7 legacy cipher suites | it supports none of the 9 modern ones | 0 of 100 | fail closed. Such a server fails today too (no suite in common), so no site is lost |
| ffdhe2048, ffdhe3072 | TLS 1.3 with no elliptic-curve group at all | 0 of 100 | fail closed |
| SHA-1 signatures `0203`, `0201` | it can sign with nothing newer | 0 of 100 | fail closed |
| delegated credentials | the operator deploys them: Cloudflare only for Keyless customers holding a special certificate; Meta announced them in 2019 | 0 of 100, Meta's five included | fail closed; build verification (150–200 lines in the fork) only if the error is ever seen |

Implemented for real, not on this list: the P-256 third key share, P-521,
record size limit, certificate decompression including **zstd**, and
accepting SCT replies. zstd is the one that cannot be skipped: the prototype
offered it with no decoder and all five Meta sites failed
(`InvalidCertCompression`). It needs a decoder — a new dependency (`ruzstd`,
pure Rust; §3.23.4 measured +122,720 B together with deflate). The
alternative is to offer only zlib and brotli: JA3 and JA4 still equal
Firefox's, the bytes are two short.

With everything else in place the prototype reached the other 95 sites, and
on each negotiated the TLS version, key-exchange group and ALPN protocol the
real Firefox did (94 also the same cipher suite; one site answered AES-128
to one client and AES-256 to the other, both implemented).

I2 is amended in place (§5) to carry this list as its only exception.

### 16.6 Keeping it alive

**Security fixes.** §6.3's argument still stands and is the price: a
rustls fix reaches frot only after the fork is rebased. Measured cost: the
prototype's 25 hunks applied to rustls 0.23.46 (four releases later) with 2
failing, both the same struct in `client/common.rs`; and to 0.23.38 (four
earlier) with 2 failing. Upstream shipped 11 patch releases in 2026, about
one a month. So: a scheduled job in the fork's repository rebases onto each
new tag, runs both suites and opens a release; frot bumps. A RustSec
advisory names `rustls`, not a renamed fork, so frot also needs its own
tripwire (`bl-c060`): fail when the fork's base is behind upstream.

> **Built 2026-12-21 (`bl-c060`): `make fork-fresh`**
> (`scripts/fork-fresh.sh`). It reads the fork's version out of `Cargo.lock`
> — `frot-rustls 0.23.NNSS` sits on rustls `0.23.NN` — and fails when either
> holds:
>
> - **an advisory names that rustls version** — at once. It asks OSV
>   (`api.osv.dev`, which carries the RustSec database) about
>   `rustls 0.23.NN`, the name the fork hides.
> - **upstream has had a newer 0.23.x out for more than 14 days**, counted
>   from the publication date of the first release after the base, as the
>   crates.io index gives it. Yanked releases and pre-releases do not count.
>
> A fetch that fails or a reply in an unexpected form is "no verdict" (exit
> 75), never a pass.
>
> **Where it runs, and where it does not.** It needs the network, and the
> gate's builder resolves no names, so it is **not** a step of `make check`
> and does not block a commit or `bl close`. It runs every day in
> `.github/workflows/fork-fresh.yml` (a red run there is the alarm) and by
> hand. That is also the right trigger: frot's tree does not change when
> upstream publishes, so a gate that only runs on a change would not notice.
> Inside the gate, offline (`tests/hygiene/fork.rs`): the locked fork version
> has the readable form and no stock `rustls` is locked beside it; the
> script's judgement is right on saved replies (current, 14 days behind, 15
> days behind, named by an advisory, unreadable); and the workflow still
> calls the target on a schedule.
>
> *Not built: `cargo-audit` with the fork mapped to `rustls`,* which the
> ball also asked for. frot runs no `cargo-audit` anywhere, so there was no
> audit for the fork to hide from; the OSV question is the same database
> asked about the one crate whose name changed, with nothing to install.
> Auditing every dependency is a separate decision.

**Re-pinning to the next ESR** (175, measurable from 2027-06-29, §2):

1. Run `capture/` against the new tarball; replace the fixtures.
2. Edit `src/fetch/profile/pin.rs` until "fixture = profile" passes.
3. Diff NSS's `clientHelloSendersTLS` and `tls13_MaybeGreaseEch` between the
   two NSS versions. A changed list is a profile edit. A new extension or a
   new length rule is a fork patch.
4. The byte-exact oracle passes; re-run the live measure.

### 16.7 Proof

**Offline, in the gate (`bl-aaa7`, then `bl-b225`).** The recorded Firefox
hello is a fixture. frot's own hello is captured through the production path
by the existing loopback recorder (`src/fetch/transport/recorder.rs`), both
are masked by §16.1's list, and the bytes must be equal. A second test holds
the fixture equal to the profile's lists, so neither can move alone. Until
the switch the first test asserts the difference as a declared residual; the
switch flips it to equality and deletes the residual assertions it closes.
JA4 computed from the wire then equals JA4 computed from the profile
(`t13d1617h2_86a278354501_3cbfd9057e0d`), which §12 has asserted *unequal*
since Option C.

> **Flipped, 2026-12-21 (`bl-b225`).** The ledger of declared differences is
> gone, not empty: `hello_tests` asserts that no field differs and that the
> masked bytes are equal; `recorder.rs` asserts the wire's lists equal the
> profile's and that JA4 from the wire equals JA4 from the profile, sorted
> and unsorted. The four fail-closed cases (§16.5) each have a test in
> `transport/refusal_tests.rs`: a raw socket answers frot's real ClientHello
> with a hand-written reply that selects `TLS_RSA_WITH_AES_128_CBC_SHA`,
> asks for a retry on ffdhe2048, signs a TLS 1.2 key exchange
> `rsa_pkcs1_sha1`, or — under TLS 1.3 handshake keys derived in the test —
> attaches a delegated credential to its certificate. Each fetch ends
> `fetch.tls` with a message ending `peer is incompatible:
> SelectedAdvertisedOnlyCipherSuite`, `…SelectedAdvertisedOnlyKxGroup`,
> `…SignedWithAdvertisedOnlySignatureScheme` or `…SentDelegatedCredential`.
> The name is in `error.message`; no error kind was added.
>
> **The 100 sites, re-run 2026-12-21**
> (`identity-evidence/survey/frot-rustls-0.23.4900.tsv`). frot's client
> config completed a handshake with all 100. On 94 it negotiated the TLS
> version, cipher suite, group and ALPN protocol recorded for Firefox on
> 2026-12-01. The other six (www.wikipedia.org, www.dropbox.com,
> www.stanford.edu and slack.com now choose the hybrid group, not X25519;
> www.pinterest.com AES-128, not AES-256; news.ycombinator.com h2, not
> http/1.1) were put to the pinned Firefox again the same hour, and it now
> negotiates what frot does on each: the servers moved, not the client. No
> site chose an advertised-only offer.
>
> The release binary then fetched each site's front page once: 91 `ok`, 6
> declared challenges (`needs: js`), and three others, none a TLS failure.
> www.gnu.org timed out once and answered on the retry, as it also reset a
> connection from the build before this one. www.craigslist.org ends
> `fetch.body` on both builds (not TLS; `bl-1856`). **www.oracle.com
> answered the build before this one 200 and answers this one 403** (three
> requests each, alternating). The pinned Firefox, navigating there the same
> hour from the same egress, is refused too ("Technical Difficulties"). So
> frot now gets what Firefox gets at that hour, and there that is worse than
> what a client with rustls's own hello got. One site, one hour: recorded
> as seen, not explained.

> **Built, 2026-12-01 (`bl-aaa7`).** `src/fetch/transport/recorder/hello_tests.rs`,
> with the first-hello fixture moved beside it
> (`recorder/firefox-153.0esr-fresh.hex`; the other five stay in
> `identity-evidence/`). The hello is cut into named fields (record header,
> handshake header, version, random, session id, cipher suites, compression,
> extensions length, extension order, one field per extension); `mask` is the
> §16.1 list's only home in code. The equality test compares the list of
> fields that differ with a ledger, `RESIDUALS`, and asserts the masked bytes
> are equal exactly when the ledger is empty — so `bl-b225` deletes rows and
> rewrites nothing. On stock rustls 0.23 the ledger is 14 rows: the two
> header lengths and the extensions length (consequences), cipher suites
> (9 AEAD + `00ff`), extension order (shuffled), and extensions 65281 (not
> sent), 10 (4 of 7 groups), 34, 18 (not sent), 51 (2 shares), 13 (rustls's
> order, with ed25519/ed448, no SHA-1), 28, 27 and 65037 (not sent). Every
> other field — 0, 23, 11, 35, 16, 5, 43, 45, version, session id length,
> compression — is already byte-equal. The profile gained the facts the
> fixture test needs: delegated-credential schemes, point formats, PSK modes,
> supported versions and the ECH placeholder's shape (`EchGrease`).

**Live (`bl-e5c7`).** §3.23's method: medium.com and
npmjs.com/package/react, at least 16 requests each, the pinned Firefox as
the same-hour control. Pass: frot 0 of 16 on each site, control 0 of 16,
and the last stock-rustls release still challenged as before (8/16 and
14/16 in §3.23).

> **Measured 2026-12-21: §3.24.** frot went from 13/16 and 16/16 challenged
> to 0/32 and 3/32, and is not told apart from the Firefox control (0/33
> and 4/31). The pass line as written above was not met by
> frot — nor by Firefox, which the line assumed is never challenged.

### 16.8 HTTP/2 stays out

§3.23 rows 9 and 10 put Firefox's ClientHello in front of frot's HTTP/2
preface: challenged 0 of 16 (rows 7–10 together are the 0 of 32). So the
hyper and `h2` forks of §7 stage C are **not needed for this goal** and are
not in the build. Two honest limits: those rows used curl's imitation of
frot's HTTP/2, not frot; and exact Firefox TLS followed by a non-Firefox
HTTP/2 preface is a pairing no Firefox produces, which a stricter defence
could key on. `bl-e5c7` is the test: if frot is still challenged after the
switch, that result is stage C's trigger.

> **2026-12-21 (§3.24): the trigger did not fire.** With Firefox's
> ClientHello in front of its own HTTP/2 preface, frot is challenged as often
> as the pinned Firefox is — which is not never. Stage C stays unbuilt.

### 16.9 Why not Firefox's own TLS library

Mark asked: *"wasn't Firefox built in Rust? surprised we can't reuse
theirs."* Mostly it was not. About 1.8% of Firefox's own source is Rust
(GitHub's language count for `mozilla-firefox/firefox`). Its TLS is NSS, a
C library. Even neqo, Firefox's Rust HTTP/3 stack, says of itself: "TLS
security backend is the Mozilla NSS library".

Linking NSS into frot would give Firefox's encodings, order, placeholder
rule and third key share by construction. Weighed, 2026-12-01:

- **C++.** NSS's TLS code (`lib/ssl`) is C, so §1's blocker mostly does not
  apply; but NSS's docs say "NSS needs a C and C++ compiler" (certificate
  verification, `lib/mozpkix`, is 14 C++ files). Whether a build without it
  works was not tried.
- **Static musl.** No one ships it. Alpine dropped `nss-static` after
  v3.16; tried here on Alpine 3.22: `nss-static (no such package)`. Its
  NSPR package deletes the static archives. frot would build NSPR and NSS
  itself (`build.sh --static`) with Alpine's musl patches. Not attempted.
- **Root certificates** live in a module NSS builds only as a shared
  library; Mozilla's own Rust build switches it off.
- **Rust bindings.** Mozilla's `nss-rs` is git-only (crates.io has a 0.0.0
  placeholder), says "API stability is NOT a goal", and drives the
  handshake only — no reading or writing of application data. frot would
  write and publish its own bindings and a source crate; NSS's `lib/` is
  7.26 MB compressed against crates.io's 10 MB limit, before NSPR.
- **Not exact by construction after all.** The cipher, group and signature
  lists, the third key share and the certificate decompressors are set by
  Firefox's C++ around NSS, not by NSS's defaults. frot would copy them by
  hand, as the fork does.
- **Process-wide state.** NSS initialises once per process, against this
  repo's no-globals rule.
- **Size.** Firefox's own NSS and NSPR libraries total 3.6 MB; frot would
  carry them beside aws-lc.
- **Licence.** MPL-2.0 is compatible; frot would have to point to NSS's
  source.

**Verdict: no.** It is possible in principle and worse on every axis than a
168-line patch that is already byte-exact. It stays the recorded fallback
if the fork's rebases ever stop being cheap.

### 16.10 Build order

```
bl-aaa7 oracle ──────────────────────────────┐
bl-51a6 own connector (no wire change) ──────┤
bl-97c8 decide ──┬─► bl-4784 publish fork ───┼─► bl-b225 switch ──┬─► bl-e5c7 live measure
                 └─► bl-beec P-521, zstd ────┘                    └─► bl-c060 freshness tripwire
```

### 16.11 What this does not solve, and what was not verified

- Only the ClientHello is matched. Later handshake messages, record sizes,
  alerts and connection teardown are rustls's. No fingerprint in use today
  reads them.
- frot does not retry a failed handshake or send early data, so two of
  §16.1's five other hellos never occur; the resumed-with-early-data shape
  is a residual.
- The placeholder length rule for resumed hellos is three measurements and
  NSS's source, not yet code.
- The 100-site list is hand-picked well-known hosts from one egress, one
  request each. "0 of 100" bounds the common case, not the long tail.
- §16.9's NSS findings other than the Alpine attempt, and §16.3's reading of
  the two existing forks, were collected by a sub-agent from the named
  sources; the forks' existence, owners and the two quoted code facts were
  re-checked here, the rest was not.
- Whether a 153.x dot release has moved any of this is unknown (§2); the
  capture is 153.0.
- ~~The byte stream sketch in §16.4 is unbuilt.~~ Built as a poll-based
  stream instead (`bl-51a6`, 2026-12-01; §16.4 "As built").
