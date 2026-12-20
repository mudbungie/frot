// DOMTokenList as an ordered set (bl-3e27): Firefox 153.0esr, identity.md §3.19 rig.
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function el(c) { var e = D.createElement('i'); if (c !== undefined) e.className = c; return e; }
var b = D.getElementById('b');
t('len', function () { return b.classList.length; });
t('items', function () { return [b.classList[0], b.classList[1], b.classList[2]].join('|'); });
t('value', function () { return b.classList.value; });
t('str', function () { return String(b.classList); });
t('relLen', function () { return D.getElementById('l').relList.length; });
t('removeSer', function () { var e = el('a  a b'); e.classList.remove('b'); return e.className; });
t('removeAbsent', function () { var e = el('a  a b'); e.classList.remove('z'); return e.className; });
t('removeNoAttr', function () { var e = el(); e.classList.remove('z'); return e.hasAttribute('class'); });
t('addSer', function () { var e = el(' b  b '); e.classList.add('c'); return e.className; });
t('addPresent', function () { var e = el(' b  b '); e.classList.add('b'); return e.className; });
t('addNoAttr', function () { var e = el(); e.classList.add('a', 'a'); return e.className; });
t('addWs', function () { el().classList.add('a\tb'); });
t('addEmpty', function () { el().classList.add(''); });
t('addOrder', function () { var e = el(); try { e.classList.add('x', '', 'y'); } catch (x) {} return e.className + '|' + e.hasAttribute('class'); });
t('removeWs', function () { el('a').classList.remove('a b'); });
t('removeEmpty', function () { el('a').classList.remove(''); });
t('toggleWs', function () { el('a').classList.toggle(' '); });
t('toggleEmpty', function () { el('a').classList.toggle(''); });
t('toggleSer', function () { var e = el('a a b'); e.classList.toggle('c'); return e.className; });
t('toggleOff', function () { var e = el('a a b'); e.classList.toggle('a'); return e.className; });
t('replaceEmpty', function () { el('a').classList.replace('', 'b'); });
t('replaceWs', function () { el('a').classList.replace('a', 'b c'); });
t('replaceEmpty2', function () { el('a').classList.replace('a', ''); });
t('replaceSer', function () { var e = el('a b a c'); return e.classList.replace('a', 'c') + '|' + e.className; });
t('replaceSer2', function () { var e = el('c b a'); e.classList.replace('a', 'c'); return e.className; });
t('replaceAbsent', function () { var e = el('a  a'); return e.classList.replace('z', 'y') + '|' + e.className; });
t('containsEmpty', function () { return el('a').classList.contains(''); });
t('containsWs', function () { return el('a').classList.contains('a b'); });
t('itemDup', function () { return el('a a b').classList.item(1); });
t('supportsCls', function () { el('a').classList.supports('a'); });
t('forEach', function () { var r = []; el('a b a').classList.forEach(function (x) { r.push(x); }); return r.join(','); });
t('nbsp', function () { return el('a\u00a0a a').classList.length; });
t('valueSet', function () { var e = el(); e.classList.value = 'p p'; return e.className + '|' + e.classList.length; });
resolve(out);
