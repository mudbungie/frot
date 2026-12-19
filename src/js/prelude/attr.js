// An element's attribute list as Firefox 153.0esr exposes it beyond
// get/set/remove (js.md §15: lit-html prepares every template through
// `hasAttributes`/`getAttributeNames`, binds boolean attributes with
// `toggleAttribute`, and component code walks `attributes`). The arena is the
// one home of the list (js.md §2): `attributes` is a live view over it, and an
// `Attr` is a handle naming one attribute of one element, made once per pair;
// one no element carries holds its own facts. createAttribute(NS) and the
// …AttributeNode(NS) methods are here (js.md §22). Residual (js.md §15.3): an
// `Attr` answers its own members, `nodeType`, `nodeName`, `nodeValue`,
// `textContent` and the namespace lookups; the tree members of Node do not
// apply to it in frot.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var brand = g.__frot_brand;
  var proto = g.Element.prototype;

  function names(el) {
    return g.__frot_attrs(slots(el).id).map(function (a) {
      return a[0];
    });
  }

  // --- Attr: one per (element, name), remembered on the element --------------
  var Attr = g.__frot_extends(g.__frot_iface('Attr'), g.Node);
  function made(el) {
    var st = slots(el);
    return st.attrNodes || (st.attrNodes = Object.create(null));
  }
  function attrOf(el, name) {
    var attrs = made(el);
    if (!attrs[name]) {
      attrs[name] = Object.create(Attr.prototype);
      slots(attrs[name]).attr = { el: el, name: name, last: '' };
    }
    return attrs[name];
  }
  // An Attr no element carries — createAttributeNS's, or one that gave way
  // to another — holds its own name, namespace and value.
  function loose(name, ns, value) {
    var attr = Object.create(Attr.prototype);
    slots(attr).attr = { el: null, name: name, ns: ns, last: value };
    return attr;
  }
  // The element still carrying this attribute, else null; reading it keeps
  // the value a removed attribute goes on answering (measured).
  function owner(a) {
    if (!a.el) return null;
    var v = g.__frot_attr(slots(a.el).id, a.name);
    if (v === null || v === undefined) return null;
    a.last = v;
    return a.el;
  }
  function state(attr) {
    return slots(attr).attr;
  }
  // An attribute [name, value, namespace] leaves `el`: its handle, if one was
  // made, goes on answering what it had (measured).
  function detach(el, e) {
    var attr = made(el)[e[0]];
    if (attr) Object.assign(state(attr), { el: null, last: e[1], ns: e[2] });
    delete made(el)[e[0]];
  }
  // `name` folded as getAttribute folds it, as `el`'s Attr, else null.
  function named(el, name) {
    var n = g.__frot_attr_fold(el, name);
    return el.hasAttribute(n) ? attrOf(el, n) : null;
  }
  // Its [name, value, namespace] on the element, else its own.
  function entry(attr) {
    var a = state(attr);
    return (owner(a) ? g.__frot_attrs(slots(a.el).id) : []).filter(function (e) {
      return e[0] === a.name;
    })[0] || [a.name, a.last, a.ns];
  }
  function value() {
    var a = state(this);
    owner(a);
    return a.last;
  }
  function setValue(v) {
    var a = state(this);
    if (owner(a)) g.__frot_set_attr(slots(a.el).id, a.name, String(v));
    else a.last = String(v);
  }
  g.__frot_ifaceattrs(Attr.prototype, {
    localName: function () {
      return g.__frot_attr_local(entry(this));
    },
  });
  Object.defineProperty(Attr.prototype, 'value', {
    get: brand(value, 'get value'),
    set: brand(setValue, 'set value'),
    enumerable: true,
    configurable: true,
  });
  g.__frot_ifaceattrs(Attr.prototype, {
    name: function () {
      return state(this).name;
    },
    namespaceURI: function () {
      return entry(this)[2] || null;
    },
    prefix: function () {
      var a = entry(this);
      return a[2] && a[0].indexOf(':') >= 0 ? a[0].slice(0, a[0].indexOf(':')) : null;
    },
    specified: function () {
      return true;
    },
    ownerElement: function () {
      return owner(state(this));
    },
  });

  // --- NamedNodeMap: a live view, the same object at every read --------------
  var NamedNodeMap = g.__frot_iface('NamedNodeMap');
  function el(map) {
    return slots(map).el;
  }
  g.__frot_ifaceops(NamedNodeMap.prototype, {
    getNamedItem: function getNamedItem(name) {
      return named(el(this), name);
    },
    item: function item(i) {
      var n = names(el(this))[i >>> 0];
      return n === undefined ? null : attrOf(el(this), n);
    },
  });
  g.__frot_ifaceattrs(NamedNodeMap.prototype, {
    length: function () {
      return names(el(this)).length;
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
        var all = names(element);
        var i = index(key);
        if (i >= 0) return i < all.length ? attrOf(element, all[i]) : undefined;
        if (typeof key === 'string' && !(key in t) && all.indexOf(key) >= 0) return attrOf(element, key);
        return Reflect.get(t, key, recv);
      },
      has: function (t, key) {
        var all = names(element);
        var i = index(key);
        return i >= 0 ? i < all.length : all.indexOf(key) >= 0 || key in t;
      },
      ownKeys: function () {
        var all = names(element);
        return all.map(function (_n, i) {
          return String(i);
        }).concat(all);
      },
      getOwnPropertyDescriptor: function (t, key) {
        var all = names(element);
        var i = index(key);
        var n = i >= 0 ? all[i] : all.indexOf(key) >= 0 ? key : undefined;
        if (n === undefined) return Reflect.getOwnPropertyDescriptor(t, key);
        return { value: attrOf(element, n), writable: false, enumerable: i >= 0, configurable: true };
      },
    });
    slots(st.attrMap).el = element;
    return st.attrMap;
  }

  function argc(at, want, got) {
    if (got < want) {
      throw new TypeError(at + ': At least ' + want + ' argument' + (want > 1 ? 's' : '') +
        ' required, but only ' + got + ' passed');
    }
  }
  // The Attr argument of the …AttributeNode methods.
  function attrArg(at, args) {
    argc(at, 1, args.length);
    if (Object(args[0]) !== args[0]) throw new TypeError(at + ': Argument 1 is not an object.');
    if (!slots(args[0]).attr) throw new TypeError(at + ': Argument 1 does not implement interface Attr.');
    return args[0];
  }
  // DOM's "set an attribute", for setAttributeNode and setAttributeNodeNS
  // alike: the attribute of the same namespace and local name gives way and
  // is returned, loose, keeping its last value.
  function set(el, at, args) {
    var attr = attrArg(at, args), a = state(attr), was = owner(a), e = entry(attr);
    if (was === el) return attr;
    if (was) throw g.__frot_domerror('InUseAttributeError', 'Attribute already in use');
    var old = g.__frot_attr_ns(el, e[2], g.__frot_attr_local(e)), prior = old ? attrOf(el, old[0]) : null;
    if (old) {
      detach(el, old);
      // Residual (js.md §22.3): a renamed attribute moves to the end.
      if (old[0] !== a.name) g.__frot_remove_attr(slots(el).id, old[0]);
    }
    a.el = el;
    made(el)[a.name] = attr;
    g.__frot_set_attr(slots(el).id, a.name, a.last, e[2] || null);
    return prior;
  }
  g.__frot_ifaceops(g.Document.prototype, {
    // Named as given, lower-cased in an HTML document; no namespace.
    createAttribute: function createAttribute(name) {
      argc('Document.createAttribute', 1, arguments.length);
      name = String(name);
      if (!g.__frot_attr_name.test(name)) {
        throw g.__frot_domerror('InvalidCharacterError', 'Document.createAttribute: Invalid attribute name');
      }
      return loose(g.__frot_docinfo(this).type === 'text/html' ? name.toLowerCase() : name, null, '');
    },
    createAttributeNS: function createAttributeNS(ns, qname) {
      argc('Document.createAttributeNS', 2, arguments.length);
      return loose(String(qname), g.__frot_qualify(ns, qname, true)[0], '');
    },
  });
  g.__frot_ifaceops(proto, {
    getAttributeNames: function getAttributeNames() {
      return names(this);
    },
    getAttributeNode: function getAttributeNode(name) {
      argc('Element.getAttributeNode', 1, arguments.length);
      return named(this, name);
    },
    setAttributeNode: function setAttributeNode(attr) {
      return set(this, 'Element.setAttributeNode', arguments);
    },
    removeAttributeNode: function removeAttributeNode(attr) {
      if (owner(state(attrArg('Element.removeAttributeNode', arguments))) !== this) {
        throw g.__frot_domerror('NotFoundError', 'Node was not found');
      }
      var e = entry(attr);
      detach(this, e);
      g.__frot_remove_attr(slots(this).id, e[0]);
      return attr;
    },
    getAttributeNodeNS: function getAttributeNodeNS(ns, local) {
      argc('Element.getAttributeNodeNS', 2, arguments.length);
      var a = g.__frot_attr_ns(this, ns, local);
      return a ? attrOf(this, a[0]) : null;
    },
    setAttributeNodeNS: function setAttributeNodeNS(attr) {
      return set(this, 'Element.setAttributeNodeNS', arguments);
    },
    toggleAttribute: function toggleAttribute(name) {
      if (!arguments.length) {
        throw new TypeError('Element.toggleAttribute: At least 1 argument required, but only 0 passed');
      }
      var force = arguments[1];
      var n = g.__frot_attr_fold(this, name);
      var has = this.hasAttribute(n);
      var want = force === undefined ? !has : !!force;
      if (want && !has) this.setAttribute(n, '');
      if (!want && has) this.removeAttribute(n);
      return want;
    },
    hasAttributes: function hasAttributes() {
      return names(this).length > 0;
    },
  });
  g.__frot_ifaceattrs(proto, {
    // The three stored facts of an element (js.md §22).
    namespaceURI: function () {
      var ns = g.__frot_ns(slots(this).id)[0];
      return ns === undefined ? null : ns;
    },
    prefix: function () {
      var prefix = g.__frot_ns(slots(this).id)[1];
      return prefix === undefined ? null : prefix;
    },
    localName: function () {
      return g.__frot_tag(slots(this).id);
    },
    attributes: function () {
      return mapOf(this);
    },
  });
})(globalThis);
