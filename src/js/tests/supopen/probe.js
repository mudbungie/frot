// @supports end-of-input recovery (bl-a7ec): run on Firefox 153.0esr
// (identity.md §3.19 rig) as a page script over supopen/page.html; its answers
// kept verbatim in firefox153.json. A string, [ or ( still open where the
// condition ends is closed there.
var out = {};
function t(k, s) { try { out[k] = String(CSS.supports(s)); } catch (e) { out[k] = 'THROW ' + e.name; } }
t('selAttrOpen', 'selector(a[b');
t('selAttrOpenParen', 'selector(a[b)');
t('selOpen', 'selector(a');
t('selStrOpen', 'selector([x="y');
t('selNotOpen', 'selector(:not(a');
t('declOpen', '(display: block');
t('declStrOpen', '(content: "x');
t('notOpen', 'not (display: bogus');
t('andOpen', '(display: block) and (color: red');
t('orOpen', '(display: bogus) or (color: red');
t('bareOpen', 'display: block');
t('closed', 'selector(a[b])');
t('escEnd', 'selector(a\\');
resolve(out);
