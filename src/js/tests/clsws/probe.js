// Class tokens split on ASCII whitespace only (bl-e039): run on Firefox
// 153.0esr (identity.md §3.19 rig) as a page script over clsws/page.html; its
// answers kept verbatim in firefox153.json.
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function g(s) { return function () { return D.getElementsByClassName(s).length; }; }
function q(s) { return function () { return D.querySelectorAll(s).length; }; }
function cl(tag) { return function () { var l = D.querySelector(tag).classList; return l.length + ':' + JSON.stringify(Array.prototype.slice.call(l)); }; }
t('gcNbsp', g('p'));
t('gcNbspWhole', g('p\u00a0q'));
t('gcEm', g('m'));
t('gcVt', g('v'));
t('gcAscii', g('y z t r x'));
t('gcArgNbsp', g('x\u00a0y'));
t('gcArgTab', g('x\ty'));
t('qsNbsp', q('.p'));
t('qsEm', q('.m'));
t('qsAscii', q('.r'));
t('qsIncludes', q('[class~=p]'));
t('qsIncludesWhole', q('[class~="p\u00a0q"]'));
t('listNbsp', cl('b'));
t('listEm', cl('i'));
t('listVt', cl('u'));
t('listAscii', cl('s'));
t('listEdge', cl('em'));
t('listContains', function () { return D.querySelector('b').classList.contains('p'); });
t('listAdd', function () { var e = D.createElement('a'); e.className = 'p\u00a0q'; e.classList.add('z'); return JSON.stringify(e.className); });
t('listAddAscii', function () { var e = D.createElement('a'); e.className = ' a\tb '; e.classList.add('z'); return JSON.stringify(e.className); });
resolve(out);
