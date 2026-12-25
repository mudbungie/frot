// Constraint validation (bl-27b2, js.md §29), as Firefox 153.0esr answers it
// (src/js/tests/validity.rs): ValidityState, and on every listed control
// `willValidate`, `validity`, `validationMessage`, `checkValidity`,
// `reportValidity` and `setCustomValidity`; a form's `checkValidity` and
// `reportValidity` and the interactive validation `requestSubmit` runs;
// `showPicker`, `autocomplete` and `autofocus`. The flags, the candidacy and
// the message are the arena's one answer (css/validity.rs), the same the
// `:valid`/`:invalid` selectors read; a custom error is arena state too
// (dom/live/internals.rs). Nothing is kept here but each element's one
// ValidityState object. frot shows no UI: a report fires the events and
// moves focus as Firefox does, and draws nothing.
(function (g) {
  'use strict';
  var slots = g.__frot_slots, tagdef = g.__frot_tagdef, err = g.__frot_domerror;
  var focus = g.HTMLElement.prototype.focus, dispatch = g.EventTarget.prototype.dispatchEvent;
  var FLAGS = ['valueMissing', 'typeMismatch', 'patternMismatch', 'tooLong', 'tooShort', 'rangeUnderflow',
    'rangeOverflow', 'stepMismatch', 'badInput', 'customError'];
  var CUSTOM = 1 << 9;
  var CONTROLS = 'Button FieldSet Input Object Output Select TextArea';
  function id(n) {
    return slots(n).id;
  }

  // One ValidityState per element, reading the element's flags at each get.
  var VS = g.__frot_iface('ValidityState');
  g.__frot_ifaceattrs(VS.prototype, FLAGS.concat('valid').reduce(function (o, f, i) {
    o[f] = function () {
      var bits = g.__frot_validity(slots(this).of);
      return f === 'valid' ? !bits : !!(bits & (1 << i));
    };
    return o;
  }, {}));
  function validity(el) {
    var st = slots(el);
    if (!st.validity) slots(st.validity = Object.create(VS.prototype)).of = st.id;
    return st.validity;
  }
  function invalid(el) {
    return g.__frot_will_validate(id(el)) && g.__frot_validity(id(el)) !== 0;
  }
  // A trusted, cancelable `invalid` that does not bubble; whether no
  // listener canceled it.
  function fire(el) {
    var ev = new g.Event('invalid', { cancelable: true });
    slots(ev).trusted = true;
    return dispatch.call(el, ev);
  }
  // Focus the first of `els` that takes it.
  function focusFirst(els) {
    els.some(function (el) {
      focus.call(el);
      return g.__frot_focused() === id(el);
    });
  }
  // checkValidity (report false) and reportValidity (report true) on one
  // element: an invalid candidate hears `invalid`; reported, it takes focus
  // unless a listener canceled the event.
  function check(el, report) {
    if (!invalid(el)) return true;
    if (fire(el) && report) focusFirst([el]);
    return false;
  }
  // The same over a form's controls — every one it owns, inside it or not,
  // in tree order; reported, focus goes to the first whose event no listener
  // canceled and that can take it.
  function checkForm(form, report) {
    var root = form.getRootNode(), bad = Array.prototype.filter.call(root.querySelectorAll('*'), function (el) {
      return g.__frot_form_owner(id(el)) === id(form) && invalid(el);
    });
    var heard = bad.filter(fire);
    if (report) focusFirst(heard);
    return !bad.length;
  }
  Object.defineProperty(g, '__frot_validity_check', { value: check, configurable: true });
  Object.defineProperty(g, '__frot_form_check', { value: checkForm, configurable: true });

  function op(fn) {
    return { value: fn, writable: true };
  }
  function attr(get) {
    return { get: get };
  }
  CONTROLS.split(' ').forEach(function (n) {
    var where = 'HTML' + n + 'Element.setCustomValidity: ';
    tagdef(n, 'checkValidity', op(function checkValidity() { return check(this, false); }));
    tagdef(n, 'reportValidity', op(function reportValidity() { return check(this, true); }));
    tagdef(n, 'setCustomValidity', op(function setCustomValidity(message) {
      if (!arguments.length) throw new TypeError(where + 'At least 1 argument required, but only 0 passed');
      if (typeof message === 'symbol') throw new TypeError("can't convert symbol to string");
      var text = String(message).slice(0, 256); // Firefox keeps 256 characters
      g.__frot_set_validity(id(this), text ? CUSTOM : 0, text);
    }));
    tagdef(n, 'willValidate', attr(function () { return g.__frot_will_validate(id(this)); }));
    tagdef(n, 'validity', attr(function () { return validity(this); }));
    tagdef(n, 'validationMessage', attr(function () { return g.__frot_validation_message(id(this)); }));
  });
  Object.defineProperty(g, '__frot_validity_of', { value: validity, configurable: true });
  g.__frot_ifaceops(g.HTMLFormElement.prototype, {
    checkValidity: function checkValidity() { return checkForm(this, false); },
    reportValidity: function reportValidity() { return checkForm(this, true); },
  });

  // showPicker: frot never has user activation, so a mutable control is
  // refused for the lack of it, an immutable one first for that — disabled,
  // or `readonly` where readonly applies (not on the types WRITABLE names).
  var WRITABLE = /^(hidden|range|color|checkbox|radio|file|submit|image|reset|button)$/;
  function refuse(iface, immutable, why) {
    var at = iface + '.showPicker: ';
    if (immutable) throw err('InvalidStateError', at + why);
    throw err('NotAllowedError', at + 'Call was blocked due to lack of user activation.');
  }
  tagdef('Input', 'showPicker', op(function showPicker() {
    var ro = this.hasAttribute('readonly') && !WRITABLE.test((this.getAttribute('type') || '').toLowerCase());
    refuse('HTMLInputElement', ro || this.matches(':disabled'), 'This input is either disabled or readonly.');
  }));
  tagdef('Select', 'showPicker', op(function showPicker() {
    refuse('HTMLSelectElement', this.matches(':disabled'), 'This select is disabled.');
  }));

  // autocomplete: the autofill detail tokens Firefox 153 accepts, lowercased
  // and in order — [section-*] [shipping|billing] [home|work|mobile] field
  // [webauthn] — or `on`/`off` alone; anything else reads as "".
  var FIELD = /^(name|given-name|additional-name|family-name|username|new-password|current-password|organization|street-address|address-line[123]|address-level[123]|country|country-name|postal-code|cc-name|cc-number|cc-exp|cc-exp-month|cc-exp-year)$/;
  var CONTACT = /^(tel|tel-country-code|tel-national|tel-area-code|tel-local|tel-local-prefix|tel-local-suffix|email)$/;
  function autofill(v) {
    var t = (v || '').toLowerCase().split(/[\t\n\f\r ]+/).filter(Boolean), out = [];
    if (t.length === 1 && /^(on|off)$/.test(t[0])) return t[0];
    if (t[t.length - 1] === 'webauthn') out.unshift(t.pop());
    var field = t.pop();
    if (field !== undefined && !FIELD.test(field) && !CONTACT.test(field)) return '';
    if (field !== undefined) out.unshift(field);
    if (CONTACT.test(field) && /^(home|work|mobile)$/.test(t[t.length - 1])) out.unshift(t.pop());
    if (/^(shipping|billing)$/.test(t[t.length - 1])) out.unshift(t.pop());
    if (/^section-/.test(t[t.length - 1])) out.unshift(t.pop());
    return t.length ? '' : out.join(' ');
  }
  tagdef('Input Select TextArea', 'autocomplete', {
    get: function () { return autofill(this.getAttribute('autocomplete')); },
    set: function (v) { this.setAttribute('autocomplete', String(v)); },
  });

  // autofocus: a boolean reflection on every HTML, SVG and MathML element.
  [g.HTMLElement, g.SVGElement, g.MathMLElement].forEach(function (I) {
    Object.defineProperty(I.prototype, 'autofocus', Object.assign(g.__frot_reflect_bool('autofocus'), {
      enumerable: true, configurable: true,
    }));
  });
})(globalThis);
