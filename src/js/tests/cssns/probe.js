// CSS namespace probe (bl-07bb): run on Firefox 153.0esr (identity.md §3.19 rig) over
// cssns/page.html, its answers kept verbatim in firefox153.json.
var out = {};
var t = function (k, f) { try { var v = f(); out[k] = v === undefined ? 'undefined' : v; } catch (e) { out[k] = 'THROW ' + e.name + ': ' + e.message; } };
var names = function (o) { return Object.getOwnPropertyNames(o).join(' '); };
var desc = function (o, k) { var d = Object.getOwnPropertyDescriptor(o, k); return d ? Object.keys(d).map(function (x) { var v = d[x]; return x + '=' + (typeof v === 'function' ? v.name : String(v)); }).join(' ') : 'none'; };
t('type', function () { return typeof CSS + ' ' + String(CSS); });
t('proto', function () { return Object.getPrototypeOf(CSS) === Object.prototype; });
t('win', function () { return desc(window, 'CSS'); });
t('own', function () { return names(CSS); });
t('tag', function () { return desc(CSS, Symbol.toStringTag); });
t('new', function () { return new CSS(); });
t('call', function () { return CSS(); });
['supports', 'escape', 'registerProperty'].forEach(function (m) {
  t('d ' + m, function () { return desc(CSS, m) + ' len=' + CSS[m].length + ' ' + String(CSS[m]); });
  t('new ' + m, function () { return new CSS[m]('a'); });
});
t('d highlights', function () { var d = Object.getOwnPropertyDescriptor(CSS, 'highlights'); return desc(CSS, 'highlights') + ' ' + String(d.get) + ' ' + d.get.length; });
t('hl same', function () { return CSS.highlights === CSS.highlights; });
t('hl tag', function () { return Object.prototype.toString.call(CSS.highlights); });
// escape
var E = ['', 'a', 'A-z_09', '1a', '-1a', '-', '--', '-a', '_', '\0', '\0x', 'a\u0001b', '\u007f', '\u0080', 'é', '😀', '\ud800', 'a b', 'a.b', '#id', '"q"', "'q'", '\\', 'a\n', '9', '-9', '--9', '\t', '\u001f', '~!@$%^&*()+=,./;:<>?[]{}|`'];
// Surrogates as <hex> code units, so the capture is valid UTF-8 JSON.
var units = function (r) { return r.replace(/[\ud800-\udfff]/g, function (c) { return '<' + c.charCodeAt(0).toString(16) + '>'; }); };
E.forEach(function (s, i) { t('esc' + i, function () { return units(CSS.escape(s)); }); });
t('esc num', function () { return CSS.escape(12); });
t('esc null', function () { return CSS.escape(null); });
t('esc undef', function () { return CSS.escape(undefined); });
t('esc obj', function () { return CSS.escape({ toString: function () { return '1x'; } }); });
t('esc none', function () { return CSS.escape(); });
t('esc sym', function () { return CSS.escape(Symbol('x')); });
// supports(property, value)
var D = [
  ['display', 'grid'], ['display', 'GRID'], ['DISPLAY', 'grid'], ['display', 'contents'], ['display', 'flow-root'], ['display', '-webkit-box'],
  ['display', 'bogus'], ['display', 'block flow'], ['display', ' grid '], [' display', 'grid'], ['display', ''], ['display', '5'],
  ['position', 'sticky'], ['position', '-webkit-sticky'], ['gap', '1rem'], ['aspect-ratio', '16 / 9'], ['backdrop-filter', 'blur(2px)'],
  ['-webkit-backdrop-filter', 'blur(2px)'], ['color', 'oklch(70% 0.1 200)'], ['color', 'lab(50% 20 30)'], ['color', 'color-mix(in srgb, red, blue)'],
  ['color', 'bogus'], ['color', 'red'], ['color', 'RebeccaPurple'], ['color', 'currentcolor'], ['color', 'canvastext'], ['color', '#fff'],
  ['container-type', 'inline-size'], ['text-wrap', 'balance'], ['text-wrap', 'pretty'], ['height', '100dvh'], ['width', '10cqw'],
  ['width', '1px !important'], ['width', '1px;'], ['width', '1px'], ['width', 'auto'], ['width', 'bogus'], ['width', 'calc(1px + 2%)'],
  ['width', 'var(--x)'], ['width', '(1px'], ['width', '1px)'], ['width', '{1px}'], ['line-clamp', '2'], ['-webkit-line-clamp', '2'],
  ['animation-timeline', 'scroll()'], ['interpolate-size', 'allow-keywords'], ['text-size-adjust', 'none'], ['-webkit-text-size-adjust', 'none'],
  ['-webkit-font-smoothing', 'antialiased'], ['-moz-osx-font-smoothing', 'grayscale'], ['margin', '1px 2px 3px 4px'], ['margin', '1px 2px 3px 4px 5px'],
  ['font-display', 'swap'], ['bogus', '1'], ['--foo', ''], ['--foo', '  '], ['--X', 'anything {}'], ['--x', '1 !important'], ['--x', 'a;b'],
  ['--x', ')'], ['--', '1'], ['-', '1'], ['-webkit-appearance', 'none'], ['appearance', 'auto'], ['anchor-name', '--a'], ['field-sizing', 'content'],
  ['view-transition-name', 'hero'], ['font-family', 'Arial'], ['font-family', 'default'], ['font-family', 'inherit'], ['animation-name', 'none'],
  ['animation-name', 'default'], ['transition-property', 'opacity'], ['will-change', 'transform'], ['will-change', 'auto'], ['color', 'inherit'],
  ['color', 'revert-layer'], ['color', 'revert-rule'], ['color', 'INITIAL'], ['float', 'left'], ['float', 'inline-start'], ['overflow', 'clip'],
  ['overflow', 'overlay'], ['touch-action', 'manipulation'], ['user-select', 'none'], ['-webkit-user-select', 'none'], ['-moz-user-select', 'none'],
  ['scrollbar-width', 'thin'], ['scrollbar-gutter', 'stable'], ['content-visibility', 'auto'], ['contain', 'paint'], ['hyphens', 'auto'],
  ['mask-image', 'none'], ['-webkit-mask-image', 'none'], ['clip-path', 'inset(0)'], ['object-fit', 'cover'], ['inset', '0'], ['translate', '1px'],
  ['font-size', 'clamp(1rem, 2vw, 3rem)'], ['border', '1px solid red'], ['background', 'red'], ['grid-template-columns', 'subgrid'], ['all', 'unset'],
  ['color', '\\72 ed'], ['width', 'url(x)'], ['color', '"red"'], ['color', 'red,'], ['width', '1px/*c*/'], ['width', '/*c*/'], ['zoom', '1'],
];
D.forEach(function (d) { t('s ' + d[0] + ':' + d[1], function () { return CSS.supports(d[0], d[1]); }); });
t('s 3args', function () { return CSS.supports('display', 'grid', 'x'); });
t('s 0args', function () { return CSS.supports(); });
t('s null', function () { return CSS.supports(null); });
t('s undef', function () { return CSS.supports(undefined); });
t('s num', function () { return CSS.supports('opacity', 1); });
t('s sym', function () { return CSS.supports(Symbol('x')); });
// supports(condition)
var C = [
  '(display: grid)', 'display: grid', 'display:grid', ' (display: grid) ', '(display:grid)and (gap: 1px)', '(display: grid) and (gap: 1px)',
  '(display: grid) or (bogus: 1)', '(display: grid) and (bogus: 1)', '(display: grid) and not (bogus: 1)', 'not (bogus: 1)', 'not (display: grid)',
  'not(display:grid)', 'NOT (bogus: 1)', '(display: grid) AND (gap: 1px)', '(a: b) or (c: d) and (e: f)', '((display: grid) or (x: y)) and (gap: 1px)',
  '((display: grid))', '(not (bogus: 1))', 'bogus', '', '   ', '(bogus)', 'not (bogus)', '(bogus) or (display: grid)', 'func(x)', 'not func(x)',
  'func(x) or (display: grid)', 'at-rule(@container)', 'selector(:has(a))', 'selector(:bogus)', 'selector(a, b)', 'selector()', 'selector(a b > c)',
  'selector(:state(x))', 'selector(:popover-open)', 'selector(:user-invalid)', 'selector(::part(x))', 'selector(:open)', 'selector(::highlight(x))',
  'selector(::-webkit-scrollbar)', 'selector(::before)', 'selector(:before)', 'selector(::bogus)', 'selector(:is(:bogus))', 'selector(:is(a))',
  'selector(:where(a, b))', 'selector(:not(.a))', 'selector(:nth-child(2n+1))', 'selector(:nth-child(bogus))', 'selector(:focus-visible)',
  'selector(:hover)', 'selector(:HOVER)', 'selector(:-moz-focusring)', 'selector(:-webkit-autofill)', 'selector(:modal)', 'selector(:has(> img))',
  'selector(a::before)', 'selector(::before a)', 'selector([data-x="1"])', 'selector(*)', 'selector(.a.b#c)', 'selector(:host(.a))', 'selector(::slotted(*))',
  'selector(:dir(rtl))', 'selector(:lang(en))', 'selector(  a  )', 'SELECTOR(a)', 'selector (a)', 'selector(a) and (display: grid)', 'not selector(:bogus)',
  'selector(:nth-col(1))', 'selector(::file-selector-button)', 'selector(::placeholder)', 'selector(::-moz-placeholder)', 'selector(::-webkit-input-placeholder)',
  'selector(::marker)', 'selector(::backdrop)', 'selector(::view-transition-group(x))', 'selector(:defined)', 'selector(:any-link)', 'selector(:focus-within)',
  'font-tech(color-COLRv1)', 'font-tech(color-colrv1)', 'font-tech(bogus)', 'font-tech(variations)', 'font-tech(incremental)', 'font-format(woff2)',
  'font-format(WOFF2)', 'font-format("woff2")', 'font-format(bogus)', 'font-format(collection)', 'font-format(svg)', 'font-format(embedded-opentype)',
  '(--x: 1)', '(--x:)', '(--x: )', '(--x)', '(color: red) or (color: bogus)', '(color: red) and (width: 1px !important)', '(width: 1px !important)',
  '(display: grid) and', 'and (display: grid)', '(display: grid) (gap: 1px)', 'not not (display: grid)', 'not (not (display: grid))', '(display: grid;)',
  '(display: grid)) ', '((display: grid)', '[display: grid]', '{display: grid}', '(display grid)', '(display:)', '(: grid)', '(display: grid) or',
  '(display:grid)or(gap:1px)', '(display:grid) or(gap:1px)', '(display:grid)or (gap:1px)', 'not(bogus) or (display:grid)', '(display: grid !important)',
  '(display: grid) /* c */', '/* c */ (display: grid)', '(display: grid) and /**/ (gap: 1px)', 'selector(:is())', 'selector(a,)', 'selector(a|b)',
  'selector(svg|a)', 'selector(*|a)', 'selector(a >)', 'selector(> a)', 'selector(a ~ b + c)', 'selector(#1a)', 'selector(.1a)', 'selector([x)',
];
C.forEach(function (c) { t('c ' + c, function () { return CSS.supports(c); }); });
// registerProperty
var R = [
  [], [{}], [{ name: '--a' }], [{ name: '--a', inherits: false }], [{ name: '--a', inherits: false }], [{ name: 'a', inherits: false }],
  [{ name: '--b', syntax: '<length>', inherits: false }], [{ name: '--c', syntax: '<length>', inherits: false, initialValue: '1px' }],
  [{ name: '--d', syntax: '<bogus>', inherits: false, initialValue: '1px' }], [{ name: '--e', syntax: '<length>', inherits: false, initialValue: 'red' }],
  [1], [null], [{ name: '--g', syntax: '*', inherits: true, initialValue: 'x' }], [{ name: '--h', syntax: '<color> | none', inherits: true, initialValue: 'none' }],
  [{ name: '--i', syntax: '<length>+', inherits: 0, initialValue: '1px 2px' }], [{ name: '--j', syntax: '<length>#', inherits: 1, initialValue: '1px, 2px' }],
  [{ name: '--k', syntax: 'foo | bar', inherits: false, initialValue: 'foo' }], [{ name: '--l', syntax: '<length> <length>', inherits: false, initialValue: '1px' }],
  [{ name: '--m', syntax: '', inherits: false }], [{ name: '--n', syntax: '  *  ', inherits: false }], [{ name: '--o', syntax: '<LENGTH>', inherits: false, initialValue: '1px' }],
  [{ name: '--p', syntax: '<custom-ident>', inherits: false, initialValue: 'x' }], [{ name: '--q', syntax: '<transform-list>', inherits: false, initialValue: 'none' }],
  [{ name: '--', inherits: false }], [{ name: '--r', syntax: '<length>', inherits: false, initialValue: '1em' }], [{ name: '--s', inherits: false, initialValue: 'a;b' }],
  [{ name: '--t', syntax: '<length-percentage> | auto', inherits: false, initialValue: 'auto' }], [{ name: '--u', syntax: 'inherit', inherits: false, initialValue: 'inherit' }],
];
R.forEach(function (a, i) { t('rp' + i, function () { return CSS.registerProperty.apply(CSS, a); }); });
// Highlight API shape
t('hl types', function () { return typeof Highlight + ' ' + typeof HighlightRegistry; });
t('hl wdesc', function () { return desc(window, 'Highlight') + '|' + desc(window, 'HighlightRegistry'); });
t('hr proto', function () { return names(HighlightRegistry.prototype); });
t('h proto', function () { return names(Highlight.prototype); });
t('hr syms', function () { return Object.getOwnPropertySymbols(HighlightRegistry.prototype).map(function (s) { return String(s) + '=' + desc(HighlightRegistry.prototype, s); }).join(';'); });
t('h syms', function () { return Object.getOwnPropertySymbols(Highlight.prototype).map(function (s) { return String(s) + '=' + desc(Highlight.prototype, s); }).join(';'); });
t('hr iter', function () { return HighlightRegistry.prototype[Symbol.iterator] === HighlightRegistry.prototype.entries; });
t('h iter', function () { return Highlight.prototype[Symbol.iterator] === Highlight.prototype.values; });
t('hr new', function () { return new HighlightRegistry(); });
t('h new', function () { var h = new Highlight(); return names(h) + '|' + h.size + '|' + h.priority + '|' + h.type + '|' + Object.prototype.toString.call(h); });
t('h call', function () { return Highlight(); });
t('h len', function () { return Highlight.length + ' ' + HighlightRegistry.length; });
t('h newbad', function () { return new Highlight(1); });
t('h newobj', function () { return new Highlight({}); });
t('h addbad', function () { return new Highlight().add(1); });
t('h range', function () { var r = document.createRange(); var h = new Highlight(r, r); var a = h.add(r); return (a === h) + ' ' + h.size + ' ' + h.has(r) + ' ' + h.delete(r) + ' ' + h.size; });
t('h prio', function () { var h = new Highlight(); h.priority = 2.7; var a = h.priority; h.priority = 'x'; return a + ' ' + h.priority; });
t('h type', function () { var h = new Highlight(); h.type = 'spelling-error'; var a = h.type; try { h.type = 'bogus'; } catch (e) { return 'THROW ' + e.message; } return a + ' ' + h.type; });
t('hr set', function () { var r = CSS.highlights; var h = new Highlight(); var a = r.set('x', h); return (a === r) + ' ' + r.size + ' ' + r.has('x') + ' ' + (r.get('x') === h) + ' ' + r.get('y'); });
t('hr setbad', function () { return CSS.highlights.set('x', 1); });
t('hr setobj', function () { return CSS.highlights.set('x', {}); });
t('hr keys', function () { CSS.highlights.set('b', new Highlight()); var k = []; CSS.highlights.forEach(function (v, key, m) { k.push(key + (m === CSS.highlights)); }); return k.join() + '|' + Array.from(CSS.highlights.keys()).join(); });
t('hr del', function () { var r = CSS.highlights; var a = r.delete('x'); var b = r.delete('x'); r.clear(); return a + ' ' + b + ' ' + r.size; });
t('hr point', function () { return JSON.stringify(CSS.highlights.highlightsFromPoint(1, 1)); });
t('hr point0', function () { return CSS.highlights.highlightsFromPoint(); });
t('hr iterTag', function () { return Object.prototype.toString.call(CSS.highlights.entries()); });
t('h iterTag', function () { return Object.prototype.toString.call(new Highlight().values()); });
t('hr getbad', function () { return Object.getOwnPropertyDescriptor(HighlightRegistry.prototype, 'size').get.call({}); });
resolve(out);
