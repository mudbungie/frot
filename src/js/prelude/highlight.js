// Highlight and HighlightRegistry (bl-07bb, js.md §21): the CSS Custom
// Highlight API's two interfaces, shaped as Firefox 153.0esr measured
// (js/tests/cssns/). They hold what a page puts in them — a Highlight is a
// setlike of ranges backed by a real Set, the registry (`CSS.highlights`,
// cssns.js) a maplike backed by a real Map, so their iterators are the
// engine's own `Set Iterator` / `Map Iterator` exactly as Gecko's are — but
// nothing is ever painted, and `highlightsFromPoint` always answers `[]`:
// frot has no hit testing. After range.js (AbstractRange).
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  function own(o, iface, member) {
    var st = slots(o);
    if (st.iface !== iface) {
      throw new TypeError("'" + member + "' called on an object that does not implement interface " + iface + '.');
    }
    return st.store;
  }
  function typed(where, n, v, iface) {
    if (v === null || (typeof v !== 'object' && typeof v !== 'function')) {
      throw new TypeError(where + ': Argument ' + n + ' is not an object.');
    }
    if (!(v instanceof g[iface])) {
      throw new TypeError(where + ': Argument ' + n + ' does not implement interface ' + iface + '.');
    }
    return v;
  }
  function argc(where, need, got) {
    if (got < need) {
      throw new TypeError(where + ': At least ' + need + ' argument' + (need > 1 ? 's' : '') +
        ' required, but only ' + got + ' passed');
    }
  }
  // The members a setlike and a maplike share, over the backing collection.
  // `key` converts a key as the WebIDL type does (a registry's are strings).
  function collection(name, key) {
    return {
      clear: function clear() { own(this, name, 'clear').clear(); },
      delete: function delete_(k) { return own(this, name, 'delete').delete(key(k)); },
      entries: function entries() { return own(this, name, 'entries').entries(); },
      keys: function keys() { return own(this, name, 'keys').keys(); },
      values: function values() { return own(this, name, 'values').values(); },
      forEach: function forEach(cb, self) {
        var that = this;
        own(this, name, 'forEach').forEach(function (v, k) { cb.call(self, v, k, that); });
      },
      has: function has(k) { return own(this, name, 'has').has(key(k)); },
    };
  }
  function size(name) {
    return { size: function () { return own(this, name, 'get size').size; } };
  }
  function iterator(Ctor, member) {
    Object.defineProperty(Ctor.prototype, Symbol.iterator, {
      value: Ctor.prototype[member], writable: true, configurable: true,
    });
  }

  var Highlight = g.__frot_iface('Highlight', null, function (inst, args) {
    var set = new Set();
    for (var i = 0; i < args.length; i++) {
      set.add(typed('Highlight constructor', i + 1, args[i], 'AbstractRange'));
    }
    var st = slots(inst);
    st.iface = 'Highlight';
    st.store = set;
    st.priority = 0;
    st.type = 'highlight';
  });
  var hl = collection('Highlight', function (r) { return r; });
  g.__frot_ifaceops(Highlight.prototype, {
    add: function add(r) {
      var set = own(this, 'Highlight', 'add');
      argc('Highlight.add', 1, arguments.length);
      set.add(typed('Highlight.add', 1, r, 'AbstractRange'));
      return this;
    },
    clear: hl.clear, delete: hl.delete, entries: hl.entries, keys: hl.keys,
    values: hl.values, forEach: hl.forEach, has: hl.has,
  });
  var TYPES = ['highlight', 'spelling-error', 'grammar-error'];
  [
    ['priority', function (v) { return v | 0; }],
    ['type', function (v, old) { v = String(v); return TYPES.indexOf(v) < 0 ? old : v; }],
  ].forEach(function (a) {
    Object.defineProperty(Highlight.prototype, a[0], {
      get: g.__frot_brand(function () { own(this, 'Highlight', 'get ' + a[0]); return slots(this)[a[0]]; }, 'get ' + a[0]),
      set: g.__frot_brand(function (v) {
        own(this, 'Highlight', 'set ' + a[0]);
        slots(this)[a[0]] = a[1](v, slots(this)[a[0]]);
      }, 'set ' + a[0]),
      enumerable: true,
      configurable: true,
    });
  });
  g.__frot_ifaceattrs(Highlight.prototype, size('Highlight'));
  iterator(Highlight, 'values');

  var HighlightRegistry = g.__frot_iface('HighlightRegistry');
  var reg = collection('HighlightRegistry', String);
  g.__frot_ifaceops(HighlightRegistry.prototype, {
    set: function set(k, h) {
      var map = own(this, 'HighlightRegistry', 'set');
      argc('HighlightRegistry.set', 2, arguments.length);
      map.set(String(k), typed('HighlightRegistry.set', 2, h, 'Highlight'));
      return this;
    },
    clear: reg.clear, delete: reg.delete,
    highlightsFromPoint: function highlightsFromPoint(x, y) {
      own(this, 'HighlightRegistry', 'highlightsFromPoint');
      argc('HighlightRegistry.highlightsFromPoint', 2, arguments.length);
      return [];
    },
    entries: reg.entries, keys: reg.keys, values: reg.values, forEach: reg.forEach, has: reg.has,
    get: function get(k) { return own(this, 'HighlightRegistry', 'get').get(String(k)); },
  });
  g.__frot_ifaceattrs(HighlightRegistry.prototype, size('HighlightRegistry'));
  iterator(HighlightRegistry, 'entries');

  // The registry `CSS.highlights` answers — one per window (cssns.js).
  Object.defineProperty(g, '__frot_highlight_registry', {
    value: function () {
      var r = Object.create(HighlightRegistry.prototype);
      var st = slots(r);
      st.iface = 'HighlightRegistry';
      st.store = new Map();
      return r;
    },
    configurable: true,
    writable: true,
  });
})(globalThis);
