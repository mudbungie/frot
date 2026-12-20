// Lookups called with too few arguments (bl-e7f7): run on Firefox 153.0esr
// (identity.md §3.19 rig) as a page script over argc/page.html; its answers
// kept verbatim in firefox153.json. The page holds an element named, classed
// and id'd "undefined", so a missing argument looked up as a string shows.
var out = {}, D = document, b = D.querySelector('b'), F = D.createDocumentFragment();
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : v === null ? 'null' : typeof v === 'object' && 'length' in v ? 'len' + v.length : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
t('docById', function () { return D.getElementById(); });
t('docByClass', function () { return D.getElementsByClassName(); });
t('docByTag', function () { return D.getElementsByTagName(); });
t('docByTagNS', function () { return D.getElementsByTagNameNS(); });
t('docByTagNS1', function () { return D.getElementsByTagNameNS('*'); });
t('docByName', function () { return D.getElementsByName(); });
t('docQs', function () { return D.querySelector(); });
t('docQsa', function () { return D.querySelectorAll(); });
t('elByClass', function () { return b.getElementsByClassName(); });
t('elByTag', function () { return D.body.getElementsByTagName(); });
t('elByTagNS', function () { return D.body.getElementsByTagNameNS(); });
t('elQs', function () { return D.body.querySelector(); });
t('elQsa', function () { return D.body.querySelectorAll(); });
t('elMatches', function () { return b.matches(); });
t('elClosest', function () { return b.closest(); });
t('fragById', function () { return F.getElementById(); });
t('fragQs', function () { return F.querySelector(); });
t('fragQsa', function () { return F.querySelectorAll(); });
t('docByIdUndef', function () { return D.getElementById(undefined); });
t('docQsUndef', function () { return D.querySelector(undefined); });
resolve(out);
