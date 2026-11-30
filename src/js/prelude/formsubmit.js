// A form's reset, submit and requestSubmit, and SubmitEvent (bl-435e), as
// Firefox 153.0esr answers them (js/tests/formsubmit/). Reset fires a
// cancelable `reset`, then forgets every checkedness and selectedness a
// script set on the form's controls (their attributes answer again) and runs
// each form-associated custom element's formResetCallback. frot keeps no
// dirty value — setting `value` writes the attribute — so a value is not
// reset. Submitting is navigation, which frot refuses and counts (js.md §11):
// submit() is that refusal, requestSubmit() validates and fires `submit`
// first.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var at = 'HTMLFormElement.requestSubmit: ';

  var SubmitEvent = g.__frot_iface('SubmitEvent', null, function (inst, args) {
    if (!args.length) throw new TypeError('SubmitEvent constructor: At least 1 argument required, but only 0 passed');
    g.__frot_event_init(inst, args[0], args[1]);
    slots(inst).submitter = (args[1] && args[1].submitter) || null;
  });
  Object.setPrototypeOf(SubmitEvent.prototype, g.Event.prototype);
  Object.setPrototypeOf(SubmitEvent, g.Event);
  g.__frot_ifaceattrs(SubmitEvent.prototype, ['submitter']);

  function fire(target, ev) {
    slots(ev).trusted = true;
    return target.dispatchEvent(ev);
  }
  // The elements this form owns, in tree order.
  function owned(form) {
    var id = slots(form).id;
    return Array.prototype.filter.call(form.getRootNode().querySelectorAll('*'), function (el) {
      return g.__frot_form_owner(slots(el).id) === id;
    });
  }
  function isSubmit(el) {
    var type = String(el.getAttribute('type')).toLowerCase();
    return el.localName === 'button' ? !/^(button|reset|menu)$/.test(type) : el.localName === 'input' && /^(submit|image)$/.test(type);
  }
  function submit() {
    g.__frot_denied();
  }
  // Interactive validation, without the interaction: each control that is
  // invalid hears a cancelable `invalid`; the answer is whether none was.
  function valid(form) {
    var bad = owned(form).filter(function (el) {
      return el.matches(':invalid');
    });
    bad.forEach(function (el) {
      fire(el, new g.Event('invalid', { cancelable: true }));
    });
    return !bad.length;
  }

  g.__frot_ifaceops(g.HTMLFormElement.prototype, {
    submit: submit,
    requestSubmit: function requestSubmit() {
      var submitter = arguments[0];
      if (submitter !== undefined && submitter !== null) {
        if (!(submitter instanceof g.HTMLElement) || !isSubmit(submitter))
          throw new TypeError(at + 'The submitter is not a submit button.');
        if (submitter.form !== this) throw g.__frot_domerror('NotFoundError', at + 'The submitter is not owned by this form.');
      }
      if (!valid(this)) return;
      var ev = new SubmitEvent('submit', { bubbles: true, cancelable: true, submitter: submitter || null });
      if (fire(this, ev)) submit();
    },
    checkValidity: function checkValidity() {
      return valid(this);
    },
    reportValidity: function reportValidity() {
      return valid(this);
    },
    reset: function reset() {
      if (!fire(this, new g.Event('reset', { bubbles: true, cancelable: true }))) return;
      var ce = g.__frot_ce, els = owned(this);
      ce.scope(function () {
        els.forEach(function (el) {
          var def = slots(el).custom;
          if (def && def.face) ce.enqueue(el, ['formResetCallback', []]);
          (el.localName === 'select' ? Array.prototype.slice.call(el.querySelectorAll('option')) : [el]).forEach(function (n) {
            g.__frot_unpick(slots(n).id);
          });
        });
      });
    },
  });
})(globalThis);
