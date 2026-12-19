// `Element.attributes` (js.md §15): a NamedNodeMap, the same object at every
// read, a live view over the arena's list whose items are attr.js's Attr
// handles.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var A = g.__frot_attr_nodes;

  var NamedNodeMap = g.__frot_iface('NamedNodeMap');
  function el(map) {
    return slots(map).el;
  }
  g.__frot_ifaceops(NamedNodeMap.prototype, {
    getNamedItem: function getNamedItem(name) {
      return A.named(el(this), name);
    },
    item: function item(i) {
      var n = A.names(el(this))[i >>> 0];
      return n === undefined ? null : A.of(el(this), n);
    },
  });
  g.__frot_ifaceattrs(NamedNodeMap.prototype, {
    length: function () {
      return A.names(el(this)).length;
    },
  });
  Object.defineProperty(NamedNodeMap.prototype, Symbol.iterator, {
    value: Array.prototype.values,
    writable: true,
    configurable: true,
  });
  function index(key) {
    return typeof key === 'string' && /^(0|[1-9][0-9]*)$/.test(key) ? +key : -1;
  }
  function mapOf(element) {
    var st = slots(element);
    if (st.attrMap) return st.attrMap;
    var target = Object.create(NamedNodeMap.prototype);
    slots(target).el = element;
    // Indices are enumerable own properties, names non-enumerable ones, read
    // off the arena at each access (measured: `Object.keys` lists the indices,
    // `getOwnPropertyNames` both).
    st.attrMap = new Proxy(target, {
      get: function (t, key, recv) {
        var all = A.names(element);
        var i = index(key);
        if (i >= 0) return i < all.length ? A.of(element, all[i]) : undefined;
        if (typeof key === 'string' && !(key in t) && all.indexOf(key) >= 0) return A.of(element, key);
        return Reflect.get(t, key, recv);
      },
      has: function (t, key) {
        var all = A.names(element);
        var i = index(key);
        return i >= 0 ? i < all.length : all.indexOf(key) >= 0 || key in t;
      },
      ownKeys: function () {
        var all = A.names(element);
        return all.map(function (_n, i) {
          return String(i);
        }).concat(all);
      },
      getOwnPropertyDescriptor: function (t, key) {
        var all = A.names(element);
        var i = index(key);
        var n = i >= 0 ? all[i] : all.indexOf(key) >= 0 ? key : undefined;
        if (n === undefined) return Reflect.getOwnPropertyDescriptor(t, key);
        return { value: A.of(element, n), writable: false, enumerable: i >= 0, configurable: true };
      },
    });
    slots(st.attrMap).el = element;
    return st.attrMap;
  }

  g.__frot_ifaceattrs(g.Element.prototype, {
    attributes: function () {
      return mapOf(this);
    },
  });
})(globalThis);
