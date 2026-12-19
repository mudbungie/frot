// DOMException probe (bl-7658): run on Firefox 153.0esr (identity.md §3.19 rig)
// as a page script over domex/page.html; its answers kept verbatim in
// firefox153.json. A thrown error is read as name, code, message, whether it
// is a DOMException, its tag and its own keys.
var out = {}, D = document, DE = DOMException;
function S(v) { return Object.prototype.toString.call(v); }
function shape(x) {
  return [x.name, x.code, x.message, x instanceof DE, x instanceof Error, S(x), String(x),
    Object.getPrototypeOf(x) === DE.prototype, JSON.stringify(Object.keys(x))].join('|');
}
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : String(v); } catch (e) { out[k] = 'THROW ' + shape(e); } }
t('ctor', function () {
  return [typeof DE, DE.length, DE.name, Object.getPrototypeOf(DE) === Function.prototype,
    Object.getPrototypeOf(DE.prototype) === Error.prototype, S(DE.prototype)].join('|');
});
t('ctorKeys', function () { return Object.getOwnPropertyNames(DE).join(','); });
t('protoKeys', function () { return Object.getOwnPropertyNames(DE.prototype).join(','); });
t('made', function () { return shape(new DE('m', 'InvalidCharacterError')); });
t('madeBare', function () { return shape(new DE()); });
t('madeOdd', function () { return shape(new DE('m', 'Whatever')); });
t('codes', function () {
  return ['IndexSizeError', 'HierarchyRequestError', 'NotFoundError', 'SyntaxError', 'NamespaceError',
    'DataCloneError', 'AbortError', 'TimeoutError', 'DataError', 'OperationError', 'NotAllowedError',
    'EncodingError'].map(function (n) { return new DE('', n).code; }).join(',');
});
t('constants', function () { return [DE.INVALID_CHARACTER_ERR, DE.prototype.SYNTAX_ERR, DE.DATA_CLONE_ERR].join(','); });
t('setAttr', function () { D.createElement('div').setAttribute('', ''); });
t('cycle', function () { var d = $('d'); d.firstChild.appendChild(d); });
t('notChild', function () { $('d').removeChild($('p')); });
// The node a mutation names must be the parent's child, asked after the
// parent's kind and the cycle rule and before the rest (bl-140d).
t('notChildText', function () { $('p').firstChild.removeChild($('i')); });
t('notChildIb', function () { $('d').insertBefore(D.createElement('b'), $('p')); });
t('notChildIbText', function () { $('p').firstChild.insertBefore(D.createElement('b'), $('i')); });
t('notChildIbCycle', function () { $('i').insertBefore($('d'), $('p')); });
t('notChildIbDoc', function () { D.insertBefore(D.createTextNode('x'), $('p')); });
t('notChildRc', function () { $('d').replaceChild(D.createElement('b'), $('p')); });
t('notChildRcText', function () { $('p').firstChild.replaceChild(D.createElement('b'), $('i')); });
t('notChildRcDoc', function () { D.replaceChild(D.createTextNode('x'), $('p')); });
t('notChildMoved', function () {
  return [$('p').parentNode.nodeName, $('i').parentNode.id, D.body.childNodes.length, $('d').childNodes.length].join();
});
t('nsBad', function () { D.createElementNS('', 'a:b'); });
t('range', function () { D.createRange().setStart(D.body, 99); });
t('atob', function () { atob('!'); });
t('atobNone', function () { atob(); });
t('btoaWide', function () { btoa('\u0100'); });
t('btoaNone', function () { btoa(); });
t('atobFrame', function () {
  var f = D.createElement('iframe'); D.body.appendChild(f);
  try { f.contentWindow.atob('a'); } finally { f.remove(); }
});
t('qsDoc', function () { D.querySelector('::'); });
t('qsaEl', function () { return $('d').querySelectorAll('a[b').length; });
t('qsaDoc', function () { D.querySelectorAll('#'); });
t('qsEl', function () { return $('d').querySelector('[x="'); });
t('matches', function () { $('i').matches('>>'); });
t('closest', function () { $('i').closest(''); });
t('qsFrag', function () { D.createDocumentFragment().querySelector('%'); });
function $(i) { return D.getElementById(i); }
resolve(out);
