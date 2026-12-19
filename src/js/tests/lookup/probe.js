// getElementById / getElementsByClassName probe (bl-6daa): run on Firefox
// 153.0esr (identity.md §3.19 rig) as a page script over lookup/page.html; its
// answers kept verbatim in firefox153.json. An id or a class is matched as
// written, never read as a selector.
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function tag(e) { return e ? e.localName + '#' + e.id : String(e); }
function list(c) { return c.length + ':' + Array.prototype.map.call(c, tag).join(','); }
t('idDot', function () { return tag(D.getElementById('x.y')); });
t('idSpace', function () { return tag(D.getElementById('a b')); });
t('idEmpty', function () { return tag(D.getElementById('')); });
t('idCase', function () { return tag(D.getElementById('X.Y')); });
t('idDup', function () { return tag(D.getElementById('dup')) + '/' + D.getElementById('dup').parentNode.localName; });
t('idSvg', function () { return tag(D.getElementById('r')); });
t('idHash', function () { return tag(D.getElementById('#r')); });
t('idNone', function () { return tag(D.getElementById()); });
t('idNull', function () { return tag(D.getElementById(null)); });
t('idDetached', function () { var e = D.createElement('em'); e.id = 'lost'; return tag(D.getElementById('lost')); });
t('idFrag', function () { var f = D.createDocumentFragment(), e = D.createElement('em'); e.id = 'q:r'; f.appendChild(e); return tag(f.getElementById('q:r')); });
t('idShadow', function () { var h = D.createElement('div'); D.body.appendChild(h); var s = h.attachShadow({ mode: 'open' }); s.innerHTML = '<em id="sh"></em>'; var r = tag(D.getElementById('sh')) + '/' + tag(s.getElementById('sh')); h.remove(); return r; });
t('clsColon', function () { return list(D.getElementsByClassName('a:b')); });
t('clsTwo', function () { return list(D.getElementsByClassName('  c\n a:b ')); });
t('clsEmpty', function () { return list(D.getElementsByClassName('')); });
t('clsSpace', function () { return list(D.getElementsByClassName(' \t ')); });
t('clsCase', function () { return list(D.getElementsByClassName('c')); });
t('clsUpper', function () { return list(D.getElementsByClassName('C')); });
t('clsHash', function () { return list(D.getElementsByClassName('#x')); });
t('clsNbsp', function () { return list(D.getElementsByClassName('p')); });
t('clsNbspWhole', function () { return list(D.getElementsByClassName('p\u00a0q')); });
t('clsTab', function () { return list(D.getElementsByClassName('f')); });
t('clsEl', function () { return list(D.getElementById('x.y').getElementsByClassName('c')); });
t('clsNone', function () { return list(D.getElementsByClassName()); });
t('clsNull', function () { return list(D.getElementsByClassName(null)); });
t('clsLive', function () { var c = D.getElementsByClassName('zz'), n = c.length; var e = D.createElement('em'); e.className = 'zz'; D.body.appendChild(e); var r = n + '>' + c.length; e.remove(); return r; });
t('qsNbsp', function () { return list(D.querySelectorAll('.p')); });
resolve(out);
