// Selector end-of-input recovery probe (bl-7f00): run on Firefox 153.0esr
// (identity.md §3.19 rig) as a page script over selrecover/page.html; its
// answers kept verbatim in firefox153.json. A string, [ or ( still open where
// the selector ends is closed there (CSS Syntax §5.4.7).
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function n(sel) { return function () { return D.querySelectorAll(sel).length; }; }
t('attrOpen', n('a[b'));
t('attrOpenSpace', n('a[b '));
t('strOpen', n('[x="'));
t('strOpenVal', n('[x="y'));
t('strOpenSingle', n("[x='y"));
t('strBracket', n('[x="a]'));
t('strClosedOnly', n('[x="y"'));
t('attrNoVal', n('[x='));
t('attrNoName', n('['));
t('notOpen', n(':not(a'));
t('notEmptyOpen', n(':not('));
t('isListOpen', n(':is(a, i'));
t('nested', n(':is([x'));
t('nestedStr', n(':is([x="y'));
t('nth', n('a:nth-child(1'));
t('listTail', n('i,a[b'));
t('listTailBad', n('a,['));
t('escEnd', n('a\\'));
t('escEndAttr', n('[x\\'));
t('strEsc', n('[x="y\\'));
t('combinator', n('div >'));
t('matches', function () { return D.querySelector('a').matches('[b'); });
t('closest', function () { var c = D.querySelector('a').closest('div[id="d'); return c && c.id; });
t('qsEl', function () { return D.getElementById('d').querySelector('[x="'); });
t('supports', function () { return CSS.supports('selector(a[b)'); });
t('supportsOpen', function () { return CSS.supports('selector(a[b'); });
resolve(out);
