// <select>, <option>, <optgroup> and HTMLOptionsCollection (bl-425a), each
// as Firefox 153.0esr answers it (src/js/tests/select.rs). The arena is the
// one source (dom/select): the list of options, which are selected, an
// option's text. Nothing is kept here but the select an options collection
// belongs to, so every read is the tree as it is now.
(function (g) {
  'use strict';
  var slots = g.__frot_slots, tagdef = g.__frot_tagdef, wrap = g.__frot_wrap;
  var S = g.HTMLSelectElement.prototype, O = g.HTMLOptionElement.prototype;
  var childRemove = g.Element.prototype.remove;
  function id(n) {
    return slots(n).id;
  }
  function list(select) {
    return g.__frot_options(id(select));
  }
  function str(v) {
    return ''.concat(v);
  }
  function value(o) {
    return o.hasAttribute('value') ? o.getAttribute('value') : o.text;
  }

  // HTMLOptionsCollection: an index, `length`, and HTMLCollection's `item`
  // and `namedItem` over them, each asking the arena at the read. One per
  // select, so `select.options === select.options`.
  var HOC = g.__frot_iface('HTMLOptionsCollection');
  g.__frot_extends(HOC, g.HTMLCollection);
  function owner(c) {
    return slots(c).select;
  }
  function options(select) {
    var s = slots(select);
    if (!s.options) {
      s.options = g.__frot_indexed(HOC.prototype, function (c, i) {
        return g.__frot_option_at(owner(c), i);
      });
      slots(s.options).select = select;
    }
    return s.options;
  }

  // `add(element, before)`: before an element in the select, or the option
  // at an index, or at the end.
  function add(select, where, args) {
    var el = args[0], before = args[1], ref = null;
    if (!args.length) throw new TypeError(where + '.add: At least 1 argument required, but only 0 passed');
    if (!(el instanceof g.HTMLOptionElement || el instanceof g.HTMLOptGroupElement)) {
      throw new TypeError(where + '.add: Argument 1 could not be converted to any of: HTMLOptionElement, HTMLOptGroupElement.');
    }
    if (before instanceof g.HTMLElement) {
      if (before === select || !select.contains(before)) throw g.__frot_domerror('NotFoundError', 'Node was not found');
      if (before === el) return;
      ref = before;
    } else if (before !== undefined && before !== null) {
      ref = wrap(list(select)[before | 0]);
    }
    (ref ? ref.parentNode : select).insertBefore(el, ref);
  }
  function removeAt(select, index) {
    var o = list(select)[index | 0];
    if (o !== undefined) childRemove.call(wrap(o));
  }
  // `length = n`: new empty options appended, or the last ones removed; past
  // 100000 nothing happens (measured: no error either).
  function setLength(select, v) {
    var n = v >>> 0, have = list(select);
    if (n > 100000) return;
    for (var k = have.length; k < n; k++) select.appendChild(select.ownerDocument.createElement('option'));
    have.slice(n).forEach(function (o) {
      childRemove.call(wrap(o));
    });
  }
  function selectedIndex(select) {
    var on = g.__frot_selected(id(select));
    return on.length ? list(select).indexOf(on[0]) : -1;
  }
  function choose(select, v) {
    var o = list(select)[v | 0];
    g.__frot_choose(id(select), o === undefined ? null : o);
  }
  g.__frot_ifaceops(HOC.prototype, {
    // `add_`, not `add`: a function's own name would hide the helper.
    add: function add_(element) {
      add(owner(this), 'HTMLOptionsCollection', arguments);
    },
    remove: function remove(index) {
      if (!arguments.length) throw new TypeError('HTMLOptionsCollection.remove: At least 1 argument required, but only 0 passed');
      removeAt(owner(this), index);
    },
  });
  function accessor(P, key, get, set) {
    Object.defineProperty(P, key, { get: get, set: set, enumerable: true, configurable: true });
  }
  accessor(HOC.prototype, 'length', function () {
    return list(owner(this)).length;
  }, function (v) {
    setLength(owner(this), v);
  });
  accessor(HOC.prototype, 'selectedIndex', function () {
    return selectedIndex(owner(this));
  }, function (v) {
    choose(owner(this), v);
  });

  // HTMLSelectElement.
  function method(names, key, fn) {
    tagdef(names, key, { value: fn, writable: true });
  }
  method('Select', 'item', function item(index) {
    return g.HTMLCollection.prototype.item.call(options(this), index);
  });
  method('Select', 'namedItem', function namedItem(name) {
    return g.HTMLCollection.prototype.namedItem.call(options(this), name);
  });
  method('Select', 'add', function add_(element) {
    add(this, 'HTMLSelectElement', arguments);
  });
  // `remove()` is ChildNode's; `remove(index)` the option at that index.
  method('Select', 'remove', function remove() {
    if (!arguments.length) return childRemove.call(this);
    removeAt(this, arguments[0]);
  });
  tagdef('Select', 'multiple', g.__frot_reflect_bool('multiple'));
  tagdef('Select', 'required', g.__frot_reflect_bool('required'));
  // `size`: HTML's non-negative integer, 0 when absent or not one.
  tagdef('Select', 'size', {
    get: function () {
      var m = /^[\t\n\f\r ]*\+?(\d+)/.exec(this.getAttribute('size') || ''), n = m ? +m[1] : 0;
      return n <= 2147483647 ? n : 0;
    },
    set: function (v) {
      var n = v >>> 0;
      this.setAttribute('size', String(n <= 2147483647 ? n : 0));
    },
  });
  tagdef('Select', 'options', { get: function () { return options(this); } });
  tagdef('Select', 'length', {
    get: function () { return list(this).length; },
    set: function (v) { setLength(this, v); },
  });
  // A snapshot, as every collection frot makes but this one (bl-114d).
  tagdef('Select', 'selectedOptions', { get: function () {
    return g.__frot_elems(g.__frot_selected(id(this)));
  } });
  tagdef('Select', 'selectedIndex', {
    get: function () { return selectedIndex(this); },
    set: function (v) { choose(this, v); },
  });
  tagdef('Select', 'value', {
    get: function () {
      var on = g.__frot_selected(id(this));
      return on.length ? value(wrap(on[0])) : '';
    },
    set: function (v) {
      var s = str(v), hit = list(this).filter(function (o) { return value(wrap(o)) === s; });
      g.__frot_choose(id(this), hit.length ? hit[0] : null);
    },
  });
  // The labels whose control is this select, in tree order: the one its
  // `for` names, or one without `for` it is the first control inside.
  var CONTROLS = 'button,input,meter,output,progress,select,textarea';
  tagdef('Select', 'labels', { get: function () {
    var me = this, doc = me.ownerDocument;
    var mine = Array.prototype.filter.call(me.getRootNode().querySelectorAll('label'), function (l) {
      var f = l.getAttribute('for');
      return (f !== null ? doc.getElementById(f) : l.querySelector(CONTROLS)) === me;
    });
    return g.__frot_nodelist(mine.map(id));
  } });
  // Iterable as an array is, @@iterator before @@toStringTag as in Firefox.
  function iterable(P) {
    var tag = Object.getOwnPropertyDescriptor(P, Symbol.toStringTag);
    Object.defineProperty(P, Symbol.iterator, { value: Array.prototype.values, writable: true, configurable: true });
    delete P[Symbol.toStringTag];
    Object.defineProperty(P, Symbol.toStringTag, tag);
  }
  iterable(S);
  iterable(HOC.prototype);

  // HTMLOptionElement and HTMLOptGroupElement.
  tagdef('Option', 'label', {
    get: function () { return this.hasAttribute('label') ? this.getAttribute('label') : this.text; },
    set: function (v) { this.setAttribute('label', str(v)); },
  });
  tagdef('Option', 'value', {
    get: function () { return value(this); },
    set: function (v) { this.setAttribute('value', str(v)); },
  });
  tagdef('Option', 'text', {
    get: function () { return g.__frot_option_text(id(this)); },
    set: function (v) { this.textContent = str(v); },
  });
  // Its place in its select's list; 0 in none.
  tagdef('Option', 'index', { get: function () {
    var s = this.closest('select'), i = s ? list(s).indexOf(id(this)) : -1;
    return i < 0 ? 0 : i;
  } });
  tagdef('OptGroup', 'label', g.__frot_reflect('label'));

  // `new Option(text, value, defaultSelected, selected)`: an <option> in no
  // tree, of this window's document.
  var Option = function (text, value, defaultSelected, selected) {
    g.__frot_new(new.target, 'Option');
    var o = g.document.createElement('option'), t = text === undefined ? '' : str(text);
    if (t) o.appendChild(g.document.createTextNode(t));
    if (value !== undefined) o.setAttribute('value', str(value));
    if (defaultSelected) o.setAttribute('selected', '');
    if (!selected !== !defaultSelected) o.selected = !!selected;
    return o;
  };
  g.__frot_brand(Option, 'Option');
  Object.defineProperty(Option, 'length', { value: 0, configurable: true });
  Option.prototype = O;
  Object.defineProperty(g, 'Option', { value: Option, configurable: true, writable: true });
})(globalThis);
