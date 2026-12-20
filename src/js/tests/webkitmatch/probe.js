// Element.webkitMatchesSelector and mozMatchesSelector (bl-a8c9): Firefox 153.0esr, identity.md §3.19 rig.
var out = {}, D = document, P = Element.prototype;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
var i = D.getElementById('i');
t('type', function () { return typeof i.webkitMatchesSelector; });
t('same', function () { return P.webkitMatchesSelector === P.matches; });
t('name', function () { return P.webkitMatchesSelector.name + ' ' + P.webkitMatchesSelector.length; });
t('str', function () { return Function.prototype.toString.call(P.webkitMatchesSelector); });
t('desc', function () { var d = Object.getOwnPropertyDescriptor(P, 'webkitMatchesSelector'); return [d.writable, d.enumerable, d.configurable].join(); });
t('hit', function () { return i.webkitMatchesSelector('.c > i'); });
t('miss', function () { return i.webkitMatchesSelector('b'); });
t('argc', function () { return i.webkitMatchesSelector(); });
t('bad', function () { return i.webkitMatchesSelector('::'); });
t('recv', function () { return P.webkitMatchesSelector.call({}, 'i'); });
t('order', function () { var k = Object.getOwnPropertyNames(P), j = k.indexOf('webkitMatchesSelector'); return k.slice(j - 2, j + 3).join(' '); });
t('msType', function () { return typeof i.msMatchesSelector + ' ' + typeof i.mozMatchesSelector; });
t('moz', function () { var f = P.mozMatchesSelector; return [f.name, f.length, f === P.matches, i.mozMatchesSelector('div > i')].join(' '); });
t('mozArgc', function () { return i.mozMatchesSelector(); });
resolve(out);
