// The members of Element the frameworks lean on (js.md §3), split from elem.js
// to stay under the 300-line source cap: attributes, selectors and collections
// (querySelector/getElementsBy*/matches/closest), the ParentNode/ChildNode
// mixins (ParentNode on DocumentFragment too), namespaced attributes, and the
// form-control reflections on the
// HTML<Tag>Element interfaces that own them (bl-78cb). Loads after elem.js
// (needs its one reflection maker).
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var wrap = g.__frot_wrap;
  var proto = g.Element.prototype;
  var tagdef = g.__frot_tagdef;

  // A selector frot cannot parse answers undefined, thrown as Firefox's SyntaxError
  // naming the member it reached (measured, js/tests/domex/).
  function checked(node, op, sel, got) {
    if (got !== undefined) return got;
    var on = node.nodeType === 9 ? 'Document' : node.nodeType === 11 ? 'DocumentFragment' : 'Element';
    throw g.__frot_domerror('SyntaxError', on + '.' + op + ": '" + sel + "' is not a valid selector");
  }
  function query(el, sel, op) {
    return checked(el, op, sel, g.__frot_query(slots(el).id, sel));
  }
  function test(el, sel, op) {
    return checked(el, op, sel, g.__frot_matches(slots(el).id, sel));
  }
  // The ParentNode/ChildNode convenience mixin (bl-3a36): append/prepend take
  // nodes or strings (a string becomes a text node, per spec); remove detaches
  // from the parent. All three ride the existing insertion/removal paths.
  function toNode(v) {
    return v && v.nodeType ? v : g.document.createTextNode(String(v));
  }
  function remove() {
    g.__frot_detach(slots(this).id);
  }

  // The name an attribute of `el` is found by: lower-cased only on an
  // XHTML-namespace element of an HTML document.
  function fold(el, name) {
    name = String(name);
    var lower = name.toLowerCase();
    return lower === name || !g.__frot_is_html(slots(el).id) ? name : lower;
  }
  // The local name of an attribute entry [name, value, namespace].
  function local(a) {
    return a[2] ? a[0].slice(a[0].indexOf(':') + 1) : a[0];
  }
  // `el`'s attribute of this namespace and local name.
  function inNs(el, ns, name) {
    ns = ns === null || ns === undefined || ns === '' ? null : String(ns);
    return g.__frot_attrs(slots(el).id).filter(function (a) {
      return (a[2] || null) === ns && local(a) === String(name);
    })[0];
  }
  Object.defineProperty(g, '__frot_attr_fold', { value: fold, configurable: true });
  Object.defineProperty(g, '__frot_attr_local', { value: local, configurable: true });
  Object.defineProperty(g, '__frot_attr_ns', { value: inNs, configurable: true });

  g.__frot_ifaceops(proto, {
    // An attribute is found by its qualified name, stored as made (js.md
    // §22); `fold` is the one place a name is lower-cased.
    getAttribute: function getAttribute(name) {
      var v = g.__frot_attr(slots(this).id, fold(this, name));
      return v === null || v === undefined ? null : v;
    },
    getAttributeNS: function getAttributeNS(ns, local) {
      var a = inNs(this, ns, local);
      return a ? a[1] : null;
    },
    // Both arguments are strings before the name is judged (WebIDL).
    setAttribute: function setAttribute(name, value) {
      name = String(name);
      value = String(value);
      g.__frot_set_attr(slots(this).id, fold(this, g.__frot_attr_name(name, 'Element.setAttribute')), value);
    },
    // The attribute of this namespace and local name keeps its name; a new
    // one is named as given (React sets xlink:href and xml:lang this way).
    setAttributeNS: function setAttributeNS(ns, name, value) {
      var q = g.__frot_qualify(ns, name, true), a = inNs(this, q[0], q[2]);
      g.__frot_set_attr(slots(this).id, a ? a[0] : String(name), String(value), q[0]);
    },
    removeAttribute: function removeAttribute(name) {
      g.__frot_remove_attr(slots(this).id, fold(this, name));
    },
    removeAttributeNS: function removeAttributeNS(ns, local) {
      var a = inNs(this, ns, local);
      if (a) g.__frot_remove_attr(slots(this).id, a[0]);
    },
    hasAttributeNS: function hasAttributeNS(ns, local) {
      return !!inNs(this, ns, local);
    },
    hasAttribute: function hasAttribute(name) {
      return this.getAttribute(name) !== null;
    },
    closest: function closest(sel) {
      for (var n = this; n && n.nodeType === 1; n = n.parentNode) if (test(n, sel, 'closest')) return n;
      return null;
    },
    matches: function matches(sel) {
      return test(this, sel, 'matches');
    },
    remove: remove,
  });
  // ChildNode is mixed into CharacterData and DocumentType too (measured).
  g.__frot_ifaceops(g.CharacterData.prototype, { remove: remove });
  g.__frot_ifaceops(g.DocumentType.prototype, { remove: remove });
  g.__frot_ifaceattrs(
    g.DocumentType.prototype,
    ['name', 'publicId', 'systemId'].reduce(function (o, k, i) {
      o[k] = function () {
        return g.__frot_doctype(slots(this).id)[i];
      };
      return o;
    }, {})
  );

  g.__frot_ifaceattrs(proto, {
    tagName: function () {
      return g.__frot_qname(slots(this).id);
    },
  });

  // getElementsBy* return an HTMLCollection (the spec-named interface, built
  // by dom.js's one collection maker) over one arena walk each — none is a
  // selector (dom/lookup.rs). On Element and on Document, each with its own
  // copies.
  [proto, g.Document.prototype].forEach(function (P) {
    g.__frot_ifaceops(P, {
      getElementsByTagName: function getElementsByTagName(tag) {
        return g.__frot_elems(g.__frot_by_tag(slots(this).id, String(tag)));
      },
      getElementsByTagNameNS: function getElementsByTagNameNS(ns, local) {
        ns = ns === null || ns === undefined || ns === '' ? null : String(ns);
        return g.__frot_elems(g.__frot_by_tag_ns(slots(this).id, ns, String(local)));
      },
      getElementsByClassName: function getElementsByClassName(names) {
        return g.__frot_elems(g.__frot_by_class(slots(this).id, String(names)));
      },
    });
  });

  // ParentNode: each interface that mixes it in owns its own copies (measured:
  // `Element.prototype.append !== DocumentFragment.prototype.append`); a
  // fragment and a document have `getElementById` where an element has none.
  function parentNode(P, byId) {
    g.__frot_ifaceops(P, byId ? {
      getElementById: function getElementById(id) {
        return wrap(g.__frot_by_id(slots(this).id, String(id)));
      },
    } : {});
    g.__frot_ifaceops(P, {
      prepend: function prepend() {
        var ref = this.firstChild;
        for (var i = 0; i < arguments.length; i++) this.insertBefore(toNode(arguments[i]), ref);
      },
      append: function append() {
        for (var i = 0; i < arguments.length; i++) this.appendChild(toNode(arguments[i]));
      },
      querySelector: function querySelector(sel) {
        var hits = query(this, sel, 'querySelector');
        return hits.length ? wrap(hits[0]) : null;
      },
      querySelectorAll: function querySelectorAll(sel) {
        return g.__frot_nodelist(query(this, sel, 'querySelectorAll'));
      },
    });
    function elements(n) {
      return g.__frot_children(slots(n).id).filter(function (id) {
        return g.__frot_kind(id) === 'element';
      });
    }
    g.__frot_ifaceattrs(P, {
      children: function () {
        return g.__frot_elems(elements(this));
      },
      firstElementChild: function () {
        return wrap(elements(this)[0]);
      },
      lastElementChild: function () {
        var ids = elements(this);
        return wrap(ids[ids.length - 1]);
      },
      childElementCount: function () {
        return elements(this).length;
      },
    });
  }
  parentNode(proto, false);
  parentNode(g.DocumentFragment.prototype, true);
  parentNode(g.Document.prototype, true);
  // NonDocumentTypeChildNode (bl-59f7): the nearest element sibling either
  // way, on Element and CharacterData — a doctype has neither (Firefox 153.0esr).
  function elementSibling(step) {
    return function () {
      var id = slots(this).id, p = g.__frot_parent(id);
      var ids = p === null || p === undefined ? [] : g.__frot_children(p);
      for (var j = ids.indexOf(id) + step; j >= 0 && j < ids.length; j += step) {
        if (g.__frot_kind(ids[j]) === 'element') return wrap(ids[j]);
      }
      return null;
    };
  }
  [proto, g.CharacterData.prototype].forEach(function (P) {
    g.__frot_ifaceattrs(P, {
      previousElementSibling: elementSibling(-1),
      nextElementSibling: elementSibling(1),
    });
  });

  // The form-control reflections frameworks/jQuery read off cloned nodes, each
  // on the interfaces Firefox 153.0esr defines that name on (bl-78cb; a `<div>`
  // has no `value`). Each mirrors an attribute, so the arena stays the one
  // source (no cached state). Radix-style libraries read
  // `Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set`
  // and call it (bl-3a36), which is why these are real own accessors there.
  // Every boolean reflection: a truthy set writes "", as Firefox does (bl-5e8c).
  function reflectBool(name) {
    return {
      get: function () {
        return this.hasAttribute(name);
      },
      set: function (v) {
        if (v) this.setAttribute(name, '');
        else this.removeAttribute(name);
      },
    };
  }
  Object.defineProperty(g, '__frot_reflect_bool', { value: reflectBool, configurable: true });
  // `value` reads a <textarea>'s text and any other control's attribute.
  // React sets node.defaultValue when it mounts a controlled <input>; frot
  // caches no form state, so `defaultValue` reflects the same `value` attribute.
  function value() {
    return {
      get: function () {
        return this.tagName === 'TEXTAREA' ? this.textContent : this.getAttribute('value') || '';
      },
      set: function (v) {
        this.setAttribute('value', String(v));
      },
    };
  }
  // Checkedness, selectedness and `indeterminate` are state, not attributes:
  // the arena keeps what a script sets (dom/live.rs, bl-ff74), and the
  // attribute is the default — `defaultChecked`, `defaultSelected`.
  function live(native) {
    return {
      get: function () {
        return native(slots(this).id);
      },
      set: function (v) {
        native(slots(this).id, !!v);
      },
    };
  }
  tagdef('Input', 'defaultChecked', reflectBool('checked'));
  tagdef('Input', 'checked', live(g.__frot_picked));
  tagdef('Details', 'open', reflectBool('open'));
  // `HTMLElement.hidden` (bl-ee63) is that boolean reflection, save that it
  // also holds `until-found`, in any case. Its WebIDL type,
  // `(boolean or unrestricted double or DOMString)?`, passes a boolean or a
  // number through and makes any other non-null value a string (ToString:
  // a symbol throws); a falsy result removes the attribute. `tagdef('')`
  // names HTMLElement itself.
  var flag = reflectBool('hidden');
  function untilFound(v) {
    return typeof v === 'string' && v.toLowerCase() === 'until-found';
  }
  tagdef('', 'hidden', {
    get: function () {
      return untilFound(this.getAttribute('hidden')) ? 'until-found' : flag.get.call(this);
    },
    set: function (v) {
      if (v !== null && v !== undefined && typeof v !== 'boolean' && typeof v !== 'number') v = ''.concat(v);
      if (untilFound(v)) this.setAttribute('hidden', 'until-found');
      else flag.set.call(this, v);
    },
  });
  tagdef('Button Select OptGroup Option Link Input TextArea FieldSet Style', 'disabled', reflectBool('disabled'));
  tagdef('Input', 'indeterminate', live(g.__frot_indeterminate));
  tagdef('Option', 'defaultSelected', reflectBool('selected'));
  tagdef('Option', 'selected', live(g.__frot_picked));
  tagdef('Button Select Output LI Progress Data Option Input TextArea Meter Param', 'value', value());
  tagdef('Output Input TextArea', 'defaultValue', value());
  // `type` is a plain reflected string, from elem.js's one maker (bl-d313).
  tagdef(
    'Area Button Object LI Script UList OList Anchor Embed Link Input Style Source Param',
    'type',
    g.__frot_reflect('type')
  );
  // On these four `type` is read-only and names the control (measured:
  // 'fieldset', 'output', 'textarea', 'select-one' | 'select-multiple').
  tagdef('FieldSet Output TextArea Select', 'type', {
    get: function () {
      var tag = g.__frot_tag(slots(this).id);
      if (tag !== 'select') return tag;
      return this.hasAttribute('multiple') ? 'select-multiple' : 'select-one';
    },
  });
})(globalThis);
