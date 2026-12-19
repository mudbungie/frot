// HTMLElement.hidden (bl-ee63): its getter over attribute values, its setter
// over every kind of value, and where it is defined.
var out = {}, D = document;
function t(k, f) { try { var v = f(); out[k] = v === undefined ? 'undef' : v === null ? 'null' : String(v); } catch (e) { out[k] = 'THROW ' + e.name + ':' + e.message; } }
// The attribute: absent '-', present '+', or its value when that is
// until-found in any case (what a true sets is setTrue's alone: bl-5e8c).
function A(e) { var v = e.getAttribute('hidden'); return v === null ? '-' : /^until-found$/i.test(v) ? JSON.stringify(v) : '+'; }
function G(e) { var v = e.hidden; return typeof v + ':' + String(v); }
t('parsed', function () { return ['a', 'b', 'c', 'd'].map(function (i) { return G(D.getElementById(i)); }).join(' '); });
t('get', function () {
  return ['', 'until-found', 'UNTIL-found', 'until-found ', 'untilfound', 'x', 'hidden', 'true'].map(function (v) {
    var e = D.createElement('div'); e.setAttribute('hidden', v); return JSON.stringify(v) + '>' + G(e);
  }).join(' ');
});
var VALS = [['true', true], ['false', false], ['until-found', 'until-found'], ['UNTIL-FOUND', 'UNTIL-FOUND'],
  ['Until-Found', 'Until-Found'], ["''", ''], ['x', 'x'], ["'false'", 'false'], ["'0'", '0'], ['0', 0], ['-0', -0], ['1', 1],
  ['-1', -1], ['NaN', NaN], ['Inf', Infinity], ['null', null], ['undef', undefined], ['{}', {}], ['[]', []],
  ['[0]', [0]], ['obj-uf', { toString: function () { return 'until-found'; } }], ['newStr', new String('until-found')],
  ['newBool', new Boolean(false)], ['sym', Symbol('s')], ['big0', 0n]];
function S(pre) { return function () { return VALS.map(function (p) { var e = D.createElement('div'); if (pre !== null) e.setAttribute('hidden', pre); try { e.hidden = p[1]; } catch (x) { return p[0] + '>THROW ' + x.name; } return p[0] + '>' + A(e) + '/' + G(e); }).join(' '); }; }
t('set', S(null));
t('setOverUntil', S('until-found'));
t('setOverX', S('x'));
t('own', function () {
  var r = [];
  [['HTMLElement', HTMLElement], ['Element', Element], ['SVGElement', SVGElement], ['MathMLElement', MathMLElement], ['HTMLDivElement', HTMLDivElement]].forEach(function (p) {
    var d = Object.getOwnPropertyDescriptor(p[1].prototype, 'hidden');
    r.push(p[0] + ':' + (d ? [typeof d.get, typeof d.set, d.enumerable, d.configurable, d.get.name, d.set.name, d.get.length, d.set.length].join('/') : '-'));
  });
  return r.join(' ');
});
t('setTrue', function () { var e = D.createElement('div'); e.hidden = true; var f = D.createElement('div'); f.hidden = 'x'; return JSON.stringify([e.getAttribute('hidden'), f.getAttribute('hidden')]); });
t('svgMath', function () { var s = D.createElementNS('http://www.w3.org/2000/svg', 'rect'); s.hidden = true; var m = D.createElementNS('http://www.w3.org/1998/Math/MathML', 'mi'); m.hidden = true; return [A(s), typeof s.hidden, A(m), typeof m.hidden].join(','); });
t('foreign', function () { try { return Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'hidden').get.call({}); } catch (x) { return x.name + ':' + x.message; } });
t('setNoArg', function () { var e = D.createElement('div'); Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'hidden').set.call(e); return A(e); });
t('xmlDoc', function () { var x = new DOMParser().parseFromString('<r xmlns="http://www.w3.org/1999/xhtml"><div/></r>', 'application/xhtml+xml'); var e = x.documentElement.firstChild; e.hidden = 'UNTIL-FOUND'; return A(e) + '/' + G(e); });
t('layout', function () { var r = []; ['a', 'b', 'd', 'p'].forEach(function (i) { var e = D.getElementById(i); r.push(i + ':' + getComputedStyle(e).display + ':' + getComputedStyle(e).contentVisibility); }); return r.join(' '); });
resolve(out);
