// DOMParser's XML error document (bl-6103): Firefox 153.0esr, identity.md §3.19 rig.
// The page URL is written U so the capture holds no port.
var out = {}, P = new DOMParser();
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function U(s) { return s.split(location.href).join('U'); }
function shape(src, type) {
  var d = P.parseFromString(src, type), r = d.documentElement;
  var kids = [].map.call(r.childNodes, function (n) { return n.nodeType + ':' + n.nodeName + ':' + (n.namespaceURI || ''); });
  var attrs = [].map.call(r.attributes, function (a) { return a.name + '=' + a.value; });
  return [d.childNodes.length, r.nodeName, r.namespaceURI, attrs.join(' '), kids.join(' ')].join(' | ');
}
['text/xml', 'application/xml', 'application/xhtml+xml', 'image/svg+xml'].forEach(function (type) {
  t('shape ' + type, function () { return shape('<a><b></a>', type); });
});
t('shapeEmpty', function () { return shape('', 'text/xml'); });
t('shapeDecl', function () { return shape('<?xml version="1.0"?>\n<a b=c/>', 'text/xml'); });
t('text', function () { return U(P.parseFromString('<a><b></a>', 'text/xml').documentElement.firstChild.data); });
t('textStart', function () { return P.parseFromString('<a><b></a>', 'text/xml').documentElement.firstChild.data.split(':')[0]; });
t('textLocation', function () { return U(P.parseFromString('<a><b></a>', 'text/xml').documentElement.firstChild.data).indexOf('\nLocation: U') >= 0; });
t('source', function () { return P.parseFromString('<a><b></a>', 'text/xml').documentElement.lastChild.textContent; });
t('sourceKids', function () { var s = P.parseFromString('<a><b></a>', 'text/xml').documentElement.lastChild; return s.childNodes.length + ' ' + s.attributes.length; });
t('tag', function () { return Object.prototype.toString.call(P.parseFromString('<a><b></a>', 'text/xml').documentElement.lastChild); });
t('byTag', function () { var d = P.parseFromString('<a><b></a>', 'text/xml'); return d.getElementsByTagName('parsererror').length + ' ' + d.getElementsByTagName('sourcetext').length; });
resolve(out);
