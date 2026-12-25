// The form-control reflections (split off elem2.js, which runs just before):
// `value`, `checked`, `disabled`, `hidden`, `type` and their family, each a
// tagdef over the HTML element interfaces dom.js built.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var tagdef = g.__frot_tagdef;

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
  // Every enumerated reflection limited to known values: the keyword the
  // attribute names (ASCII case-insensitively), else `dflt` — absent or
  // invalid alike. The setter writes what it is given: the attribute keeps
  // the page's spelling, only the getter canonicalises.
  function reflectEnum(attr, keys, dflt) {
    return {
      get: function () {
        var v = (this.getAttribute(attr) || '').toLowerCase();
        return keys.indexOf(v) >= 0 ? v : dflt;
      },
      set: function (v) {
        this.setAttribute(attr, String(v));
      },
    };
  }
  Object.defineProperty(g, '__frot_reflect_enum', { value: reflectEnum, configurable: true });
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
  tagdef('Button Select Output LI Progress Data Option Input TextArea Meter Param', 'value', value()); // select.js redefines two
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
