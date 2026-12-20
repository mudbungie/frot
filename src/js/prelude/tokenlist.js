// DOMTokenList (js.md §3, bl-3a36) — the spec-named interface for every token
// list the DOM exposes, extending the bl-e5c3 collection invariant: one maker,
// live over the backing attribute (the arena stays the one source of truth — a
// list caches nothing). `classList` and `relList` are both instances; the field
// trial's Vite preload polyfill runs `link.relList.supports('modulepreload')`
// at module top level and, absent relList, fell through to an undefined
// MutationObserver and died. The interface is WebIDL-shaped the way Gecko
// exposes it: `new DOMTokenList()` throws Illegal constructor, `length`/`value`
// are prototype accessors, indexed access is live (a Proxy over the token
// split), and the iteration methods ARE the `Array.prototype` ones.
//
// `supports()` answers from the pinned Firefox 140.12.0esr supported-token
// tables (dom/html/HTMLLinkElement.cpp `SUPPORTED_REL_VALUES_BASE` with the
// default-on `manifest`/`modulepreload` prefs; dom/base/Element.cpp
// `sAnchorAndFormRelValues`), ASCII case-insensitively; an attribute with no
// supported-token definition (`class`) throws the coherent TypeError. Loads
// after elem2.js (extends the Element prototype dom.js built).
(function (g) {
  'use strict';
  var proto = g.Element.prototype;
  var A = Array.prototype;
  // The backing element/attribute/supported-token set live in brand.js's one
  // instance-state WeakMap: a real Gecko `classList` owns no properties, and the
  // `_el`/`_attr`/`_sup` slots this replaces were readable straight out of
  // `Object.getOwnPropertyNames` (bl-3bdc, identity.md §3.16).
  var slots = g.__frot_slots;

  // Pinned Firefox 140esr supported-token tables (see header).
  var LINK_REL = [
    'modulepreload', 'manifest', 'preload', 'prefetch', 'dns-prefetch',
    'stylesheet', 'next', 'alternate', 'preconnect', 'icon', 'search',
  ];
  var ANCHOR_REL = ['noreferrer', 'noopener', 'opener'];

  // The token set (DOM §7.1): the attribute split on ASCII whitespace only — a
  // no-break space is part of a token (bl-e039) — with duplicates dropped,
  // first occurrence kept (bl-3e27).
  function tokens(list) {
    var st = slots(list);
    var v = st.el.getAttribute(st.attr) || '';
    return v.split(/[\t\n\f\r ]+/).filter(unique);
  }
  function unique(t, i, all) {
    return t && all.indexOf(t) === i;
  }
  // The update steps: the set serialized back, except that an empty set never
  // creates an absent attribute.
  function put(list, toks) {
    var st = slots(list);
    if (toks.length || st.el.hasAttribute(st.attr)) st.el.setAttribute(st.attr, toks.join(' '));
  }
  // Every token argument of add/remove/toggle/replace, checked before any
  // change: empty is a SyntaxError, ASCII whitespace an InvalidCharacterError.
  function valid(toks, member) {
    toks = A.map.call(toks, String);
    var bad = function (f, name, why) {
      if (toks.some(f)) throw g.__frot_domerror(name, 'DOMTokenList.' + member + ': ' + why);
    };
    bad(function (t) { return !t; }, 'SyntaxError', 'The empty string is not a valid token.');
    bad(function (t) { return /[\t\n\f\r ]/.test(t); }, 'InvalidCharacterError',
      'The token can not contain whitespace.');
    return toks;
  }

  // The methods are defined first and `length`/`value` after, because that is the
  // own-property order Gecko's `DOMTokenList.prototype` enumerates in — measured
  // (identity.md §3.15): operations, then attributes, then `constructor`.
  var DOMTokenList = g.__frot_iface('DOMTokenList');
  var methods = {
    item: function item(i) {
      var t = tokens(this);
      return i >>> 0 < t.length ? t[i >>> 0] : null;
    },
    contains: function contains(t) {
      return tokens(this).indexOf(String(t)) >= 0;
    },
    add: function add() {
      var list = tokens(this);
      valid(arguments, 'add').forEach(function (t) {
        if (list.indexOf(t) < 0) list.push(t);
      });
      put(this, list);
    },
    remove: function remove() {
      var gone = valid(arguments, 'remove');
      put(this, tokens(this).filter(function (t) {
        return gone.indexOf(t) < 0;
      }));
    },
    // The first instance of either token becomes the new one, and any other
    // instance goes; nothing changes when the old token is absent.
    replace: function replace(oldT, newT) {
      var t = valid([oldT, newT], 'replace'), list = tokens(this);
      if (list.indexOf(t[0]) < 0) return false;
      put(this, list.map(function (x) {
        return x === t[0] ? t[1] : x;
      }).filter(unique));
      return true;
    },
    toggle: function toggle(t, force) {
      t = valid([t], 'toggle')[0];
      var has = tokens(this).indexOf(t) >= 0;
      var on = force === undefined ? !has : !!force;
      if (on !== has) (on ? this.add : this.remove).call(this, t);
      return on;
    },
    supports: function supports(t) {
      var st = slots(this);
      if (!st.sup)
        throw new TypeError('DOMTokenList.supports: ' + st.el.localName + ' attribute of <' +
          st.attr + '> does not define any supported tokens');
      return st.sup.indexOf(String(t).toLowerCase()) >= 0;
    },
    keys: A.keys,
    values: A.values,
    entries: A.entries,
    forEach: A.forEach,
    toString: function toString() {
      return this.value;
    },
  };
  Object.keys(methods).forEach(function (k) {
    Object.defineProperty(DOMTokenList.prototype, k, {
      value: g.__frot_brand(methods[k], k),
      writable: true,
      enumerable: true,
      configurable: true,
    });
  });
  g.__frot_ifaceattrs(DOMTokenList.prototype, {
    length: function () {
      return tokens(this).length;
    },
  });
  Object.defineProperty(DOMTokenList.prototype, 'value', {
    get: g.__frot_brand(function () {
      var st = slots(this);
      return st.el.getAttribute(st.attr) || '';
    }, 'get value'),
    set: g.__frot_brand(function (v) {
      var st = slots(this);
      st.el.setAttribute(st.attr, String(v));
    }, 'set value'),
    enumerable: true,
    configurable: true,
  });
  Object.defineProperty(DOMTokenList.prototype, Symbol.iterator, {
    value: A.values,
    writable: true,
    configurable: true,
  });

  // Live indexed access (`classList[0]`) without caching: a Proxy resolves
  // integer indices against a fresh token split, everything else against the
  // prototype — the same live-over-the-attribute rule as every other read. The
  // traps close over the PROXY, not the target, because the proxy is what a page
  // holds and therefore what `this` is inside every prototype method — one
  // object, so one state entry (the target owns nothing, and neither does it).
  function makeList(el, attr, supported) {
    var list = new Proxy(Object.create(DOMTokenList.prototype), {
      get: function (t, p, r) {
        if (typeof p === 'string' && /^\d+$/.test(p)) {
          var toks = tokens(list);
          return +p < toks.length ? toks[+p] : undefined;
        }
        return Reflect.get(t, p, r);
      },
      has: function (t, p) {
        if (typeof p === 'string' && /^\d+$/.test(p)) return +p < tokens(list).length;
        return Reflect.has(t, p);
      },
    });
    var st = slots(list);
    st.el = el;
    st.attr = attr;
    st.sup = supported || null;
    return list;
  }

  // Both lists are WebIDL `[PutForwards=value]`, so both descriptors come from
  // elem.js's one maker (bl-273b): `el.classList = 'a b'` runs
  // `el.classList.value = 'a b'` and lands on the class attribute, exactly as
  // Chrome 139 does — the list object itself is never replaced.
  //
  // classList on every element; the `class` attribute defines no supported
  // tokens, so its supports() throws (per spec, as Firefox does).
  Object.defineProperty(
    proto,
    'classList',
    g.__frot_forwards(function () {
      return makeList(this, 'class', null);
    }, 'value')
  );
  // relList only on the interfaces Firefox has it on — link, and a/area/form
  // (which share one Gecko table); no other element has the member at all.
  g.__frot_tagdef(
    'Area Form Anchor Link',
    'relList',
    g.__frot_forwards(function () {
      return makeList(this, 'rel', this.tagName === 'LINK' ? LINK_REL : ANCHOR_REL);
    }, 'value')
  );
})(globalThis);
