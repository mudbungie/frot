// Toggle events (bl-ed2e), measured on Firefox 153.0esr (identity.md §3.19
// rig) and Chrome 158 (tests/fixtures/fidelity/toggleevents.html), in the
// order they happen:
//
// - `showPopover()` fires `beforetoggle` (a ToggleEvent, closed→open,
//   cancelable) at the popover; cancelled, nothing is shown and nothing more
//   fires. Showing an auto popover hides the others (light dismiss,
//   dom/live/top.rs): each then fires `beforetoggle` open→closed, not
//   cancelable, as `hidePopover()` does. A dialog's `show()`/`showModal()`
//   and `close()` fire the same pair of states.
// - `toggle` follows on a later task, one per element: a change while one is
//   queued drops it and queues a new one at the back, keeping the first
//   change's oldState (open-then-close is `closed>closed`). A `<details>`
//   whose `open` attribute comes or goes — the parser's included — fires
//   `toggle` only.
// - `requestClose(value)` fires `cancel` (cancelable) at an open dialog and,
//   uncancelled, closes it with `value`. Chrome runs every `close` task after
//   every `toggle` task; Firefox, as here, in the order they were queued.
// Loads after focus.js, whose operations it wraps.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var later = g.setTimeout;

  var ToggleEvent = g.__frot_iface('ToggleEvent', null, function (inst, args, target) {
    if (args.length < 1) {
      throw new TypeError('ToggleEvent constructor: At least 1 argument required, but only 0 passed');
    }
    var init = args[1] || {};
    var e = new g.Event(args[0], init);
    Object.setPrototypeOf(e, target.prototype);
    var st = slots(e);
    st.oldState = init.oldState === undefined ? '' : String(init.oldState);
    st.newState = init.newState === undefined ? '' : String(init.newState);
    st.source = init.source || null;
    return e;
  });
  Object.defineProperty(ToggleEvent, 'length', { value: 1, configurable: true });
  g.__frot_extends(ToggleEvent, g.Event);
  g.__frot_ifaceattrs(ToggleEvent.prototype, ['oldState', 'newState', 'source']);

  // Fire a trusted event the browser raises; whether no listener cancelled it.
  function fire(el, ev) {
    slots(ev).trusted = true;
    return el.dispatchEvent(ev);
  }
  function before(el, from, to) {
    var opening = to === 'open';
    return fire(el, new ToggleEvent('beforetoggle', { oldState: from, newState: to, cancelable: opening }));
  }
  function toggle(el, from, to) {
    var st = slots(el);
    if (st.toggleTask) {
      from = st.toggleTask.from;
      st.toggleTask.dead = true;
    }
    var task = (st.toggleTask = { from: from, dead: false });
    later(function () {
      if (task.dead) return;
      st.toggleTask = null;
      fire(el, new ToggleEvent('toggle', { oldState: task.from, newState: to }));
    }, 0);
  }
  function shown(el) {
    return el.matches(':popover-open');
  }

  var P = g.HTMLElement.prototype;
  var D = g.HTMLDialogElement.prototype;
  var raw = { show: P.showPopover, hide: P.hidePopover, open: D.show, modal: D.showModal, close: D.close };
  g.__frot_ifaceops(P, {
    showPopover: function showPopover() {
      if (!this.hasAttribute('popover') || shown(this)) return raw.show.call(this);
      if (!before(this, 'closed', 'open')) return;
      var others = Array.prototype.filter.call(g.document.querySelectorAll('[popover]'), shown);
      raw.show.call(this);
      others.forEach(function (p) {
        if (shown(p)) return;
        before(p, 'open', 'closed');
        toggle(p, 'open', 'closed');
      });
      toggle(this, 'closed', 'open');
    },
    hidePopover: function hidePopover() {
      if (!this.hasAttribute('popover') || !shown(this)) return raw.hide.call(this);
      before(this, 'open', 'closed');
      raw.hide.call(this);
      toggle(this, 'open', 'closed');
    },
  });
  function opener(rawOpen) {
    return function () {
      if (this.open || !before(this, 'closed', 'open')) return rawOpen.call(this);
      rawOpen.call(this);
      toggle(this, 'closed', 'open');
    };
  }
  g.__frot_ifaceops(D, {
    show: opener(raw.open),
    showModal: opener(raw.modal),
    close: function close() {
      if (this.open) {
        before(this, 'open', 'closed');
        toggle(this, 'open', 'closed');
      }
      return raw.close.apply(this, arguments);
    },
    requestClose: function requestClose() {
      if (!this.open || !fire(this, new g.Event('cancel', { cancelable: true }))) return;
      this.close.apply(this, arguments);
    },
  });

  // A popover's state, read off its attribute: none, auto, hint, or manual
  // for any other value.
  function kind(id) {
    var v = g.__frot_attr(id, 'popover');
    if (v === null || v === undefined) return null;
    return { '': 'auto', auto: 'auto', hint: 'hint' }[v.toLowerCase()] || 'manual';
  }
  // `HTMLElement.popover` reads that state; null or undefined removes the
  // attribute, anything else sets it (bl-52e4).
  Object.defineProperty(g.HTMLElement.prototype, 'popover', {
    get: g.__frot_brand(function () {
      return kind(g.__frot_slots(this).id);
    }, 'get popover'),
    set: g.__frot_brand(function (v) {
      if (v === null || v === undefined) this.removeAttribute('popover');
      else this.setAttribute('popover', String(v));
    }, 'set popover'),
    enumerable: true,
    configurable: true,
  });
  // Attribute changes. `<details open>`: its attribute coming or going
  // queues `toggle`. A shown popover whose attribute changes state (removed,
  // or auto to manual…) is hidden: hidden first, then `beforetoggle`, not
  // cancelable, then focus goes back — and `toggle` is queued only while it
  // is still a popover (Firefox 153.0esr, bl-3cd1).
  var rawSet = g.__frot_set_attr;
  var rawRemove = g.__frot_remove_attr;
  function changed(id, name, change) {
    name = String(name).toLowerCase();
    var open = g.__frot_tag(id) === 'details' && name === 'open', pop = name === 'popover';
    var now = function () {
      return open ? g.__frot_attr(id, 'open') != null : pop && kind(id);
    };
    var was = now();
    change();
    var is = now(), el = g.__frot_wrap(id);
    if (was === is) return;
    if (open) toggle(el, was ? 'open' : 'closed', is ? 'open' : 'closed');
    if (pop && g.__frot_popover(id, null)) {
      g.__frot_popover(id, false);
      before(el, 'open', 'closed');
      g.__frot_give_back(el);
      if (is !== null) toggle(el, 'open', 'closed');
    }
  }
  function seam(name, fn) {
    Object.defineProperty(g, name, { value: g.__frot_brand(fn, name), configurable: true, writable: true });
  }
  seam('__frot_set_attr', function (id, name, value, ns) {
    changed(id, name, function () {
      rawSet(id, name, value, ns);
    });
  });
  seam('__frot_remove_attr', function (id, name) {
    changed(id, name, function () {
      rawRemove(id, name);
    });
  });
  g.__frot_query(g.__frot_document, 'details[open]').forEach(function (id) {
    toggle(g.__frot_wrap(id), 'closed', 'open');
  });
})(globalThis);
