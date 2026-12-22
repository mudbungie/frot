# Layout engine design (Phase 3)

Living design for frot's on-demand layout. Scope-setting document: it decides
the data model, the display subset, the trigger, the viewport, the AX
refinement, and the non-goals *before* any layout code exists. It fits inside
`VISION.md` ("Phase 3 — Layout (on-demand)", principle 5 "honest signals",
principle 6 "elegance over completeness") and extends the as-built
side-table pattern in `ARCHITECTURE.md`. When code and this doc disagree, fix
whichever is wrong.

## The one-sentence shape

Layout is a *derivation*, not a capability: a `NodeId`-keyed side table of
per-element boxes, computed only when a view demands geometry, mirroring
`css::Styles` exactly — no DOM mutation, no `--layout` flag.

## 1. Data model — the layout side table

`Styles` (`src/css.rs`) is a `Vec<ComputedStyle>` parallel to the arena,
indexed by `NodeId`; views consult it, capabilities never mutate the DOM.
Layout is **another side table of the same shape** (`ARCHITECTURE.md`: "Phase 3
layout output should be another `NodeId`-indexed side table").

```
// src/layout/  (new module)
struct Rect { x: i32, y: i32, w: i32, h: i32 }   // px, viewport coords, y-down
struct Layout { boxes: Vec<Option<Rect>> }        // parallel to the arena
impl Layout {
    fn rect(&self, id: NodeId) -> Option<Rect>;   // None => no box generated
    fn child_order(&self, id: NodeId) -> Vec<NodeId>;  // reading order (§5)
}
```

- **One entry per `NodeId`.** A rendered element gets `Some(Rect)`; a
  `display:none` subtree, a non-element node, and a document node get `None`.
- **Border-box, integer px.** Boxes are content-touching (we parse no
  margin/border/padding widths — see §6). Integer px because sub-pixel
  precision is meaningless under our approximate metrics; machine-first output
  wants no float noise.
- **Anonymous boxes and line boxes are transient.** Real layout invents
  anonymous block boxes and line boxes; these have no `NodeId` and never appear
  in output, so they live only on the layout algorithm's stack, never in the
  table. The table stores exactly what a view can name: elements.
- **Reading order is the flex layout's output, not a redundant per-node index**
  (single source of truth): the CSS `order` value lives once in the cascade
  (`ComputedStyle::order`); flex layout materializes each container's reordered
  child sequence during `compute` into a `NodeId`-keyed side table that
  `child_order(id)` reads (§5). `Layout` retains no `doc`/`styles`, so the
  sequence is computed at layout time rather than re-derived per query. For any
  non-flex id (no stored order) `child_order` returns an empty `Vec` —
  `bboxes` (§5) calls it only for `Flex`/`InlineFlex` nodes.

Layout is a pure function of its inputs, like every other view/capability:

```
layout::compute(doc: &Document, styles: &Styles, viewport_w: i32) -> Layout
```

Note it takes `&Styles`, not `Option`: layout always needs a computed
`display` per element (§2). The trigger (§3) guarantees a `Styles` exists on
every layout path, even without `--css`.

## 2. Display values — computed vs coerced

Layout branches on each element's **computed `display`**, which the CSS module
must expose. Today `ComputedStyle` carries only `display_none: bool`; that is
too thin. Decision: **the cascade computes a full `display` keyword** (author
rule if any, else the element's UA-implicit display), and `display_none`
becomes the derived query `display == Display::None` (don't store what you can
compute).

```
enum Display { None, Block, Inline, InlineBlock, ListItem, Flex, InlineFlex,
               Contents, TableCell, TableRow }
```

The last three were added on 2026-11-22 (`bl-e3a0`); until then the enum was
the first seven and everything else was a block. See the coercion table
below for why that stopped being enough.

**Implicit (UA) display by tag** seeds the value when no rule sets `display`.
Three tags in that map compute `none` — `datalist { display: none }` (HTML
Rendering §15.5.1), an ordinary UA declaration an author rule beats, measured
in both directions (`bl-66ed`, §2.3), and `area` and `rp` (§15.3.1) — and one
computes `contents`: `slot`. *2026-11-24 (`bl-9433`): until then `area`, `rp`
and `slot` were inline, so `<p><area></p>` held a line and a ruby's `<rp>`
parentheses reached `text`; Chrome 158 gives neither (corpus `hidden.html`).* The UA sheet also carries two attribute
rules, applied at the same step and
overridden by any author or inline declaration:
`[hidden]:not([hidden=until-found i]) { display: none }`
(HTML §15.3.1 — `hidden` is a boolean attribute, so presence is the fact,
`bl-eeb4`; `until-found`, in any case, keeps the element's box and skips its
contents — `content-visibility: hidden`, answered by `dom/conceal.rs` as a
closed `<details>` body is: an empty, full-width, zero-height block that can
take focus, its children with no box and out of `text` and `ax`; Firefox
153.0esr, `bl-e2a5`, probe `js/tests/untilfound/`; until then frot gave it
`display: none`. Residual: Firefox still lays the skipped children out for a
script that asks, frot gives them none; an HTML element's only — SVG and MathML
elements, `<svg>` and `<math>` themselves included, ignore it while HTML
inside a `<foreignObject>` keeps it, Chrome 158, `bl-7d99`) and, once `--js` ran, `noscript` (js.md §4).
*(2026-11-24, `bl-74cb`, Chrome 158: an SVG element that is only ever
referenced — `<defs>`, `<symbol>`, a gradient, a clip path, a mask, a marker,
a pattern, a filter and its primitives — has no box, nor does anything inside
it (`tags::svg_referenced_only`); its text still reaches `innerText` and the
accessibility tree. The views name SVG elements with their camelCase
`localName` — `foreignObject`, `linearGradient` — as the HTML parser keeps
it and the arena stores it (js.md §22, `bl-5f05`); the JS `localName`, `tagName`,
`nodeName` and serialized markup read the same name, never upper-cased.)*
The same UA block's third rule, `input[type=hidden i] { display: none !important }`,
is *not* overridable — `!important` in the UA origin outranks the author origin —
so it is decided before the cascade is consulted (`bl-a189`). Its AX twin is a
separate fact in a separate home: the HTML-AAM gives `type=hidden` no role at
all, which is what keeps it out of `--out ax` when no styles are computed.

Two further UA rules are **structural** rather than declarations — the parent's
box swallows the child — so they land *after* the cascade rather than inside it
(`css::cascade::conceal`, `dom::Document::concealed`, `dom/conceal.rs`). Every
child they hit — element **or text node** — generates no box:

- a `<details>` without `open` renders only its first `<summary>` child
  (`bl-74a6`);
- a **fallback-content element** paints **none** of its children, which HTML
  defines as content for a UA that does not implement the element
  (`tags::renders_children`: `<video>`, `<audio>`, `<iframe>`, `<canvas>`;
  `bl-0f83`, `bl-e79a`).

Neither is author-overridable, because the box the UA skips is the parent's —
`<details>`'s `::details-content`, the element's replaced box — not the child's,
and frot has no anonymous boxes to give the child one. Text nodes carry it too:
`Styles` is parallel to the whole arena, so
`<details><summary>Q</summary>A</details>` drops the `A` with everything else.

### 2.1 Two structural queries, because `<canvas>` splits them (`bl-e79a`)

"Not painted" and "not in the accessibility tree" were one fact until `<canvas>`
was measured. HTML makes canvas fallback content the element's **accessible
sub-tree**: Chrome 139 headless at 1280×720 gives `<canvas>x</canvas>` zero
`getClientRects()` and no `innerText`, and still exposes a live
`StaticText "x"` in `Accessibility.getFullAXTree`. Chrome does not model this as
`display:none` either — the fallback computes `display:block`,
`visibility:visible`, and simply generates no box. So `dom/conceal.rs` carries
two queries over one tag table:

| query | means | read by |
|---|---|---|
| `Document::unpainted` | generates no box | `layout::renders`, `needs::not_rendered` |
| `Document::concealed` | unpainted **and** absent from the AX tree | `Document::ax_children`, `css::cascade::conceal` → `display:none` |

`concealed` is the strict subset; they differ on `<canvas>` alone. Canvas
fallback must stay out of the cascade's `display:none` precisely because
`ax::tree` prunes there, and pruning it would drop the sub-tree HTML says a
screen-reader user gets — the VISION §5 violation in the opposite direction from
emitting text nobody sees. The exception is confined to the tag table:
authored `display:none` inside canvas fallback still hides it from AX, in Chrome
and here alike, because that arrives through the cascade.

`layout::renders` is therefore the render-tree gate, and it sits **above the
element/text split** — the box the UA skips is the parent's, so a `<video>`'s or
`<canvas>`'s raw text is no more measurable than its markup. `views::bboxes`
reads the same predicate for an element's `text` field, so a replaced box is
never sized or captioned from copy nothing paints.

Neither half is a UA *stylesheet* declaration, so neither waits for a cascade:
the fallback half is a content-model fact and the `<details>` half is document
state. Both therefore hold in every recipe, which §2.2 is about.

Its block-level tag set is *the same list* `views::text.rs` already uses for
block breaks (`BLOCK_TAGS`) — extract it to one place so the two never drift
(single source of truth). `li` → `ListItem`; everything else → `Inline`. It is
not an HTML-only set: SVG `<text>`/`<foreignObject>` and the MathML elements
that carry text are in it too, on the computed `display` Chrome reports for them
(`block` and `block math`), which is the same fact both consumers want
(`bl-c0a4`, needs.md §4.2). `<option>` and `<optgroup>` joined it the same way
(`bl-66ed`): Chrome computes `block` for both in a collapsed `size=1` select, an
open `size=4` listbox, a `multiple` one, and outside any select at all, so it is
the tag's own display and not a fact about its parent — which is what stops
`<option>a</option><option>b</option>` extracting as the invented token `ab`.
`<select>` itself is not in the set; it computes `inline-block`.
The set was checked tag by tag against Chrome 158's computed `display` on
2026-11-22 (`bl-bccf`), which added `legend`, `center`, `dir`, `hgroup`,
`listing`, `menu`, `plaintext`, `search` and `xmp`; `thead`/`tbody`/`tfoot`
stay out (table row groups, whose rows already break the line).

**Computed by Phase 3 layout:**

| Display | Handling |
|---|---|
| `block`, `list-item`, `flow-root` | block flow (§ block) |
| `inline` | inline flow (§ inline) |
| `inline-block`, `inline-flex` | inline-level atomic box; contents laid out as block/flex |
| `flex` | flex container (§ flex) |
| `none` | no box; subtree skipped (already the `display_none` behavior) |
| `contents` | no box; the children are laid out in the parent's flow |
| `table-cell`, `table-row`, `table-row-group` (and `-header-` / `-footer-group`) | block flow; in `text` separated as Chrome's anonymous table boxes separate them — a tab after a cell another cell follows in its row, a line after a row element another row follows in its table, nothing else, and white space beside the run gone (`views/text/state.rs`; 2026-11-24, `bl-34f1`) |
| `grid`, `inline-grid` | laid out as `block` / `inline-block`, kept apart because a grid's children are grid items (below) |
| `inline list-item` | laid out as `inline`, kept apart because it is a `listitem` in `ax` whatever its tag (`bl-90c1`) |
| `table`, `inline-table` (and `<table>` itself) | laid out as `block` / `inline-block`, kept apart because neither is a container with a line of its own in `ax`: no paragraph for a `display:table` `<p>`, no group for a marked `<div>` (`bl-08c6`) |
| `table-column`, `table-column-group` | a block that paints none of its content: the content gets no box, no text, no AX node (`bl-9dec`) |

**Coerced (accepted, approximated):** a value frot has no algorithm for takes
the nearest box it has — nearest in *level* first, because the level is what
`text`, accessible names and the lineless-paragraph rule read:

| Input | Coerced to | Because |
|---|---|---|
| `table-caption`, `flow-root`, `-webkit-box`, `block ruby`, `block math` | block | table layout is a non-goal (§6); all block-level |
| `-webkit-inline-box` | inline-block | the same, inline-level: an atomic box on the line it is written in |
| `ruby`, `ruby-text`, `math` | inline | inline-level and not atomic (Chrome names `va<span style="display:ruby">vb</span>vc` "vavbvc") |
| the multi-keyword forms (`inline flex`, `flex inline`, `list-item block`, `inline flow list-item`, …) | their one-keyword twin | CSS Display 3 §2.5; the keywords in any order, each kind once |
| `initial`, `unset` | inline | the property's initial value; `display` is not inherited |
| `inherit` | the parent's computed `display` | measured: a `<p style="display:inherit">` in a `<span>` is inline |

**UA rules and blockification** (`bl-9dec`, Chrome 158, the end of
`display.html`). A `<dialog>` without `open` is `display: none` unless an
author rule says otherwise; an `<audio>` without `controls` is `display: none
!important` — no author rule renders it. A child of a flex or grid container
(`flex`, `inline-flex`, `grid`, `inline-grid`) is blockified as an
out-of-flow box is: a span in a flex computes `block`, an `inline-flex` child
`flex`, `contents` stays `contents`; so each item, and each run of bare text
between items, is a line of `text`. The children of a `contents` child are
items too, and so are the container's `::before` and `::after`; a
pseudo-element's `display: inherit` is its element's display (2026-11-24,
`bl-da9d`).

Coercion is deterministic and documented; it is not a silent failure (§6, honest
signals).

> **Superseded 2026-11-24 (`bl-34f1`).** The row groups were coerced to
> `table-row`, and `text` set a cell off from the cell just before it and a
> row from the row just before it; Chrome separates by the anonymous boxes
> around the run, so `<row>a</row><cell>b</cell>` is two lines and two row
> groups of bare text are one token.

> **Superseded 2026-11-24 (`bl-08c6`).** `table` was coerced to block and
> `inline-table` to inline-block; the `ax` view could then not tell a
> `display:table` `<p>` (no paragraph in Chrome 158) from a block one. They
> are computed now, and lay out as before.

> **Superseded 2026-11-22 (`bl-9dec`).** The coercion table sent `grid` to
> block, `inline-grid` to inline-block and the table-column values to a block
> that painted its content; it matched two-keyword forms outer-keyword first
> only and dropped `inherit`.

> **Superseded 2026-11-22 (`bl-e3a0`).** This table used to send every value
> outside the seven keywords — `contents`, `inline-grid`, `inline-table`,
> `table-*`, and anything unknown — to `block`. That was harmless while only
> layout read `display`; once `text` broke lines on it (`bl-fe2c`) it put
> `p<span style="display:contents">ct</span>q` on three lines where Chrome's
> `innerText` has `pctq`. Measured per value in Chrome 158 and held by the
> corpus page `display.html`:
>
> - **An invalid value is no declaration.** `display: run-in`, `bogus`,
>   `inline-list-item` are dropped when Chrome parses the sheet, so the valid
>   declaration they would have beaten wins (`display: inline-block; display:
>   bogus` is an inline-block) and, with none, the tag's own display stands.
>   `Display::parse` answers `None` and the cascade passes over it.
>   `display: revert` is valid and asks for exactly that UA value.
> - **`contents` is no box.** No line break in `text`, no entry in `bboxes`
>   (Chrome answers no client rect), no paragraph for a `<p>`; its children
>   are stacked or flowed where it stands, and a block inside it is a
>   block-level child of its parent. A name still spaces it off (Chrome names
>   `sa<span style="display:contents">sb</span>sc` "sa sb sc"). Out of flow it
>   stays `contents`.
> - **A table part is on no line of its own.** `innerText` writes a tab after
>   a cell that another cell follows and a newline after a row that another
>   row follows, and nothing around either: `ia<span cell>ib</span><span
>   cell>ic</span>id` is `iaib<TAB>icid`. frot writes a space and a line
>   break. "Follows" means nothing but white space lies between — text, any
>   other element, or the end of the enclosing element ends it. Not even a
>   `<p>` breaks a line as a cell or a row. Layout still stacks a part as a
>   block, a name still spaces it off, and out of flow it is a block.
>   The *tags* `<tr>`, `<td>`, `<th>` keep their UA `block` (`tags::BLOCK_TAGS`):
>   inside a `<table>` the two rules give the same tokens.

**Blockified (`bl-346e`).** A box taken out of flow — `position: absolute |
fixed`, or a `float` other than `none` — computes a block-level `display`, as
CSS Display §2.7 says and Chrome 158 reports: `inline` and `inline-block`
become `block`, `inline-flex` becomes `flex`. The cascade applies it to
elements and to `::before`/`::after` alike, and keeps the fact itself
(`Styles::out_of_flow`) beside the display it produced. It is what puts an
absolutely positioned label on its own line in `text` and spaces it off in an
accessible name. Layout still places the box in normal flow (§6): only its
`display` changed.

### 2.2 Accessors, not remembered checks (`bl-0aaf`, `bl-d470`)

`bl-0f83` claimed the fallback rule "holds in every recipe" on the strength of
the views' skip sets. It did not, in three places, and each was invisible under
`--css` because the cascade spelled the same fact a second time as
`display:none` — which those walks *did* check:

- `ax::tree` asked `concealed`; `ax::name::contents` (accname §2F) did not. So
  `<a><video>Sorry, your browser does not support embedded videos</video></a>`
  gave `link` a `null` name under `--css` and named it from the fallback prose
  without: the node cut from the tree, its text still naming the tree
  (`bl-0aaf`).
- `views::text` asked only the *tag* half and left the closed-`<details>` half
  to the cascade, so `<details><summary>Options</summary><p>body` emitted
  "Options\nbody" without `--css` and "Options" with it (`bl-d470`).

Three walks over one arena, each with its own idea of what was excluded. The
fix is not a fourth caller of the predicates. Each query gets an **accessor**
built from the same `keeps`, and every child traversal goes through one:

```
views::text::emit           ────► Document::painted_children ─► unpainted
ax::tree::build             ─┐
                             ├───► Document::ax_children     ─► concealed
ax::name::contents          ─┘
```

(Until 2026-11-20 the AX walk also reordered flex children; `bl-7430` removed
that, §5.) The predicates stay for the compound gates that glue this fact to a cascade fact
(`layout::renders`, `needs::not_rendered`, `css::cascade::conceal`), which are
not traversals and cannot forget a child they never iterate.

Three consequences follow, all of them subtractions:

- The `<details>` half is no longer cascade-gated for any *content* view.
  Chrome 139 agrees in both directions: `body.innerText` for a closed
  disclosure is its summary alone, and a link wrapping
  `<details><summary>SUMM</summary><p>SECRET2` is named "SUMM" with no AX node
  under it.
- Neither the §2F recursion nor `views::text` checks a *text* node for
  hiddenness any more. Neither can reach a hidden one: a hidden element returns
  above it, and a swallowed one never comes out of an accessor.
- `views::text` no longer reads `tags::renders_children` at all — the fallback
  skip it used to keep locally is the accessor's job now.

### 2.3 Which recipes each rule holds in

The claim that needed correcting twice, stated once, for all five rules:

| rule | kind | holds without `--css`? |
|---|---|---|
| `[hidden]` attribute | UA *stylesheet* declaration, author-overridable | **no** — it is a cascade rule, and `--css` is what "apply CSS" means. `needs` is the exception: it reads the attribute directly, because a starved-page verdict must not turn on the recipe |
| `<datalist>` | UA *stylesheet* declaration, author-overridable | **no** — same reason, and measured to be a declaration rather than a structure (`bl-66ed`): `datalist { display: block }` makes Chrome paint the suggestions, put them in `innerText`, and stop ignoring them in the AX tree. So without `--css` frot's `text`/`ax` carry the suggestion list |
| closed `<details>` | document **state**, structural | yes, everywhere |
| media/`<iframe>` fallback | **content model**, structural | yes, everywhere |
| `<canvas>` fallback | content model, structural, **paint only** | yes, everywhere — dropped from `text`/`bboxes`/`needs`; its *elements* are kept in `ax`, in either recipe (§2.1) — bare fallback text surfaces in no view, because `ax` has no text nodes (`fidelity.md` §3.3) |

The rule of thumb the accessors enforce: a *declaration* needs the cascade; a
*structure* does not. The recipe decides how a fact was computed, never which
content it covers.

### 2.4 The `<select>` subtree is not concealment (`bl-66ed`)

`<option>` fusing into one token looked like a missing separator and could have
been a missing *concealment* — a collapsed select paints one option, so the
other options might have belonged with `<video>`'s prose. Measured in Chrome
139, they do not, and the subtree splits into three separate facts:

- **A block break, not a rule about the parent.** `<option>`/`<optgroup>`
  compute `display: block` everywhere, including in a plain `<div>`. That is
  the whole text-channel defect, and it lives in `BLOCK_TAGS` (§2).
- **`<datalist>` is a declaration**, so it is a cascade rule and a §2.3 row —
  not a structure, on the measured author override.
- **A collapsed select's contents get no box — a layout-only fact, keyed on the
  select's mode** (`bl-2932`, 2026-11-20; supersedes the residual this bullet
  first declared, quoted below). Chrome gives everything inside a *menu list*
  (the collapsed drop-down) zero client rects while `innerText` still lists
  every option and the AX tree still exposes every one; a *list box* gives
  them real boxes. So the fact is "no box, still in text, still in AX" — an
  answer `unpainted`/`concealed` cannot spell, because `text` and `ax` read
  those. It therefore lives in layout alone: `layout::renders` also asks
  `layout/select.rs` whether the node's parent is a menu-list `<select>`. The
  mode itself is `Element::list_box` (`src/dom/select.rs`), read by layout and
  by the AX role (`listbox`/`combobox`), measured in Chrome 158:

  | `multiple` | `size` | mode |
  |---|---|---|
  | no | absent, invalid, 0 or 1 | menu list |
  | no | 2 or more | list box |
  | yes | exactly 1 | menu list |
  | yes | anything else | list box |

  `size` follows HTML's non-negative-integer rules (`" 4 "`, `+3`, `2abc` are
  list boxes; `x`, `-2`, `1.5` and an overflowing value are not above 1).
  `<optgroup>`, `<hr>` and any other descendant go with the options. Author
  `display` on the select or its options does not change the mode. The select
  itself keeps its box; with no measured content it is a zero-size control
  box, like `<input>`.

  *Superseded text (2026-08-12):* "The collapsed select's missing option boxes
  are a declared residual, not a third structural query. … frot has no UA
  widget rendering to model the popup with, and VISION holds the not-a-browser
  line; it lays the options out in flow in both modes, which is right for the
  listbox and an over-report of paint for the collapsed one."
- The **`<optgroup label>` / `<option label>` accessible name** is a fourth
  fact, in a fourth home (`ax::name`), and was not this section's: Chrome names
  the `group`/`option` from the attribute and frot did not — filed as `bl-4093`
  and fixed there, since `innerText` carries neither and the text channel
  agrees. It turned out to be two rows in the existing native-name table, not a
  mechanism: the `label` attribute is an HTML-AAM *name from author* source in
  the same family as `alt` on `<img>`, so it sits below `aria-label` /
  `aria-labelledby` and above `title` (all four orderings measured). One
  measured difference from `alt` earns its own line: `label=""` is **not** the
  empty alternative — HTML defines an option's label as the attribute "if there
  is one and its value is not the empty string", otherwise the element's text,
  and Chrome agrees for both tags. The same one fact answers what an embedded
  `<select>` *says* when it stands in for a control: its selected option's
  label, not its text (`<button>Choose <select><option label=X>y</option>
  </select></button>` is named "Choose X"). Measuring it also turned up a
  *fifth* fact, again in its own home and again filed rather than smuggled in:
  `aria-labelledby` pointing straight at such an element read its contents and
  never its own alternative, so it descended past the group into the option —
  accname §2B applied to the one node rule 2F was exempt from. Fixed in
  `bl-0482`, and it was one mechanism doing two jobs, not a missing case: the
  cycle guard was seeded with the target, which also happened to spell "do not
  read this node's own alternative". Separating them leaves `name/contents.rs`
  with **three doors and one recursion** — contents (children only, for a
  name-from-contents role), element (the node itself, for a `<label>` or a
  `<legend>`), reference (the same, minus the two steps §2A/§2B exempt a
  *directly referenced* node from: it is read even when hidden, and its own
  `aria-labelledby` is not followed). All three doors and both exemptions are
  measured against Chrome 139. (A fourth door joined in `bl-fd85`: descendant —
  one node read exactly as the contents door reads each child, which is how a
  `<table>` reads its `<caption>`.)
- The **`title` attribute** was the last divergence there and is a *sixth*
  fact, fixed in `bl-d8ff`. It is not a row in the alternative table but a
  third rule on the same axis, and the axis is what 33 more measured cases
  settle: `title` is read at the node a name computation is *about* — the
  element itself, and equally a `<label>` or a `<legend>`, which stand in that
  place for their control — and at every node inside an `aria-labelledby`
  reference, but never at a descendant read only for its contribution.
  `<div role=button>A<span title=T></span>B</div>` is "AB", not "A T B", while
  `<span id=t><span title=T></span></span>` names its referrer "T". Since no
  two of the three positional rules agree on every position, the axis takes
  four states, not three, and is one documented table in
  `name/contents/walk.rs`:

  | reached | reads `title` §2I | reads a hidden node §2A | follows `aria-labelledby` §2B |
  |---|---|---|---|
  | subject — the node being named (`<label>`, `<legend>`) | yes | no | yes |
  | contents — a descendant, in the §2F recursion | no | no | yes |
  | target — the node a reference names directly | yes | yes | no |
  | under a target | yes | no | no |

  Two details earn their line. `title` is the *last* step wherever it applies,
  so it never disturbs `bl-4093`'s ordering (re-measured: `aria-label` >
  `label` attribute > `title`, and an unlabelled `<optgroup title>` is named by
  it). And "said nothing" is a test of the text, not of whether a source
  matched: `<img alt="" title=T>` is "T", because the empty alternative is
  still nothing said. (That is the image read *inside* a name. Its own name
  is "": `title` does not follow an `alt` that says nothing at the node
  itself — 2026-11-23, `bl-e88d`, `ax/name.rs` `title_names`.)

  Which *roles* `title` names is a separate fact (2026-11-23, `bl-84fc`,
  Chrome 158): never a `paragraph`, `term`, `definition`, `code`, `emphasis`,
  `strong`, `mark`, `insertion`, `deletion`, `subscript`, `superscript` or
  `time` — `<p title=T>text</p>` is `paragraph ""` — nor a `<caption>`; every
  other role measured is named by it (`ax/name.rs` `UNTITLED`).

  After `title` comes a text field's **placeholder** (2026-11-24, `bl-2d76`,
  Chrome 158): `<input placeholder=P>` — every type that takes one
  (`css::takes_placeholder`: not the date/time types, `range`, `color`,
  `checkbox`, `radio`, `file`, `hidden` or the buttons) — and `<textarea
  placeholder=P>` are named "P"; a label and `title` outrank it, and it
  outranks `aria-placeholder`, which also names an ARIA `textbox` or
  `searchbox`. Inside a name, an embedded field with no value says its own
  name — label, `title`, placeholder — so `a<input placeholder=P>c` is
  "a P c" (`ax/name/contents.rs` `unfilled`).

- **What a descendant gives** (2026-11-23, `bl-d94b`, Chrome 158). Inside a
  name, a descendant whose role does not name from its contents — a
  container (`group` written by the author, `figure`, `article`, `dialog`,
  `toolbar`, `grid`, `menu`, …), a composite control (`combobox`,
  `listbox`, `tree`, `radiogroup`, `tablist`), `img`, `status`,
  `progressbar`, `separator` — gives its own author name and nothing of its
  contents; a `<fieldset>` gives its legend. A native `group` that is an
  open `<details>`, an `<optgroup>` or an SVG `<g>` still gives its
  contents. Range widgets say their value (`aria-valuetext`,
  `aria-valuenow`, else a slider's midpoint or a spinbutton's 0), and an
  input button its default label ("Submit", "Reset"), which also names the
  button itself (`ax/name/contents/native.rs` `OPAQUE`, `range_value`,
  `input_alternative`).

- **Residual: what is inside a `display:none` SVG `<g>`** (2026-11-24,
  `bl-1177`, Mark: do not follow Chrome). Chrome 158 (`bl-b3db`) still
  exposes it: `<svg aria-label=s><g style="display:none"><text>x</text></g></svg>`
  is `graphics-document` with the text in the tree, and a titled `<circle>` or
  `<g>` inside the hidden `<g>` keeps its node — though `display:none` on the
  `<text>`, an `<a>` or a `<foreignObject>` itself does hide it. Nothing inside
  that `<g>` is painted. frot cuts the subtree at the `<g>` (the `svg` is an
  `img`, `ax/role/svg.rs`): following Chrome would put unpainted content in
  `ax`, the class of defect the fidelity oracle exists to remove
  (`fidelity.md` §1). No corpus page shows it; a page that ever does gets a
  ledger `Residual` row citing this paragraph, not a fix.

- **Residual: browser UI strings are not page content** (2026-11-24,
  `bl-a510`, Mark: do not match Chrome). Chrome 158 names `<input
  type=file>` "Choose File" and reads it as "Choose File: No file chosen"
  inside a name, and a `<video>`/`<audio>` gives "Unable to play media."
  (Firefox says "Browse…" / "No file selected." instead). These strings come
  from the browser's own user-agent shadow tree, in its UI language — none of
  them is in the page. frot gives the file input an empty value (so
  `<h2>a<input type=file>c</h2>` is "a c") and the media element nothing
  ("ac"): matching one browser would pin frot to that browser's locale and
  UI. No corpus page shows it (the fidelity projection already splices
  UA-shadow nodes, `fidelity.md` §3.1); a page that ever does gets a ledger
  `Residual` row citing this paragraph.

## 3. "On-demand" — the exact trigger

VISION: "Layout runs implicitly when something needs geometry … Outside that,
it is skipped entirely." There is no `--layout` flag. Mechanically, `run.rs`
`build_payload` decides per view whether to build a `Layout`:

| View | Builds layout? |
|---|---|
| `bboxes` | **always** — its output *is* geometry |
| `ax`, `dom`, `text`, `links`, `forms`, `meta` | never |

- **`bboxes`** always forces layout, computing a `Styles` first from whatever
  sheets are available (author + external under `--css`; UA-implicit + inline
  `style=` without it). So `--out bboxes` runs the cascade even without
  `--css`: geometry needs `display`, and `display` comes from the cascade. This
  also replaces the Phase-2.5 stub (bl-957a) that returns a usage error for
  `bboxes` until Phase 3 lands.
- **`ax` never builds layout** (superseded 2026-11-20, `bl-7430`). As first
  built, `ax` under `--css` forced layout so flex `order`/`*-reverse` could
  reorder AX children. Chrome's AX tree does not do that (§5), so the trigger
  is gone and `bboxes` is the only view that pays for layout.
- **JS reading geometry** (`offsetWidth`, …) is the third trigger named by
  VISION; it is **Phase 4**, out of scope here, noted so the mechanism composes:
  JS geometry gets its own `Layout`; no view inherits it.

`build_payload` builds the `Layout` inside its `bboxes` arm; every view stays a
pure function of `(doc, styles?)`.

## 4. Viewport convention

- **Width: 1280px, hard-coded constant.** Load-bearing (inline flow line-breaks
  against it; block widths derive from it). 1280 is a common desktop breakpoint
  and ARCHITECTURE's own worked example.
- **Height: unbounded.** Phase 3 lays out the full document flow; there is no
  fold logic, so viewport height is not an input.
- **Not configurable.** No `--viewport`/`--width` flag. New flags are a smell,
  and a width knob is exactly the parameter-schema growth VISION's non-goals
  discipline warns against. The value of `bboxes` is *relative* structure and
  reading order, which are largely width-insensitive. The 1280 constant lives in
  the layout capability, deletable without touching the core (severability). See
  OQ-2 for when a width flag would be justified.

## 5. Reading order — `bboxes` only; `ax` stays in DOM order

**Superseded 2026-11-20 (`bl-7430`, Mark's ruling: match Chrome).** This
section first specified an *AX reading-order refinement*: under `--css`, a flex
container emitted its AX children in visual order. Measured against Chrome 156
(`getFullAXTree`, fixture `flex.html`): with `order:2`/`order:1` the links stay
"source first", "source second"; under `flex-direction: row-reverse` the
buttons stay one/two/three. Chrome's AX tree is in DOM order whatever flex
does, so frot's is too, in both recipes, and `ax::ax_tree` takes no `Layout`.

What remains is the reorder primitive and its one consumer:

- **`child_order` rule** (the whole reorder surface in P3): sort a flex
  container's in-flow children by `(order value, source index)`; if
  `flex-direction` is `row-reverse`/`column-reverse`, reverse the result.
  *(2026-11-24, `bl-1b08`: a `display:contents` child is not an item — its
  own children are, recursively, sorted with the rest and placed as items;
  Chrome 158, `tests/fixtures/fidelity/flexcontents.html`.)*
- **`--out bboxes`** walks a flex container's children in `child_order`, so its
  array is in visual reading order (§7). The fidelity oracle compares only
  which elements paint on that channel, not their order (`fidelity.md` §3.1),
  so this is frot's declared model, not a Chrome-measured fact.

## 6. Non-goals and the honesty story

Phase 3 is block + inline + basic flex, "enough to compute reading order and
reasonable bounding boxes" (VISION). Explicitly **out of scope**, each coerced to
in-flow block/inline so the page still lays out approximately:

- **Floats** (`float`) — laid out in normal flow; no float shapes, no text wrap
  around them.
- **Positioning** (`position: absolute|fixed|sticky|relative`) — laid out as
  `static`; `top/left/right/bottom` and relative offsets ignored. The computed
  `position` is known all the same and answers `offsetParent` (§6.1).
- **CSS Grid** (`display:grid`) — laid out as a block (`inline-grid` as an
  inline-block, §2); its items are blockified, nothing more.
- **Tables as layout** (`display:table*`, the table sizing algorithm) — coerced
  to block; cells stack as blocks. (Complements, but is separate from, the AX
  layout-table demotion in Phase 2.5 / bl-ab78.)
- **Basic flex is basic:** `flex-wrap` (single-line only), `flex-grow/shrink/
  basis` fine resolution, `justify-content`/`align-*` precise placement, and
  `gap` are minimal or ignored. Flex computes ordering (§5) + crude main-axis
  placement, not exact item sizing.
- **Box model & typography:** no loaded fonts / real font metrics (see inline
  metrics below), no margin/border/padding widths, no `box-sizing`, no margin
  collapsing, no `overflow`/scroll, no `z-index` stacking, no `transform`/`zoom`,
  no multi-column, no `writing-mode`/vertical text, no bidi/RTL reordering.
- **`@media`** width/height/orientation/screen queries — width and height in
  range syntax too (`width >= 1000px`, `bl-455a`) — are evaluated against the
  fixed 1280×720 (landscape) viewport (`src/css/media.rs` — the same evaluator
  JS `matchMedia` delegates to), so responsive rules apply as a 1280px browser
  would; unknown features (`prefers-*`, …) conservatively never match.
  **`@supports`** (and other conditional groups) remain out of the CSS engine.

**Inline metrics** are a deliberate, documented approximation: no font is
loaded. Text advances at a fixed rate — default font-size 16px, ~0.5em average
glyph advance (8px), line-height 1.25 (20px) — as named constants, with greedy
word-boundary line-breaking against the viewport width. Boxes are therefore
**structural estimates, not pixel truth.**

**Generated content is inline content** (bl-6fcb). `--css` capability model:
computed `::before`/`::after` content propagates to *all* subsequent outputs, so
it must reach layout too — an icon span whose whole content is
`::before{content:"\e609"}` has a real box in a browser, and the inline content
after it is displaced by it. The rule is a reframe, not a special case: the
computed generated string is tokenized by the *same* tokenizer as a text child
(`src/layout/inline.rs`), at the position a browser puts it — `::before` ahead of
the element's children, `::after` behind them — so it wraps, advances the line
cursor, and unions into the originating element's rect and its inline ancestors'
exactly like text. Consequences, all of them inherited rather than invented:

- A pseudo with `display:none` computes no string in the cascade, so it
  contributes no geometry — no layout-side check.
- `attr()` content re-tokenizes whenever the tables are recomputed, so a
  post-`--js` attribute change moves the geometry (js.md §8's per-generation
  cache) with no extra mechanism.
- Generated content on a container that *also* has block-level children is
  dropped, exactly as a stray text child in that position is: Phase 3 promotes no
  anonymous block boxes (§1). Same gap, same reason, for both.
- Widths stay estimates: the glyph advance is the same 8px, so an icon glyph is
  8px wide here where a browser's font gives it ~21px.

**One coordinate space, composed on both axes** (bl-2161). Every rect in the
table is in viewport coordinates; there is no local/absolute distinction to get
wrong at a boundary, because a nested pass never *returns* local coordinates.
Concretely: inline line-breaking works in block-local coordinates (`x = 0` means
"line start", and the wrap test is against the content width), and the containing
block's content origin is composed onto a fragment at the moment it becomes a
`Rect` — on `x` exactly as on `y`. The consequences are invariants, not extra
mechanism:

- **A box never starts before its containing box's origin on either axis.**
  Composition only translates right and down (no floats, no negative margins, no
  RTL — all §6 non-goals), so `child.x >= container.x` and `child.y >=
  container.y` hold for every descendant. Boxes may still extend *past* a
  container's far edge: an over-long word overflows its block. It is an origin
  invariant, not a containment one.
- **An element that renders no word still has a position.** Its placeholder is
  the empty box `{x, y, 0, 0}` at its containing block's content origin, not a
  zero-size box at the viewport origin — an icon `<i>` whose content is all
  border/background is honestly "here, with no measurable extent" rather than
  falsely at `(0, 0)`. Widths are estimates (see the inline metrics above); the
  origin is not.

**The needs/error story (VISION principle 5).** frot must never "silently
produce a degraded result that looks complete." For layout the honest posture is:

- **No `needs: ["layout"]` signal in Phase 3.** Unlike the SPA-shell heuristic
  (`needs-js` fires on a *detectably* empty impression), "this page uses grid /
  absolute positioning" is not a clean binary — flow layout still yields *a*
  reading order and *approximate* boxes. Emitting `needs-layout` on any coerced
  display would be noise. Honesty is instead served by (a) this document's
  stable, published approximation contract — `bboxes` is flow layout with
  estimated metrics, and it says so — and (b) a *reserved* `NeedsKind::Layout`
  slot, built only if a future detector can cleanly flag a page as
  unrenderable-without-grid/absolute (mirroring the dormant `NeedsKind::Css`).
  Recommended default: don't build the detector now (OQ-3).
- We do **not** add an envelope field counting coerced elements — that is
  schema growth for a fact the documented coercion table already makes
  deterministic. (Considered and rejected.)

### 6.1 Offset parents (`bl-a111`, 2026-12-20)

`offsetParent` is the ancestor an element's `offsetTop`/`offsetLeft` are
measured from. jQuery's `position()`, Popper and scroll helpers walk the chain;
frot answered `undefined`.

*Positioned*: computed `position` is not `static`.
*Containing block*: the box an absolutely positioned box would be placed in.
*Fixed containing block*: the same for a `position: fixed` box — normally the
viewport, but a transformed or filtered ancestor captures it.

**What it took.** The cascade knew one lumped fact, "absolute or fixed"
(`Flow::Positioned`), kept only to say a box is out of flow. It could not tell
`relative` from `static`, so every child of a `position: relative` container
would have answered `<body>`. The lump is gone, not joined by a second one:

- `ComputedStyle::position` is the computed keyword (`static`, `relative`,
  `absolute`, `fixed`, `sticky`). "Out of flow" is now derived from it and from
  `floated` where it is asked (`Styles::out_of_flow`); nothing stores it.
- `ComputedStyle::containing` is what the properties *other than* `position`
  make of the box: `None`, `Absolute` or `Fixed` — an ordered scale, "which
  absolutely positioned descendants this box contains".
- `Styles::containing(id)` is the whole answer, derived: the larger of that and
  what `position` gives (`Absolute` for any positioned box).
- `layout::offset_parent(doc, styles, layout, id)` is a query over the three
  tables. Nothing about offset parents is stored anywhere.

**The rule, in the order it runs** (`src/layout/offset.rs`):

1. No box (`display: none` on it or an ancestor, `display: contents`, detached,
   unslotted, the contents of a collapsed `<select>`, `<head>`'s) → `null`.
2. An HTML `<body>` → `null`.
3. Climb the shadow-including ancestors — parent, and from a shadow root to its
   host; a slotted element therefore never sees the shadow tree it is slotted
   into. The first ancestor **with a box** wins if any of:
   - it contains what the element would be: `Styles::containing` is at least
     `Absolute` — or at least `Fixed`, when the element is `position: fixed`;
   - it is `<body>`, and the element is not `fixed`;
   - it is an HTML `<td>`, `<th>` or `<table>`, and the element is itself no
     containing block (`Styles::containing` is `None`).
4. Nothing won → `null`. That is `<html>`, and a `fixed` box nothing captures.

**What makes a containing block** — every row measured on Firefox 153.0esr
through `offsetParent`, by which box a child or a `fixed` grandchild reports:

| property | `containing` | on an inline box |
|---|---|---|
| `position` not `static` | `Absolute` | yes |
| `will-change: position` | `Absolute` | yes |
| `filter`, `-webkit-filter`, `backdrop-filter` not `none`; `will-change` naming `filter` or `backdrop-filter` | `Fixed` | yes |
| `transform` (`-webkit-`, `-moz-`), `translate`, `rotate`, `scale`, `perspective` (`-webkit-`), `offset-path` not `none` | `Fixed` | no |
| `transform-style: preserve-3d` (`-webkit-`) | `Fixed` | no |
| `contain` naming `layout`, `paint`, `strict` or `content` | `Fixed` | no |
| `content-visibility: auto` or `hidden` | `Fixed` | no |
| `will-change` naming `transform` (`-webkit-`, `-moz-`), `translate`, `rotate`, `scale`, `perspective`, `offset-path`, `transform-style` or `contain` | `Fixed` | no |

Measured to do nothing: `contain: size | style | inline-size`,
`container-type`, `opacity`, `overflow`, `isolation`, `mix-blend-mode`,
`clip-path`, `mask`, `zoom`, `display: flex`, `visibility: hidden`,
`-webkit-backdrop-filter`, `position: -webkit-sticky`, and `will-change` naming
`opacity`, `top`, `scroll-position` or `content-visibility`. An identity
transform (`translateX(0)`) counts; `transform: none` does not. CSS tables
(`display: table-cell`) are not offset parents; only the three HTML tags are.

**Offsets.** `offsetTop`/`offsetLeft` are the box's origin minus the offset
parent's origin — the viewport's when it is `null`. `offsetWidth`/`offsetHeight`
and `getBoundingClientRect` are unchanged. `--out bboxes` is unchanged: no box
moved.

**What this does not make true.** Layout still *places* nothing by `position`
(§6): a `relative` box is not shifted, a `sticky` one never sticks, an
`absolute` or `fixed` box stays in flow at its static position and takes room.
So the offset parent is Firefox's, and the offset from it is right exactly
where frot's flow is right. Containing-block *resolution* — placing an absolute
box inside its containing block — was weighed and left out: it needs `top`,
`left`, `right`, `bottom`, `width`, `height` and the margins, none of which the
cascade computes (§6 "Box model"), so there is nothing to place a box *with*.
It is the box model's ball, not this one's.

Pinned by `src/js/tests/offsetparent/`: Firefox 153.0esr's `offsetParent` for
317 elements and its `offsetTop`/`offsetLeft` for 196 of them. Declared there,
not matched:

- An absolutely positioned child of `<html>` (not of `<body>`) answers `null`;
  Firefox falls back to `<body>`.
- A value Firefox drops as invalid (`transform: bogus`) still counts for every
  property but `position`, whose keywords are checked. The cascade resolves no
  `var()`, so `transform: var(--x)` counts whatever `--x` holds.
- `inherit` on the properties in the table (not on `position`) computes as off.
- `<td>`, `<th>` and `<table>` are told by tag alone; Firefox also wants the
  box to be a table cell or table, so `td { display: block }` is not one there.
- Offsets inside a table, of an inline box, and of or after an absolutely
  positioned box differ as §6 says they will.

## 7. `bboxes` output shape

`--out bboxes` returns a **flat array in reading order**, one entry per rendered
element that generates a box (`display:none` omitted; `visibility:hidden`
included — it occupies space and has geometry, though the `ax` view drops it):

```json
[
  { "i": 12, "tag": "h1", "rect": { "x": 0, "y": 0, "w": 1280, "h": 40 },
    "text": "Welcome" },
  { "i": 15, "tag": "p",  "rect": { "x": 0, "y": 40, "w": 1280, "h": 60 },
    "text": "Body copy…" }
]
```

- **Flat, not nested.** Nesting/structure is the `dom`/`ax` job; `bboxes` is
  geometry + order. A flat list is trivially sortable/filterable (machine-first).
- **`i`** = source-order index — the stable cross-view correlation handle back to
  `dom`/`ax` (arena `NodeId` is an internal detail; a source index is
  reproducible and view-agnostic).
- **`text`** = the element's own normalized direct text (or `null`), a
  lightweight legibility label so the list reads without cross-referencing.
- **Order** = the refined reading order (§5), so the array *is* the reading
  order plus geometry in one view.

## 8. Decomposition (proposed subtasks for bl-4cb4)

**Status: all eight shipped — Phase 3 landed (2026-07).**

Proposals only — the dispatcher files these; this doc does not run `bl create`.
Each is self-contained. All inherit bl-4cb4's gate (blocked on the Phase-2.5
epic bl-2a9e + this design bl-6077).

1. **Compute `display` in the cascade** — extend `css::ComputedStyle` with a
   `Display` enum (author rule ∨ UA implicit-by-tag), re-express `display_none`
   as the `== None` query, share the block-tag set with `views::text.rs`. No
   behavior change to existing views. *Dep: none — foundational.*
2. **Layout side table + box-tree scaffold** — new `src/layout/`: `Rect`,
   `Layout` (`NodeId`-keyed), the 1280px viewport constant, and the box-tree
   derivation that maps computed display → box kind and applies the §2/§6
   coercions. Placeholder zero rects. *Dep: 1.*
3. **Block flow geometry** — vertical stacking of block-level boxes; width from
   containing block, height from in-flow children; seeds the viewport width.
   *Dep: 2.*
4. **Inline flow + approximate text metrics** — greedy line-breaking with the
   fixed-advance constants (§6); inline box rects = union of line fragments;
   block heights driven by inline content. *Dep: 3.*
5. **Basic flex** — single-line main-axis placement along `flex-direction`,
   item ordering by `order`, crude content-based sizing; expose `child_order`.
   Wrap/grow/shrink/justify/align out. *Dep: 3 (content sizing benefits from 4).*
6. **`--out bboxes` view** — `src/views/bboxes.rs`: the §7 flat reading-order
   array; wire `run.rs` to always build `Layout` (+ a `Styles`) for `bboxes`,
   replacing the bl-957a usage-error stub. Golden-fixture tests. *Dep: 2–3 min;
   4–5 for fidelity.*
7. **AX reading-order refinement** — thread `Option<&Layout>` through
   `ax::ax_tree`/`build`; flex containers emit `child_order`; `run.rs` builds
   `Layout` for `ax` when `--css` is set. Unchanged when layout absent.
   (Built, then removed 2026-11-20 by `bl-7430`: §5.)
   *Dep: 5 + 1.*
8. **Docs/README fidelity pass** — mark Phase 3 landed; document the `bboxes`
   shape, the 1280 viewport constant, and the approximation/non-goal contract in
   README "Where it stands" + ARCHITECTURE (honest-signals). *Dep: 6, 7.*

## 9. Open questions (with recommended defaults)

- **OQ-1 — gate `ax`-triggers-layout on "page actually has a flex container"?**
  Moot since 2026-11-20: `ax` no longer triggers layout at all (§5, `bl-7430`).
- **OQ-2 — ever add a viewport-width flag?** Recommended: **no**, until a
  concrete multi-width need (e.g. responsive-breakpoint testing) is filed. Ship
  the 1280 constant; a flag then is a justified capability, not speculative
  schema growth.
- **OQ-3 — a coarse `needs: ["layout"]` heuristic for grid/absolute-dependent
  pages?** Recommended: **no.** Reserve `NeedsKind::Layout` as a dormant slot
  (as `NeedsKind::Css` is today); build a detector only if one can flag
  unrenderable-without-X as cleanly as the SPA-shell heuristic does for JS.
