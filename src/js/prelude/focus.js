// Focus and the top layer (js.md §7; bl-3a36, bl-bc6d). The state lives in
// the arena, not here: `document.activeElement`, `:focus`, `:modal` and
// `:popover-open` all read the one answer the host keeps (dom/live.rs), so a
// script's `el.focus()` is what the cascade sees and an untouched page's
// `activeElement` is its `autofocus` element, as in a browser.
//
// The field trial's React TodoMVC deployment dies without focus(): React's
// commit phase runs `autoFocus && stateNode.focus()` on mount, the throw is
// caught by captureCommitPhaseError, and with no error boundary the whole root
// unmounts. Page-driven, never host-driven: frot dispatches only
// DOMContentLoaded/load (js.md §11 — no interaction), so nothing here moves
// focus by itself; a page script calling focus() is the page acting. What may
// take focus is the host's rule (css/focus.rs `focusable`); focus() on anything
// else is the browser's silent no-op. Moving focus fires `blur` then `focusout`
// at the element losing it, once focus has left it, then `focus` then
// `focusin` at the one gaining it, once it has it (Firefox 153.0esr,
// js/tests/focusev/): each a trusted, composed FocusEvent whose relatedTarget
// is the other element, the -in/-out pair bubbling. Loads after uievent2.js.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var wrap = g.__frot_wrap;

  function emit(el, type) {
    el.dispatchEvent(new g.Event(type));
  }
  function id(el) {
    return slots(el).id;
  }
  function fire(el, type, bubbles, related) {
    var ev = new g.FocusEvent(type, { bubbles: bubbles, composed: true, view: g, relatedTarget: related });
    slots(ev).trusted = true;
    el.dispatchEvent(ev);
  }
  function lose(el, to) {
    fire(el, 'blur', false, to);
    fire(el, 'focusout', true, to);
  }

  g.__frot_ifaceattrs(g.Document.prototype, {
    // The focused element, or the host whose shadow tree holds it.
    activeElement: function () {
      return (this === g.document && wrap(g.__frot_active(g.__frot_document))) || this.body;
    },
  });
  // Popovers: shown by script only, hidden by the UA rule until then.
  function popover(el, open) {
    if (!el.hasAttribute('popover')) {
      throw g.__frot_domerror('NotSupportedError', 'Element does not have the popover attribute');
    }
    return g.__frot_popover(id(el), open);
  }
  // Showing one focuses its first `autofocus` descendant that can take focus
  // (Chrome 158), and nothing else.
  g.__frot_ifaceops(g.HTMLElement.prototype, {
    showPopover: function showPopover() {
      if (popover(this, null)) return;
      popover(this, true);
      Array.prototype.slice.call(this.querySelectorAll('[autofocus]')).find(function (el) {
        return g.__frot_focus(id(el));
      });
    },
    hidePopover: function hidePopover() {
      popover(this, false);
    },
    togglePopover: function togglePopover(force) {
      var open = force === undefined ? !popover(this, null) : !!force;
      if (open) this.showPopover();
      else this.hidePopover();
      return open;
    },
  });

  // On HTMLElement.prototype and, separately, SVGElement.prototype (measured).
  [g.HTMLElement.prototype, g.SVGElement.prototype].forEach(function (proto) {
    g.__frot_ifaceops(proto, {
      // A host whose shadow root delegates focus passes it on (js.md §15.11).
      focus: function focus() {
        var prev = g.__frot_focused();
        if (prev === id(this)) return;
        var to = g.__frot_focus(id(this));
        if (to === undefined || to === prev) return;
        var from = prev === null || prev === undefined ? null : wrap(prev);
        if (from) {
          // The loser first, with focus gone from it: the body is active.
          g.__frot_blur();
          lose(from, wrap(to));
          g.__frot_focus(to);
        }
        fire(wrap(to), 'focus', false, from);
        fire(wrap(to), 'focusin', true, from);
      },
      // Such a host gives up focus its shadow tree holds, too.
      blur: function blur() {
        var was = g.__frot_blur(id(this));
        if (was !== undefined) lose(wrap(was), null);
      },
    });
  });

  // Dialogs: show() opens, showModal() opens modally, close() closes, hands
  // focus back to where it was before the dialog took it, and queues `close`.
  // All three keep the `open` attribute, as browsers do.
  // Opening runs the dialog focusing steps, measured in Chrome 158: the first
  // `autofocus` descendant that can take focus, else the first descendant
  // that can, else the dialog itself.
  // `back` is where focus was before: read before a modal makes the page
  // behind it inert (bl-2dcd), which takes focus from it.
  function focusDialog(dialog, back) {
    slots(dialog).returnFocus = back;
    var inside = Array.prototype.slice.call(dialog.querySelectorAll('*'));
    var auto = inside.filter(function (el) {
      return el.hasAttribute('autofocus');
    });
    var target = auto.concat(inside).find(function (el) {
      return g.__frot_focus(id(el));
    });
    if (!target) g.__frot_focus(id(dialog), true);
  }
  g.__frot_ifaceops(g.HTMLDialogElement.prototype, {
    show: function show() {
      if (this.hasAttribute('open')) return;
      this.setAttribute('open', '');
      focusDialog(this, g.__frot_focused());
    },
    showModal: function showModal() {
      if (this.hasAttribute('open')) return;
      var back = g.__frot_focused();
      this.setAttribute('open', '');
      g.__frot_modal(id(this), true);
      focusDialog(this, back);
    },
    close: function close(value) {
      if (!this.hasAttribute('open')) return;
      if (value !== undefined) this.returnValue = String(value);
      this.removeAttribute('open');
      g.__frot_modal(id(this), false);
      // Focus inside the dialog goes back where it was before it opened.
      var back = slots(this).returnFocus;
      if (this === g.document.activeElement || this.contains(g.document.activeElement)) {
        if (back === null || back === undefined || !g.__frot_focus(back)) g.__frot_blur();
      }
      var self = this;
      g.setTimeout(function () {
        emit(self, 'close');
      }, 0);
    },
  });
  g.__frot_tagdef('Dialog', 'open', {
    get: function () {
      return this.hasAttribute('open');
    },
    set: function (v) {
      if (v) this.setAttribute('open', '');
      else this.removeAttribute('open');
    },
  });
})(globalThis);
