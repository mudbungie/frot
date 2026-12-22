// HTMLFormElement's attributes (bl-7202): run on Firefox 153.0esr (identity.md
// §3.19 rig) over formattr/page.html; its answers kept verbatim in
// firefox153.json. `names` is the prototype's own keys in order, `desc.<k>`
// each one's descriptor, `get.<k>` the getter over a row of attribute values
// (absent first), `set.<k>` the attribute after a row of writes.
var out = {}, D = document, P = HTMLFormElement.prototype;
function show(v) { return v === undefined ? 'undef' : v === null ? 'null' : typeof v === 'string' ? JSON.stringify(v) : String(v); }
function t(k, f) { try { out[k] = f(); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function label(k) { return typeof k === 'symbol' ? '@@' + k.description.slice(7) : k; }
t('names', function () { return Reflect.ownKeys(P).map(label).join(' '); });
Reflect.ownKeys(P).forEach(function (k) {
  t('desc.' + label(k), function () {
    var d = Object.getOwnPropertyDescriptor(P, k), f = function (x) { return x ? x.name + '/' + x.length : 'none'; };
    return (d.enumerable ? 'E' : '-') + (d.configurable ? 'C' : '-') + ('writable' in d ? (d.writable ? 'W' : '-') + ' ' +
      (typeof d.value === 'function' ? f(d.value) : show(d.value)) : ' get ' + f(d.get) + ' set ' + f(d.set));
  });
});
var WORDS = {
  method: ['', 'GET', 'Post', 'DIALOG', 'put', ' get'],
  enctype: ['', 'APPLICATION/X-WWW-FORM-URLENCODED', 'Multipart/Form-Data', 'TEXT/PLAIN', 'text/html', 'x'],
  autocomplete: ['', 'ON', 'Off', 'x', 'name'],
  'accept-charset': ['', 'UTF-8', 'a b'],
  name: ['', 'N x'],
  target: ['', '_BLANK', 'Top x'],
  rel: ['', 'NoOpener  x', 'noreferrer'],
  novalidate: ['', 'x', 'false'],
  action: [''],
};
var PROPS = { method: 'method', enctype: 'enctype', encoding: 'enctype', autocomplete: 'autocomplete', acceptCharset: 'accept-charset',
  name: 'name', target: 'target', rel: 'rel', noValidate: 'novalidate' };
Object.keys(PROPS).forEach(function (p) {
  var a = PROPS[p];
  t('get.' + p, function () {
    var f = D.createElement('form'), row = [show(f[p])];
    WORDS[a].forEach(function (w) { f.setAttribute(a, w); row.push(show(f[p])); });
    return row.join(' ');
  });
  t('set.' + p, function () {
    return ['POST', 'x', '', null, undefined, 0, true, false].map(function (v) {
      var f = D.createElement('form');
      try { f[p] = v; } catch (e) { return 'THROW ' + e.name + '|' + e.message; }
      return show(f.getAttribute(a)) + '>' + show(f[p]);
    }).join(' ');
  });
});
t('relList', function () {
  var f = D.createElement('form'), l = f.relList, r = [Object.prototype.toString.call(l), l === f.relList, l.length];
  f.rel = 'noopener  x X';
  r.push(l.length, show(l.value), l.supports('noopener'), l.supports('opener'), l.supports('x'));
  f.relList = 'a b';
  r.push(show(f.getAttribute('rel')), l.length);
  l.add('c');
  r.push(show(f.rel));
  return r.join('|');
});
t('length', function () {
  var f = D.createElement('form');
  f.innerHTML = '<input><input type=image><button></button><p><select></select></p>';
  var n = f.length;
  f.length = 9;
  return n + '|' + f.length + '|' + f.hasAttribute('length');
});
t('readonly', function () {
  'use strict';
  var f = D.createElement('form');
  return ['elements', 'length', 'relList'].map(function (k) {
    try { f[k] = 'q'; return k + ' ok'; } catch (e) { return k + ' ' + e.name; }
  }).join('|');
});
t('challenge', function () {
  var f = D.getElementById('destForm'), b = D.getElementById('bare');
  return [show(f.method), f.method.toLowerCase() === 'get', show(f.getAttribute('method')), show(f.action.split(location.origin).join('').replace(/^file:\/\//, '')),
    show(b.method), show(b.enctype), show(b.encoding), show(b.target), show(b.noValidate), show(b.autocomplete)].join('|');
});
t('own', function () {
  var f = D.createElement('form');
  return Object.keys(f).length + '|' + ('method' in f) + '|' + Object.prototype.hasOwnProperty.call(f, 'method') + '|' + typeof P.submit + '|' + String(f);
});
resolve(out);
