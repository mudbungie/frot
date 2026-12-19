// Namespace probe (bl-5f05): run on Firefox 153.0esr (identity.md §3.19 rig) as
// a page script over ns/page.html; its answers kept verbatim in firefox153.json.
var out = {}, D = document, SVG = 'http://www.w3.org/2000/svg', XH = 'http://www.w3.org/1999/xhtml';
var XL = 'http://www.w3.org/1999/xlink', P = new DOMParser();
function S(v) { return Object.prototype.toString.call(v); }
function $(i) { return D.getElementById(i); }
function N(e) { return [e.namespaceURI, e.prefix, e.localName, e.tagName, e.nodeName].join(','); }
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : v === null ? 'null' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + ':' + e.message; } }
function X(s, type) { return P.parseFromString(s, type || 'application/xml'); }
t('html', function () { return N($('p')); });
t('svgRoot', function () { return N($('s')); });
t('svgClip', function () { return N($('c')); });
t('svgA', function () { return N($('sa')); });
t('foDiv', function () { return N($('fo')) + ' ; ' + N($('d')); });
t('math', function () { return N($('m')) + ' ; ' + N($('mi')); });
t('mkSvg', function () { return N(D.createElementNS(SVG, 'clipPath')); });
t('mkSvgCase', function () { return N(D.createElementNS(SVG, 'CLIPPATH')); });
t('mkSvgPrefix', function () { return N(D.createElementNS(SVG, 'svg:rect')); });
t('mkHtmlNs', function () { return N(D.createElementNS(XH, 'DIV')) + ' ; ' + N(D.createElementNS(XH, 'div')) + ' ; ' + N(D.createElementNS(XH, 'x:div')); });
t('mkNull', function () { return N(D.createElementNS(null, 'Foo')) + ' ; ' + N(D.createElementNS('', 'a')); });
t('mkOther', function () { return N(D.createElementNS('urn:x', 'a')); });
t('mkMath', function () { return N(D.createElementNS('http://www.w3.org/1998/Math/MathML', 'mi')); });
t('mkPlainInSvg', function () { var e = D.createElement('clipPath'); $('s').appendChild(e); var r = N(e); e.remove(); return r; });
t('mkSvgInHtml', function () { var e = D.createElementNS(SVG, 'clipPath'); $('host').appendChild(e); var r = N(e) + ' ' + $('host').innerHTML; e.remove(); return r; });
t('badName', function () { return D.createElementNS(SVG, '1a'); });
t('badPrefix', function () { return D.createElementNS(null, 'a:b'); });
t('badXml', function () { return D.createElementNS(SVG, 'xml:a'); });
t('badXmlns', function () { return D.createElementNS(SVG, 'xmlns:a'); });
t('badColon', function () { return D.createElementNS(SVG, 'a:b:c'); });
t('names', function () { return [':a', 'a:', '', 'a b', '_a', '-a', 'a>', '\u00e9', ':', 'a::b', '1:a', 'a:1', 'a.b-c', '_:a', 'a\u00a0b', 'a/b', '_a b', '_a>'].map(function (q) { try { var e = D.createElementNS('urn:x', q); return e.prefix + '|' + e.localName; } catch (x) { return x.name[0]; } }).join(','); });
t('nsUndef', function () { return N(D.createElementNS(undefined, 'a')) + ' ; ' + N(D.createElementNS(XH, 'my-el')) + ' ; ' + N(D.createElement('A:b')); });
t('nsArgs', function () { return D.createElementNS(SVG); });
t('innerSvg', function () { var h = $('host'); h.innerHTML = '<svg><lineargradient id=q></lineargradient><FOREIGNOBJECT><P></P></FOREIGNOBJECT></svg>'; var r = N(h.firstChild.firstChild) + ' ; ' + N(h.firstChild.lastChild.firstChild) + ' ; ' + h.innerHTML; h.innerHTML = ''; return r; });
t('innerOnSvg', function () { var e = D.createElementNS(SVG, 'g'); e.innerHTML = '<lineargradient/><div></div>'; return N(e.firstChild) + ' ; ' + e.childNodes.length + ' ; ' + e.outerHTML; });
t('outerSvg', function () { return $('s').outerHTML; });
t('attrCase', function () { var s = $('s'); return [s.getAttribute('viewbox'), s.getAttribute('viewBox'), s.hasAttribute('VIEWBOX'), s.attributes[1].name, s.attributes[1].localName, s.getAttributeNames().join('/')].join(','); });
t('attrSet', function () { var e = D.createElementNS(SVG, 'g'), h = D.createElement('div'); e.setAttribute('FooBar', '1'); h.setAttribute('FooBar', '1'); return [e.getAttributeNames(), e.getAttribute('foobar'), e.getAttribute('FooBar'), h.getAttributeNames(), h.getAttribute('FOOBAR'), e.outerHTML].join(','); });
t('attrXlink', function () { var a = $('u').attributes[1]; return [a.name, a.localName, a.prefix, a.namespaceURI, $('u').getAttribute('xlink:href'), $('u').getAttributeNS(XL, 'href'), $('u').hasAttributeNS(XL, 'href'), $('u').getAttributeNS(null, 'id'), $('s').attributes[0].namespaceURI].join(','); });
t('attrSetNS', function () { var e = D.createElementNS(SVG, 'use'); e.setAttributeNS(XL, 'xlink:href', '#a'); e.setAttributeNS(null, 'Wide', '1'); var a = e.attributes[0]; var r = [a.name, a.localName, a.prefix, a.namespaceURI, e.getAttribute('xlink:href'), e.getAttributeNS(XL, 'href'), e.getAttributeNames(), e.outerHTML]; e.removeAttributeNS(XL, 'href'); return r.concat(e.attributes.length).join(','); });
t('attrSetNSHtml', function () { var e = D.createElement('div'); e.setAttributeNS(null, 'FooBar', '1'); e.setAttribute('FooBar', '2'); return [e.getAttributeNames(), e.getAttribute('foobar'), e.getAttributeNS(null, 'FooBar'), e.outerHTML].join(','); });
t('attrNsBad', function () { return D.createElement('div').setAttributeNS(null, 'a:b', '1'); });
t('selType', function () { return ['clippath', 'clipPath', 'CLIPPATH', 'foreignObject', 'foreignobject', 'DIV', 'svg a', 'SVG', 'mi', 'MI'].map(function (q) { return D.querySelectorAll(q).length; }).join(','); });
t('selAttr', function () { return ['[viewBox]', '[viewbox]', '[ID=p]', 'svg[id]', 'svg[ID]'].map(function (q) { return D.querySelectorAll(q).length; }).join(','); });
t('byTag', function () { return ['clippath', 'clipPath', 'CLIPPATH', 'DIV', 'div', 'A', 'a', '*'].map(function (q) { return D.getElementsByTagName(q).length; }).join(','); });
t('byTagNS', function () { return [[SVG, 'clipPath'], [SVG, 'clippath'], [SVG, '*'], ['*', 'a'], [XH, 'div'], [XH, 'DIV'], [null, '*'], ['', 'p']].map(function (q) { return D.getElementsByTagNameNS(q[0], q[1]).length; }).join(','); });
t('matches', function () { return [$('c').matches('clipPath'), $('c').matches('clippath'), $('d').matches('DIV'), $('d').closest('foreignObject') === $('fo'), $('d').closest('foreignobject')].join(','); });
t('clone', function () { var c = $('c').cloneNode(false), i = D.importNode($('c'), false); return N(c) + ' ; ' + N(i); });
t('members', function () { var n = Object.getOwnPropertyNames(Element.prototype); return [n.slice(0, 6), Object.getOwnPropertyNames(Document.prototype).filter(function (k) { return /NS$/.test(k); }), Object.getOwnPropertyNames(Element.prototype).filter(function (k) { return /NS$/.test(k); }), Object.getOwnPropertyNames(Attr.prototype)].join(' | '); });
t('desc', function () { var d = Object.getOwnPropertyDescriptor(Element.prototype, 'namespaceURI'), p = Object.getOwnPropertyDescriptor(Element.prototype, 'prefix'); return [typeof d.get, d.set, d.enumerable, typeof p.get, p.set].join(','); });
t('nodeNs', function () { return [typeof Node.prototype.lookupNamespaceURI, $('c').lookupNamespaceURI(null), $('p').lookupNamespaceURI(null), $('p').isDefaultNamespace(XH), $('c').lookupPrefix(SVG), D.lookupNamespaceURI(null), $('p').lookupNamespaceURI('xml')].join(','); });
t('kinds', function () { var x = X('<r><Kid/></r>'), h = X('<html xmlns="' + XH + '"/>', 'application/xhtml+xml'); return [$('p'), $('d'), $('m'), $('mi'), D.createElementNS(XH, 'DIV'), D.createElementNS(XH, 'div'), D.createElementNS(XH, 'x:div'), D.createElementNS(XH, 'my-el'), D.createElementNS(null, 'Foo'), D.createElementNS('urn:x', 'a'), D.createElementNS('http://www.w3.org/1998/Math/MathML', 'mi'), D.createElement('clipPath'), x.documentElement.firstChild, x.createElement('div'), x.createElementNS(XH, 'DiV'), x.createElementNS(XH, 'div'), h.createElement('div'), h.createElement('DiV'), D.implementation.createDocument(XH, 'a:html').documentElement, new Document().createElement('div'), D.createElementNS(SVG, 'nosuch'), D.createElementNS(SVG, 'CLIPPATH')].map(S).join(','); });
t('nullTypes', function () { var e = D.createElementNS(null, 'a'); return [e.namespaceURI === null, e.prefix === null, $('p').prefix === null, D.createElementNS(SVG, 'svg:g').prefix].join(','); });
t('ifaces', function () { return ['svg', 'g', 'path', 'a', 'title', 'script', 'style', 'foreignObject', 'nosuch'].map(function (n) { return S(D.createElementNS(SVG, n)); }).join(','); });
t('ifaceWin', function () { return ['SVGSVGElement', 'SVGGraphicsElement', 'SVGPathElement', 'MathMLElement', 'XMLSerializer', 'XMLDocument', 'SVGElement'].map(function (n) { return typeof window[n]; }).join(','); });
t('htmlOnSvg', function () { return Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'offsetTop').get.call(D.createElementNS(SVG, 'g')); });
t('svgStyle', function () { var g = D.createElementNS(SVG, 'g'); return [typeof g.style, typeof g.dataset, typeof g.focus, g.className === '' ? 'str' : S(g.className), typeof g.id, typeof g.title, typeof g.click].join(','); });
t('xmlPrefix', function () { var e = X('<r xmlns:a="urn:a"><a:k a:x="1" y="2"/></r>'), k = e.documentElement.firstChild; return N(k) + ' ; ' + N(e.documentElement) + ' ; ' + [k.attributes[0].name, k.attributes[0].localName, k.attributes[0].namespaceURI, k.getAttribute('a:x'), k.getAttributeNS('urn:a', 'x'), e.documentElement.attributes[0].name, e.documentElement.attributes[0].namespaceURI, e.documentElement.outerHTML].join(','); });
t('xmlDefault', function () { var e = X('<r xmlns="urn:d"><k/><K xmlns=""/></r>'), r = e.documentElement; return N(r.firstChild) + ' ; ' + N(r.lastChild) + ' ; ' + r.outerHTML; });
t('xmlByTag', function () { var e = X('<r xmlns:a="urn:a"><a:k/><k/><K/></r>'); return ['a:k', 'k', 'K', '*'].map(function (q) { return e.getElementsByTagName(q).length; }).join(',') + ' ; ' + ['k', 'K', 'a|k', 'r > *'].map(function (q) { try { return e.querySelectorAll(q).length; } catch (x) { return x.name; } }).join(',') + ' ; ' + e.getElementsByTagNameNS('urn:a', 'k').length; });
t('xmlMk', function () { var e = X('<r/>'); return N(e.createElement('DiV')) + ' ; ' + N(e.createElementNS(XH, 'DiV')) + ' ; ' + N(e.createElementNS(SVG, 'svg')); });
t('xmlAttr', function () { var e = X('<r Aa="1"/>'), r = e.documentElement; r.setAttribute('Bb', '2'); return [r.getAttribute('aa'), r.getAttribute('Aa'), r.getAttributeNames(), r.outerHTML].join(','); });
t('xmlInner', function () { var e = X('<r/>'), r = e.documentElement; r.innerHTML = '<Kid a="1"/>t<b></b>'; return N(r.firstChild) + ' ; ' + r.innerHTML + ' ; ' + r.childNodes.length; });
t('xmlInnerBad', function () { var e = X('<r/>'); e.documentElement.innerHTML = '<a><b></a>'; return e.documentElement.innerHTML; });
t('xmlHtmlEl', function () { var e = X('<r/>'), r = e.documentElement; r.appendChild(D.createElement('div')).appendChild(D.createElement('br')); r.firstChild.setAttribute('Foo', '<"&>'); r.firstChild.append('a<&>"b'); return N(r.firstChild) + ' ; ' + r.outerHTML; });
t('xhtml', function () { var e = X('<html xmlns="' + XH + '"><body><P/><p>x<br/></p></body></html>', 'application/xhtml+xml'); var b = e.body; return N(b.firstChild) + ' ; ' + N(b.lastChild) + ' ; ' + N(e.createElement('DiV')) + ' ; ' + b.innerHTML + ' ; ' + e.querySelectorAll('P').length + e.querySelectorAll('p').length + e.getElementsByTagName('P').length; });
t('svgDoc', function () { var e = X('<svg xmlns="' + SVG + '" viewBox="0 0 2 2"><linearGradient id="g"/><lineargradient/><path d="M0"/></svg>', 'image/svg+xml'), r = e.documentElement; return N(r) + ' ; ' + N(r.firstChild) + ' ; ' + N(r.childNodes[1]) + ' ; ' + N(e.createElement('g')) + ' ; ' + r.outerHTML; });
t('createDoc', function () { return [XH, SVG, 'urn:x', null].map(function (ns) { var e = D.implementation.createDocument(ns, 'a:html'.slice(ns ? 0 : 2)); return N(e.documentElement) + '/' + N(e.createElement('DiV')); }).join(' ; '); });
t('newDoc', function () { var e = new Document(); return N(e.createElement('DiV')) + ' ; ' + N(e.createElementNS(XH, 'p')); });
t('htmlDoc', function () { var e = D.implementation.createHTMLDocument(''); return N(e.createElement('DiV')) + ' ; ' + N(e.createElementNS(SVG, 'clipPath')); });
t('adoptCase', function () { var e = X('<r><Kid/></r>'), k = D.adoptNode(e.documentElement.firstChild); $('host').appendChild(k); var r = N(k) + ' ; ' + $('host').innerHTML + ' ; ' + D.querySelectorAll('Kid').length + D.querySelectorAll('kid').length; k.remove(); return r; });
t('serType', function () { return [typeof XMLSerializer, S(new XMLSerializer()), XMLSerializer.length, Object.getOwnPropertyNames(XMLSerializer.prototype), XMLSerializer.prototype.serializeToString.length].join(','); });
t('serCall', function () { return XMLSerializer(); });
t('serArgs', function () { return new XMLSerializer().serializeToString(); });
t('serBad', function () { return new XMLSerializer().serializeToString({}); });
t('serHtml', function () { return new XMLSerializer().serializeToString($('p')); });
t('serSvg', function () { return new XMLSerializer().serializeToString($('s')); });
t('serMk', function () { var e = D.createElementNS(SVG, 'svg'); e.appendChild(D.createElementNS(SVG, 'path')).setAttribute('d', 'M0 <&"'); e.appendChild(D.createElement('br')); e.append('a<b>&"c', D.createComment('k')); return new XMLSerializer().serializeToString(e); });
t('serXlink', function () { var e = D.createElementNS(SVG, 'use'); e.setAttributeNS(XL, 'xlink:href', '#a'); return new XMLSerializer().serializeToString(e) + ' ; ' + new XMLSerializer().serializeToString($('u')); });
t('serNull', function () { var e = D.createElementNS(null, 'Foo'); e.appendChild(D.createElementNS('urn:x', 'x:bar')); return new XMLSerializer().serializeToString(e); });
t('serText', function () { return new XMLSerializer().serializeToString(D.createTextNode('a<b>&"\u00a0')) + ' ; ' + new XMLSerializer().serializeToString(D.createComment('c')) + ' ; ' + new XMLSerializer().serializeToString(D.createDocumentFragment()); });
t('serDoc', function () { return new XMLSerializer().serializeToString(X('<r a="1"><Kid/>t</r>')) + ' ; ' + new XMLSerializer().serializeToString(D.implementation.createHTMLDocument('T')) + ' ; ' + new XMLSerializer().serializeToString(D.implementation.createDocumentType('html', 'p', 's')); });
t('serVoid', function () { var d = D.createElement('div'); d.innerHTML = '<br><img src=a><p></p><template><i></i></template><textarea>x</textarea>'; return new XMLSerializer().serializeToString(d); });
t('xmlBadNs', function () { var e = X('<a><b></a>', 'text/xml'); return N(e.documentElement) + ' ; ' + S(e.documentElement); });
t('xmlBadKid', function () { return N(X('<a><b></a>', 'text/xml').documentElement.firstElementChild); });
// The namespace lookups and the Attr-node NS methods (bl-67f4).
var XMLNS = 'http://www.w3.org/2000/xmlns/';
function Q(v) { return v === null ? 'N' : v === undefined ? 'U' : JSON.stringify(v); }
function LK(n) { return [null, '', 'xml', 'xmlns', 'a', 'b', 'xlink'].map(function (p) { return Q(n.lookupNamespaceURI(p)); }).join(' ') + ' | ' + [null, '', SVG, XH, 'urn:a', 'urn:b', XL, 'http://www.w3.org/XML/1998/namespace', XMLNS].map(function (p) { return Q(n.lookupPrefix(p)); }).join(' ') + ' | ' + [null, '', SVG, XH, 'urn:a', 'urn:d'].map(function (p) { return n.isDefaultNamespace(p); }).join(' '); }
var NAMES = [':a', 'a:', '', 'a b', '_a', '-a', 'a>', '\u00e9', ':', 'a::b', '1:a', 'a:1', 'a.b-c', '_:a', 'a\u00a0b', 'a/b', '_a b', '_a>', 'a=b', '1a', 'a"b', "a'b", 'a\u0000b', 'a:b=c', '=', 'x:=', '0'];
t('lkLens', function () { return [Node.prototype.lookupNamespaceURI.length, Node.prototype.lookupPrefix.length, Node.prototype.isDefaultNamespace.length, Document.prototype.createAttributeNS.length, Element.prototype.getAttributeNodeNS.length, Element.prototype.setAttributeNodeNS.length].join(); });
t('lkHtml', function () { return LK($('p')) + ' || ' + LK(D.documentElement) + ' || ' + LK($('s')) + ' || ' + LK($('c')); });
t('lkKinds', function () { var f = D.createDocumentFragment(); f.appendChild(D.createElementNS(SVG, 'g')); return [D, $('p').firstChild, D.doctype, f, f.firstChild, $('u').attributes[1], D.createElementNS('urn:a', 'a:k')].map(LK).join(' || '); });
t('lkSvgX', function () { var h = $('host'); h.innerHTML = '<svg xmlns="' + SVG + '" xmlns:xlink="' + XL + '"><g><a/></g></svg><div xmlns="urn:d"><span></span></div>'; var s = h.firstChild; var r = LK(s.firstChild.firstChild) + ' || ' + LK(h.lastChild.firstChild) + ' || ' + [s.attributes[0].namespaceURI, s.attributes[0].prefix, s.attributes[0].localName, s.attributes[1].name, s.attributes[1].namespaceURI, s.attributes[1].prefix, s.attributes[1].localName, h.lastChild.attributes[0].namespaceURI].join(','); h.innerHTML = ''; return r; });
t('lkSvgXName', function () { var h = $('host'); h.innerHTML = '<svg xmlns="' + SVG + '"></svg>'; var r = h.firstChild.attributes[0].name; h.innerHTML = ''; return r; });
t('lkSet', function () { var e = D.createElement('div'), k = e.appendChild(D.createElement('span')); e.setAttributeNS(XMLNS, 'xmlns:a', 'urn:a'); e.setAttributeNS(XMLNS, 'xmlns', 'urn:d'); k.setAttributeNS(XMLNS, 'xmlns:b', 'urn:a'); return LK(k) + ' || ' + LK(e); });
t('lkEmpty', function () { var e = D.createElement('div'), k = e.appendChild(D.createElement('span')); e.setAttributeNS(XMLNS, 'xmlns:a', 'urn:a'); k.setAttributeNS(XMLNS, 'xmlns:a', ''); k.setAttributeNS(XMLNS, 'xmlns', ''); e.setAttributeNS(XMLNS, 'xmlns', 'urn:d'); return LK(k); });
t('lkMore', function () { var e = D.createElement('div'), a = D.createAttributeNS(XMLNS, 'xmlns:z'); a.value = 'urn:z'; e.setAttributeNS(XMLNS, 'xmlns:y', 'urn:y'); var c = e.appendChild(D.createComment('c')), d = D.implementation.createDocument(null, null); return [Q(a.lookupNamespaceURI('z')), Q(a.lookupNamespaceURI('xml')), a.isDefaultNamespace(null), Q(e.attributes[0].lookupNamespaceURI('y')), Q(e.attributes[0].lookupPrefix('urn:y')), Q(c.lookupNamespaceURI('y')), Q(D.createComment('x').lookupNamespaceURI('xml')), Q(d.lookupNamespaceURI('xml')), d.isDefaultNamespace(null)].join(','); });
t('lkXml', function () { var x = X('<r xmlns="urn:d" xmlns:a="urn:a"><a:k xmlns:b="urn:b"><m/></a:k><n xmlns=""/></r>'), r = x.documentElement; return LK(r.firstChild.firstChild) + ' || ' + LK(r.lastChild) + ' || ' + LK(x) + ' || ' + LK(X('<a:k xmlns:a="urn:a"/>').documentElement); });
t('lkArgs', function () { var r = ['lookupNamespaceURI', 'lookupPrefix', 'isDefaultNamespace'].map(function (m) { try { return Q($('p')[m]()); } catch (e) { return e.name + ':' + e.message; } }); return r.concat([Q($('s').lookupNamespaceURI(undefined)), Q($('s').lookupPrefix(undefined)), $('s').isDefaultNamespace(undefined)]).join(' ; '); });
t('caMk', function () { var a = D.createAttributeNS(SVG, 's:ViewBox'), b = D.createAttributeNS(null, 'FooBar'), c = D.createAttributeNS(undefined, 'k'); return [a.name, a.localName, a.prefix, a.namespaceURI, Q(a.value), a.ownerElement, a.nodeName, a.nodeType, a.specified, S(a), b.name, b.localName, b.prefix, b.namespaceURI, c.namespaceURI].join(','); });
t('caBad', function () { return [[null, 'a:b'], [SVG, 'xml:a'], [XMLNS, 'a'], [SVG, 'xmlns'], [SVG, 'xmlns:a'], [XMLNS, 'xmlns'], [XMLNS, 'xmlns:a'], ['', 'a'], ['urn:x', 'a:b:c']].map(function (q) { try { var a = D.createAttributeNS(q[0], q[1]); return a.namespaceURI + '|' + a.prefix + '|' + a.localName; } catch (e) { return e.name + ':' + e.message; } }).join(' ;; '); });
t('caArgs', function () { return [[], [SVG]].map(function (a) { try { return D.createAttributeNS.apply(D, a); } catch (e) { return e.name + ':' + e.message; } }).join(' ; '); });
t('caNames', function () { return NAMES.map(function (q) { try { var a = D.createAttributeNS('urn:x', q); return a.prefix + '|' + a.localName; } catch (e) { return e.name[0]; } }).join(','); });
t('saNames', function () { return NAMES.map(function (q) { try { var e = D.createElement('i'); e.setAttributeNS('urn:x', q, 'v'); var a = e.attributes[0]; return a.prefix + '|' + a.localName; } catch (e) { return e.name[0]; } }).join(','); });
t('gnGet', function () { var u = $('u'), e = D.createElement('div'); e.setAttribute('foo', '1'); return [u.getAttributeNodeNS(XL, 'href') === u.attributes[1], u.getAttributeNodeNS(XL, 'href') === u.getAttributeNodeNS(XL, 'href'), u.getAttributeNodeNS(null, 'id') === u.attributes[0], u.getAttributeNodeNS('', 'id') === u.attributes[0], u.getAttributeNodeNS(undefined, 'id') === u.attributes[0], u.getAttributeNodeNS(XL, 'xlink:href'), u.getAttributeNodeNS(null, 'ID'), e.getAttributeNodeNS(null, 'FOO')].join(','); });
t('gnArgs', function () { return [[], [XL]].map(function (a) { try { return $('u').getAttributeNodeNS.apply($('u'), a); } catch (e) { return e.name + ':' + e.message; } }).join(' ; '); });
t('snSet', function () { var e = D.createElementNS(SVG, 'use'), a = D.createAttributeNS(XL, 'xlink:href'); a.value = '#a'; var r1 = e.setAttributeNodeNS(a), b = D.createAttributeNS(XL, 'q:href'); b.value = '#b'; var r2 = e.setAttributeNodeNS(b); return [r1, r2 === a, a.ownerElement, b.ownerElement === e, e.getAttributeNS(XL, 'href'), e.attributes.length, e.attributes[0] === b, e.attributes[0].name, e.getAttribute('xlink:href'), e.getAttribute('q:href'), a.value, a.name, a.namespaceURI, e.setAttributeNodeNS(b) === b, e.attributes.length].join(','); });
t('snSer', function () { var e = D.createElementNS(SVG, 'use'), b = D.createAttributeNS(XL, 'q:href'); e.setAttributeNodeNS(b); return e.outerHTML; });
t('snSame', function () { var e = D.createElement('div'); e.setAttribute('x', '1'); var a = e.attributes[0], b = D.createAttributeNS(null, 'x'); b.value = '2'; var r = e.setAttributeNodeNS(b); return [r === a, a.ownerElement, a.value, b.ownerElement === e, e.attributes[0] === b, e.getAttribute('x'), e.outerHTML].join(','); });
t('snPos', function () { var e = D.createElementNS(SVG, 'use'); e.setAttribute('a', '1'); e.setAttributeNS(XL, 'xlink:href', '#a'); e.setAttribute('b', '2'); var n = D.createAttributeNS(XL, 'q:href'); e.setAttributeNodeNS(n); return e.getAttributeNames().join('/'); });
t('snBad', function () { var e = D.createElementNS(SVG, 'use'), a = D.createAttributeNS(XL, 'xlink:href'); e.setAttributeNodeNS(a); return [[], [{}], [null], [a]].map(function (x) { try { return D.createElement('div').setAttributeNodeNS.apply(D.createElement('div'), x); } catch (e) { return e.name + ':' + e.message; } }).join(' ; '); });
t('snXmlns', function () { var e = D.createElement('div'), k = e.appendChild(D.createElement('i')), a = D.createAttributeNS(XMLNS, 'xmlns:z'); a.value = 'urn:z'; e.setAttributeNodeNS(a); return [Q(k.lookupNamespaceURI('z')), Q(k.lookupPrefix('urn:z')), e.outerHTML].join(','); });
t('snRemoved', function () { var e = D.createElementNS(SVG, 'use'); e.setAttributeNS(XL, 'xlink:href', '#a'); var a = e.attributes[0]; e.removeAttributeNS(XL, 'href'); return [a.name, a.namespaceURI, a.prefix, a.localName, a.value, a.ownerElement].join(','); });
// Namespace declarations an XML document keeps as attributes (bl-47e4).
function AT(e) { return Array.prototype.map.call(e.attributes, function (a) { return [a.name, a.prefix, a.localName, a.namespaceURI, a.value].join('|'); }).join(' ; '); }
function SER(n) { return new XMLSerializer().serializeToString(n); }
t('xdOrder', function () { var d = X('<r b="1" xmlns:a="urn:a" c="2" xmlns="urn:d" a:e="3"/>'); return AT(d.documentElement) + ' || ' + SER(d); });
t('xdKept', function () { var d = X('<r xmlns:a="urn:a" xmlns="urn:d"><a:k xmlns:a="urn:a"/><k xmlns:a="urn:b"><a:m/></k><n xmlns="urn:e"/></r>'), r = d.documentElement; return AT(r) + ' || ' + AT(r.firstChild) + ' || ' + SER(d) + ' || ' + r.innerHTML + ' || ' + r.firstChild.outerHTML + ' || ' + SER(r.childNodes[1].firstChild); });
t('xdUnused', function () { var d = X('<r xmlns:z="urn:z"><k/></r>'); return SER(d) + ' || ' + d.documentElement.firstChild.outerHTML; });
t('xdRemove', function () { var d = X('<r xmlns:a="urn:a"><a:k/></r>'), r = d.documentElement, e = X('<r xmlns="urn:d"><k/></r>'); r.removeAttributeNS(XMLNS, 'a'); e.documentElement.removeAttribute('xmlns'); return SER(d) + ' || ' + r.attributes.length + ' || ' + SER(e); });
t('xdAdopt', function () { var d = X('<r xmlns:a="urn:a"><a:k a:x="1"/></r>'), k = D.adoptNode(d.documentElement), h = D.createElement('div'); h.appendChild(k); return h.innerHTML + ' || ' + SER(k) + ' || ' + LK(k.firstChild); });
t('xdInner', function () { var d = X('<r/>'), r = d.documentElement; r.innerHTML = '<a:k xmlns:a="urn:a"/>'; return AT(r.firstChild) + ' || ' + SER(d); });
t('xdConflict', function () { var d = X('<r xmlns="urn:d"/>'), r = d.documentElement, e = X('<r xmlns:a="urn:a"/>'); r.setAttributeNS(XMLNS, 'xmlns', 'urn:z'); e.documentElement.setAttributeNS(XMLNS, 'xmlns:a', 'urn:z'); e.documentElement.appendChild(e.createElementNS('urn:a', 'a:k')); return SER(d) + ' || ' + SER(e); });
// A fragment's context element is taken with its namespace (bl-8d7b).
var MML = 'http://www.w3.org/1998/Math/MathML', FM = '<lineargradient viewbox="0" xlink:href="#a"/><foreignobject><p>x</p></foreignobject><div>d</div><title><b>t</b></title>';
function KT(e) { return Array.prototype.map.call(e.childNodes, function (c) { return c.nodeType === 1 ? (c.namespaceURI || 'null').slice(-6) + ':' + c.localName + '[' + Array.prototype.map.call(c.attributes, function (a) { return a.name; }).join(',') + ']' + (c.childNodes.length ? '(' + KT(c) + ')' : '') : JSON.stringify(c.data); }).join(' '); }
function IN(ns, name, m) { var e = D.createElementNS(ns, name); e.innerHTML = m === undefined ? FM : m; return KT(e); }
t('fcSvg', function () { return [IN(SVG, 'g'), IN(SVG, 'G'), IN(SVG, 'foreignObject'), IN(SVG, 'title'), IN(SVG, 'svg', '<svg viewbox="1"/>'), IN(SVG, 'script', '<b>x</b>'), IN(SVG, 'style', '<b>x</b>')].join(' || '); });
t('fcOther', function () { return [IN(MML, 'mi', '<mglyph/><b>x</b><svg/>'), IN(MML, 'math', '<mi>x</mi><b>x</b><annotation-xml encoding="text/html"><p>q</p></annotation-xml>'), IN(null, 'x'), IN('urn:x', 'x'), IN(XH, 'TEXTAREA', '<b>x</b>'), IN(XH, 'div')].join(' || '); });
t('fcPaths', function () { var r = [], s = D.createElementNS(SVG, 'svg'), e = s.appendChild(D.createElementNS(SVG, 'g')); e.insertAdjacentHTML('beforeend', FM); r.push(KT(e)); e.textContent = ''; e.insertAdjacentHTML('afterend', '<lineargradient/>'); r.push(KT(s)); s.textContent = ''; e = s.appendChild(D.createElementNS(SVG, 'g')); e.outerHTML = FM; r.push(KT(s)); s.textContent = ''; e = s.appendChild(D.createElementNS(SVG, 'g')); var g = D.createRange(); g.selectNodeContents(e); r.push(KT(g.createContextualFragment(FM))); var x = s.appendChild(D.createTextNode('q')); g.setStart(x, 0); r.push(KT(g.createContextualFragment('<lineargradient/>'))); e.setHTMLUnsafe(FM); r.push(KT(e)); return r.join(' || '); });
t('snSerNs', function () { var e = D.createElementNS(SVG, 'g'), h = D.createElement('div'); e.setAttributeNS('http://www.w3.org/XML/1998/namespace', 'q:lang', 'en'); e.setAttributeNS('http://www.w3.org/2000/xmlns/', 'xmlns:p', 'urn:p'); e.setAttributeNS('http://www.w3.org/2000/xmlns/', 'xmlns', SVG); e.setAttributeNS(XL, 'r:title', 't'); e.setAttributeNS('urn:o', 'o:x', '1'); e.setAttributeNS(XL, 'show', 's'); h.setAttributeNS(XL, 'k:href', 'z'); return e.outerHTML + ' ; ' + h.outerHTML; });
// createAttribute and the non-NS …AttributeNode methods (bl-f843).
function EM(f) { try { return f(); } catch (e) { return e.name + ':' + e.message; } }
t('naMembers', function () { var n = Object.getOwnPropertyNames(Element.prototype), d = Object.getOwnPropertyNames(Document.prototype); return [n.filter(function (k) { return /AttributeNode/.test(k); }), d.filter(function (k) { return /^createAttribute/.test(k); }), [D.createAttribute.length, $('p').getAttributeNode.length, $('p').setAttributeNode.length, $('p').removeAttributeNode.length]].join(' | '); });
t('naCreate', function () { var a = D.createAttribute('Cc'), b = X('<r/>').createAttribute('Bb'); return [a.name, a.localName, a.prefix, a.namespaceURI, Q(a.value), a.ownerElement, b.name, b.namespaceURI, D.createAttribute('x:Y').name, D.createAttribute('x:Y').prefix, EM(function () { return D.createAttribute('1 a'); }), EM(function () { return D.createAttribute(); }), D.createAttribute(null).name].join(','); });
t('naGet', function () { var e = D.createElement('div'), g = D.createElementNS(SVG, 'g'); e.setAttribute('foo', '1'); g.setAttribute('Foo', '2'); return [e.getAttributeNode('FOO') === e.attributes[0], e.getAttributeNode('nope'), g.getAttributeNode('foo'), g.getAttributeNode('Foo') === g.attributes[0], EM(function () { return e.getAttributeNode(); })].join(','); });
t('naSet', function () { var e = D.createElement('div'), a = D.createAttributeNS(null, 'Foo'); a.value = 'v'; var r = e.setAttributeNode(a); return [r, e.getAttributeNames(), e.getAttribute('Foo'), e.getAttribute('foo'), e.getAttributeNode('Foo'), a.ownerElement === e, e.outerHTML].join(','); });
t('naSame', function () { var e = D.createElement('div'); e.setAttribute('x', '1'); var a = e.attributes[0], b = D.createAttribute('x'); b.value = '2'; var r = e.setAttributeNode(b); return [r === a, a.ownerElement, a.value, e.attributes[0] === b, e.getAttribute('x'), e.setAttributeNode(b) === b, EM(function () { return D.createElement('p').setAttributeNode(b); }), EM(function () { return e.setAttributeNode({}); }), EM(function () { return e.setAttributeNode(); })].join(','); });
t('naRemove', function () { var e = D.createElementNS(SVG, 'use'); e.setAttributeNS(XL, 'xlink:href', '#a'); e.setAttribute('k', '1'); var a = e.attributes[0], r = e.removeAttributeNode(a); return [r === a, a.ownerElement, a.name, a.namespaceURI, a.value, e.getAttributeNames(), EM(function () { return e.removeAttributeNode(a); }), EM(function () { return e.removeAttributeNode(D.createAttribute('k')); }), EM(function () { return e.removeAttributeNode(null); }), EM(function () { return e.removeAttributeNode(); })].join(','); });
t('naNames', function () { return NAMES.map(function (q) { try { return D.createAttribute(q).name; } catch (e) { return e.name[0]; } }).join(','); });
// setAttribute and toggleAttribute take createAttribute's names (bl-0730).
function NM(f) { return function () { return NAMES.map(function (q) { try { return f(q); } catch (e) { return e.name[0]; } }).join(','); }; }
t('setNames', NM(function (q) { var e = D.createElement('div'); e.setAttribute(q, 'v'); return e.attributes[0].name; }));
t('togNames', NM(function (q) { var e = D.createElement('div'); e.toggleAttribute(q); return e.attributes[0].name; }));
t('xmlSetNames', NM(function (q) { var e = X('<r/>').documentElement; e.setAttribute(q, 'v'); return e.attributes[0].name; }));
t('setMsg', function () { var e = D.createElement('div'), log = []; try { e.setAttribute('a b', { toString: function () { log.push('value'); return 'v'; } }); } catch (x) { log.push(x.name + ':' + x.message); } try { e.toggleAttribute('', true); } catch (x) { log.push(x.name + ':' + x.message); } return log.join(' | ') + ' | ' + e.attributes.length; });
t('errShape', function () { try { D.createElement('div').setAttribute('', ''); } catch (x) { return [x.code, x instanceof DOMException, Object.prototype.toString.call(x)].join(','); } });
t('rmPaths', function () { var e = D.createElementNS(SVG, 'use'); e.setAttributeNS(XL, 'xlink:href', '#a'); var a = e.attributes[0]; e.removeAttribute('xlink:href'); var d = D.createElement('div'); d.setAttribute('x', '1'); var b = d.attributes[0]; d.toggleAttribute('x'); d.setAttribute('x', '2'); var i = D.createElement('input'); i.setAttribute('disabled', 'v'); var h = i.getAttributeNode('disabled'); i.disabled = false; return [a.name, a.namespaceURI, a.prefix, a.localName, a.value, a.ownerElement, b.value, b.ownerElement, d.attributes[0] === b, d.getAttributeNode('x') === b, h.ownerElement, Q(h.value)].join(','); });
// The prefix XML serialization writes (bl-e664): Gecko's, which reuses a
// prefix bound to the namespace in scope and invents a0, a1… on a conflict.
function XR(m) { return X(m).documentElement; }
function XS(f) { return function () { return f.map(function (g) { try { return SER(g()); } catch (e) { return 'THROW ' + e.name; } }).join(' || '); }; }
function KID(r, ns, q) { r.appendChild(r.ownerDocument.createElementNS(ns, q)); return r; }
t('xpElem', XS([
  function () { return KID(XR('<r xmlns:p="urn:a"/>'), 'urn:a', 'k'); },
  function () { return KID(XR('<r xmlns:p="urn:a"/>'), 'urn:a', 'q:k'); },
  function () { return KID(XR('<r xmlns="urn:d"/>'), 'urn:e', 'k'); },
  function () { var r = XR('<r xmlns="urn:d"><k/><j/></r>'); r.firstChild.setAttributeNS(XMLNS, 'xmlns', 'urn:z'); r.lastChild.setAttributeNS(XMLNS, 'xmlns', 'urn:y'); return r; },
  function () { return KID(XR('<r xmlns="urn:d"/>'), null, 'k'); },
  function () { var r = XR('<r xmlns:p="urn:a"><p:k/></r>'); r.firstChild.setAttributeNS(XMLNS, 'xmlns:p', 'urn:z'); return r; },
  function () { var r = KID(XR('<r xmlns:p="urn:a" xmlns:q="urn:a"/>'), 'urn:a', 'k'); r.setAttributeNS('urn:a', 'q:x', '1'); return r; },
  function () { var e = D.createElementNS('urn:a', 'p:k'); e.setAttributeNS(XMLNS, 'xmlns:p', 'urn:z'); return e; },
  function () { return XR('<r xmlns:p="urn:a"><k xmlns="urn:a"/></r>'); },
  function () { var r = XR('<r/>'); r.setAttributeNS(XMLNS, 'xmlns', 'urn:z'); return r; },
  function () { var r = XR('<s:r xmlns:s="urn:s"/>'); r.setAttribute('xmlns', 'urn:q'); return KID(r, 'urn:q', 'k'); },
  function () { var r = XR('<r/>'); r.setAttribute('xmlns', 'urn:q'); return KID(r, 'urn:q', 'k'); },
]));
t('xpAttr', XS([
  function () { var r = XR('<r xmlns:p="urn:a"/>'); r.setAttributeNS('urn:a', 'x', '1'); return r; },
  function () { var r = XR('<r/>'); r.setAttributeNS('urn:b', 'x', '1'); r.setAttributeNS('urn:c', 'y', '1'); return r; },
  function () { var r = XR('<r/>'); r.setAttributeNS('urn:b', 'p:x', '1'); r.setAttributeNS('urn:c', 'p:y', '2'); return r; },
  function () { var r = XR('<r xmlns="urn:a"/>'); r.setAttributeNS('urn:a', 'x', '1'); return r; },
  function () { var r = XR('<r xmlns:a0="urn:q"/>'); r.setAttributeNS('urn:b', 'x', '1'); return r; },
  function () { var r = XR('<r xmlns:p="urn:a"/>'); r.setAttributeNS('urn:b', 'p:x', '1'); return r; },
]));
resolve(out);
