// <select>/<option> scripting (bl-425a): run on Firefox 153.0esr (identity.md
// §3.19 rig) over select/page.html; its answers kept verbatim in
// firefox153.json. `<iface>.names` is a prototype's own keys in order,
// `<iface>.desc.<k>` each one's descriptor; every other key builds its own
// fixture and reads one behaviour back as a row.
var out = {}, D = document;
function show(v) {
  if (v === undefined) return 'undef';
  if (v === null) return 'null';
  if (typeof v === 'string') return JSON.stringify(v);
  if (typeof v === 'object' && v.nodeType === 1) return '<' + v.localName + (v.id ? '#' + v.id : '') + '>';
  return String(v);
}
function t(k, f) { try { out[k] = f(); } catch (e) { out[k] = 'THROW ' + e.name + '|' + e.message; } }
function label(k) { return typeof k === 'symbol' ? '@@' + k.description.slice(7) : k; }
function shape(tag, P) {
  t(tag + '.names', function () { return Reflect.ownKeys(P).map(label).join(' '); });
  Reflect.ownKeys(P).forEach(function (k) {
    t(tag + '.desc.' + label(k), function () {
      var d = Object.getOwnPropertyDescriptor(P, k), f = function (x) { return x ? x.name + '/' + x.length : 'none'; };
      return (d.enumerable ? 'E' : '-') + (d.configurable ? 'C' : '-') + ('writable' in d ? (d.writable ? 'W' : '-') + ' ' +
        (typeof d.value === 'function' ? f(d.value) : show(d.value)) : ' get ' + f(d.get) + ' set ' + f(d.set));
    });
  });
}
shape('sel', HTMLSelectElement.prototype);
shape('opt', HTMLOptionElement.prototype);
shape('og', HTMLOptGroupElement.prototype);
shape('hoc', HTMLOptionsCollection.prototype);
t('hoc.parent', function () { return Object.getPrototypeOf(HTMLOptionsCollection.prototype) === HTMLCollection.prototype; });
t('hoc.new', function () { return new HTMLOptionsCollection(); });
// A select from markup, in a detached div unless `attach`.
function sel(html, attr) {
  var d = D.createElement('div');
  d.innerHTML = '<select ' + (attr || '') + '>' + html + '</select>';
  return d.firstChild;
}
function ids(c) { return [].map.call(c, function (o) { return o.id || o.text; }).join(','); }
function state(s) { return s.selectedIndex + ':' + show(s.value) + ':' + ids(s.selectedOptions); }
var ABC = '<option id=a>A</option><option id=b value=bv>B</option><option id=c>C</option>';
t('ebay', function () {
  var s = sel('<option value=0>All</option>');
  var r = [typeof s.options, s.options.length];
  if (s.options.length === 1) s.add(new Option('Books', '267'));
  return r.concat(s.options.length, s.options[1].value, s.options[1].text).join('|');
});
t('options', function () {
  var s = sel(ABC), o = s.options;
  return [Object.prototype.toString.call(o), o.length, s.length, o === s.options, ids(o), show(o[1]), show(o.item(2)), show(o.item(9)),
    show(o.namedItem('b')), show(o.namedItem('z')), show(s.item(0)), show(s.namedItem('c')), show(s[0]), show(s[7]), 0 in s, Object.keys(o).join(',')].join('|');
});
t('options.live', function () {
  var s = sel(ABC), o = s.options, n = o.length;
  s.appendChild(new Option('D'));
  var m = o.length, last = show(o[3]);
  s.firstChild.remove();
  return [n, m, last, o.length, show(o[0])].join('|');
});
t('options.loop', function () {
  var s = sel(ABC), o = s.options, k = 0;
  while (o.length && k < 9) { o.remove(0); k++; }
  return k + '|' + s.length;
});
t('list.deep', function () {
  var s = sel('<option id=a>A</option><optgroup id=g><option id=b>B</option></optgroup>');
  var div = D.createElement('div'); div.innerHTML = '<option id=d>D</option>'; s.appendChild(div);
  var g = s.querySelector('optgroup'), nest = D.createElement('optgroup'); nest.appendChild(new Option('N')); g.appendChild(nest);
  var dl = D.createElement('datalist'); dl.appendChild(new Option('L')); s.appendChild(dl);
  return ids(s.options) + '|' + s.length + '|' + D.getElementById('d') + '|' + div.firstChild.index;
});
t('default', function () {
  return [state(sel(ABC)), state(sel('<option id=a disabled>A</option><option id=b>B</option>')), state(sel(ABC, 'size=3')),
    state(sel(ABC, 'multiple')), state(sel(ABC, 'size=1 multiple')), state(sel('')),
    state(sel('<option id=a selected>A</option><option id=b selected>B</option>')),
    state(sel('<option id=a selected>A</option><option id=b selected>B</option>', 'multiple')),
    state(sel('<optgroup disabled><option id=a>A</option></optgroup><option id=b>B</option>')),
    state(sel('<option id=a disabled>A</option>'))].join(' ');
});
t('selectedIndex.set', function () {
  var s = sel(ABC), r = [];
  [2, -1, 0, 9, '1', 1.7, null, -5].forEach(function (v) { s.selectedIndex = v; r.push(state(s)); });
  return r.join(' ');
});
t('selectedIndex.multi', function () {
  var s = sel(ABC, 'multiple'), r = [];
  s.options[2].selected = true; s.options[1].selected = true; r.push(state(s));
  s.selectedIndex = 2; r.push(state(s));
  s.selectedIndex = -1; r.push(state(s));
  return r.join(' ');
});
t('value.set', function () {
  var s = sel(ABC), r = [];
  ['bv', 'C', 'A', 'zz', 'B', null].forEach(function (v) { s.value = v; r.push(state(s)); });
  var m = sel(ABC, 'multiple'); m.options[0].selected = m.options[2].selected = true; m.value = 'bv'; r.push(state(m));
  return r.join(' ');
});
t('selected.set', function () {
  var s = sel(ABC), r = [];
  s.options[2].selected = true; r.push(state(s));
  s.options[2].selected = false; r.push(state(s));
  s.options[1].defaultSelected = true; r.push(state(s), s.options[1].selected, s.options[1].getAttribute('selected'));
  s.options[0].selected = true; s.options[2].defaultSelected = true; r.push(state(s));
  return r.join(' ');
});
t('reset', function () {
  var f = D.createElement('form');
  f.innerHTML = '<select>' + ABC + '</select><select multiple><option selected>X</option><option>Y</option></select>';
  var s = f.firstChild, m = f.lastChild;
  s.selectedIndex = 2; m.options[0].selected = false; m.options[1].selected = true;
  var before = state(s) + ' ' + state(m);
  f.reset();
  return before + ' / ' + state(s) + ' ' + state(m);
});
t('insert', function () {
  var s = sel(ABC), r = [];
  var o = new Option('S', 's', true, true); s.appendChild(o); r.push(state(s));
  var p = D.createElement('option'); p.text = 'P'; s.insertBefore(p, s.firstChild); r.push(state(s));
  s.removeChild(o); r.push(state(s));
  var e = sel(''); e.appendChild(new Option('X')); r.push(state(e));
  var x = sel(ABC); x.options[1].selected = true; x.options[1].remove(); r.push(state(x));
  return r.join(' ');
});
t('add', function () {
  var s = sel(ABC), r = [];
  s.add(new Option('1')); r.push(ids(s));
  s.add(new Option('2'), 0); r.push(ids(s));
  s.add(new Option('3'), s.options[2]); r.push(ids(s));
  s.add(new Option('4'), 99); r.push(ids(s));
  s.add(new Option('5'), null); r.push(ids(s));
  var g = D.createElement('optgroup'); g.appendChild(new Option('6')); s.add(g, 1); r.push(ids(s));
  s.options.add(new Option('7'), 1); r.push(ids(s));
  var in_g = g.firstChild; s.add(new Option('8'), in_g); r.push(ids(s), in_g.previousSibling && in_g.previousSibling.text);
  return r.join(' ') + ' ' + show(s.add(new Option('9')));
});
t('add.errors', function () {
  var s = sel(ABC), r = [];
  [function () { s.add(); }, function () { s.add(D.createElement('div')); }, function () { s.add('x'); },
    function () { s.add(new Option('x'), sel(ABC).options[0]); }, function () { s.add(s.parentNode); },
    function () { s.options.add(); }].forEach(function (f) {
    try { r.push('ok:' + f()); } catch (e) { r.push(e.name + ':' + e.message); }
  });
  return r.join(' | ') + ' | ' + s.length;
});
t('remove', function () {
  var d = D.createElement('div'); d.innerHTML = '<select>' + ABC + '</select>';
  var s = d.firstChild, r = [];
  s.remove(1); r.push(ids(s));
  s.remove(9); s.remove(-1); r.push(ids(s));
  s.options.remove(0); r.push(ids(s));
  s.remove('0'); r.push(ids(s), s.parentNode === d);
  var s2 = sel(ABC); d.appendChild(s2); s2.remove(); r.push(s2.parentNode, s2.length);
  return r.join(' ') + ' ' + HTMLSelectElement.prototype.remove.length + ' ' + HTMLOptionsCollection.prototype.remove.length;
});
t('length.set', function () {
  var s = sel(ABC), r = [];
  s.length = 1; r.push(ids(s));
  s.length = 3; r.push(s.length, show(s.options[2].text), show(s.options[2].value), s.lastChild.localName);
  s.options.length = 0; r.push(s.length, s.childNodes.length);
  try { s.length = 100001; } catch (e) { r.push(e.name); }
  r.push(s.length);
  return r.join(' ');
});
t('indexset', function () {
  var s = sel(ABC), r = [];
  s.options[1] = new Option('X'); r.push(ids(s));
  s.options[5] = new Option('Y'); r.push(ids(s), s.length);
  s.options[0] = null; r.push(ids(s));
  s[0] = new Option('Z'); r.push(ids(s));
  try { s.options[0] = 'q'; } catch (e) { r.push(e.name + ':' + e.message); }
  return r.join(' ');
});
t('hoc.selectedIndex', function () {
  var s = sel(ABC), o = s.options; o.selectedIndex = 2;
  return o.selectedIndex + '|' + s.selectedIndex;
});
t('selectedOptions', function () {
  var s = sel(ABC, 'multiple'), c = s.selectedOptions, r = [Object.prototype.toString.call(c), c.length, c === s.selectedOptions];
  s.options[0].selected = true; s.options[2].selected = true; r.push(c.length, ids(c), ids(s.selectedOptions));
  return r.join('|');
});
t('type', function () {
  var s = sel(ABC), r = [s.type, s.multiple];
  s.multiple = true; r.push(s.type, s.getAttribute('multiple'), s.size);
  s.size = 3; r.push(s.getAttribute('size'), s.size);
  s.setAttribute('size', 'x'); r.push(s.size);
  try { s.type = 'x'; r.push(s.type); } catch (e) { r.push(e.name); }
  return r.join('|');
});
t('select.attrs', function () {
  var s = sel(ABC);
  return [s.autofocus, s.required, show(s.autocomplete), show(s.name), s.disabled, s.willValidate, s.labels && s.labels.length,
    Object.prototype.toString.call(s.labels), show(s.validationMessage), s.validity && s.validity.valid].join('|');
});
t('text', function () {
  var o = D.createElement('option'), r = [];
  o.innerHTML = '  a \n\t b  <b> c </b><script>x<\/script>  '; r.push(show(o.text), show(o.textContent.length), show(o.label), show(o.value));
  o.text = ' n  m '; r.push(show(o.innerHTML), show(o.text));
  var s = D.createElementNS('http://www.w3.org/2000/svg', 'svg'); s.appendChild(D.createElementNS('http://www.w3.org/2000/svg', 'script')).textContent = 'q';
  o.appendChild(s); r.push(show(o.text));
  o.label = 'L'; r.push(show(o.label), show(o.getAttribute('label')), show(o.text));
  o.label = ''; r.push(show(o.label), show(o.text));
  o.value = 'v'; r.push(show(o.value), show(o.getAttribute('value')));
  o.removeAttribute('label'); o.textContent = '\u00a0x\u00a0'; r.push(show(o.text), show(o.label));
  return r.join(' ');
});
t('index', function () {
  var s = sel(ABC + '<optgroup><option id=g>G</option></optgroup>');
  return [s.options[0].index, s.options[2].index, s.querySelector('#g').index, new Option('x').index, D.createElement('option').index].join('|');
});
t('form', function () {
  var f = D.createElement('form');
  f.innerHTML = '<select><optgroup><option>A</option></optgroup></select><datalist><option>Z</option></datalist>';
  return [show(f.querySelector('option').form), show(f.querySelector('datalist option').form), show(new Option().form)].join('|');
});
t('ctor', function () {
  var r = [typeof Option, Option.length, Option.name, Option.prototype === HTMLOptionElement.prototype, Object.getPrototypeOf(Option) === Function.prototype];
  var o = new Option();
  r.push(show(o.outerHTML), o.selected, o.defaultSelected);
  o = new Option('t', 'v', true, false); r.push(show(o.outerHTML), o.selected);
  o = new Option('t', undefined, false, true); r.push(show(o.outerHTML), o.selected, o.ownerDocument === D);
  o = new Option(undefined, null); r.push(show(o.outerHTML));
  try { Option('x'); } catch (e) { r.push(e.name + ':' + e.message); }
  var d = Object.getOwnPropertyDescriptor(window, 'Option');
  r.push((d.enumerable ? 'E' : '-') + (d.configurable ? 'C' : '-') + (d.writable ? 'W' : '-'));
  r.push(new Option() instanceof HTMLOptionElement, Object.prototype.toString.call(new Option()));
  return r.join(' ');
});
t('optgroup', function () {
  var g = D.createElement('optgroup'), r = [show(g.label), g.disabled];
  g.label = 'x'; g.disabled = true; r.push(g.outerHTML);
  return r.join('|');
});
t('select.value', function () {
  return [show(sel('').value), show(sel('<option>  x  y </option>').value), show(sel('<option value="">e</option>').value),
    show(sel(ABC, 'size=3').value), show(sel(ABC, 'multiple').value)].join('|');
});
resolve(out);
