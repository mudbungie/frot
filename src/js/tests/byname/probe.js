// getElementsByName (bl-8946): Firefox 153.0esr, identity.md §3.19 rig.
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function ids(l) { return [].map.call(l, function (e) { return e.id || e.tagName; }).join(' '); }
t('quote', function () { return ids(D.getElementsByName('a"b')); });
t('backslash', function () { return ids(D.getElementsByName('x\\y')); });
t('d', function () { return ids(D.getElementsByName('d')); });
t('caseUpper', function () { return ids(D.getElementsByName('D')); });
t('empty', function () { return ids(D.getElementsByName('')); });
t('meta', function () { return ids(D.getElementsByName('viewport')); });
t('null', function () { return D.getElementsByName(null).length; });
t('none', function () { return ids(D.getElementsByName('zz')); });
t('tag', function () { return Object.prototype.toString.call(D.getElementsByName('d')); });
t('argc', function () { return D.getElementsByName(); });
t('live', function () { var l = D.getElementsByName('d'); var n = l.length; var x = D.createElement('b'); x.setAttribute('name', 'd'); D.body.appendChild(x); var r = n + '>' + l.length; x.remove(); return r; });
resolve(out);
