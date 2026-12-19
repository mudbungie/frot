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
// else is the browser's silent no-op. Moving focus — by focus(), a dialog
// opening or closing, a popover's autofocus (bl-5913) — fires `blur` then `focusout`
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
  // Closing a dialog or hiding a popover: focus still inside it goes back to
  // where it was when it opened. With nothing to go back to — nothing was
  // focused, or that element can no longer take focus — Firefox 153.0esr moves
  // nothing and fires nothing, the focused element hidden or not (bl-e5fa).
  function giveBack(el) {
    var back = slots(el).returnFocus;
    var prev = g.__frot_focused();
    var inside = g.document.activeElement;
    if (back === null || back === undefined || (el !== inside && !el.contains(inside))) return;
    moved(prev, g.__frot_focus(back));
  }
  // toggle.js hides a shown popover whose attribute changes state (bl-3cd1).
  Object.defineProperty(g, '__frot_give_back', { value: giveBack, configurable: true });
  // Focus has moved from `prev` to `to` (ids; `to` focused, else undefined):
  // the one path every mover takes — focus(), a dialog, a popover (bl-5913).
  // The loser hears it first, with focus gone from it (the body is active),
  // then the gainer, once it has it.
  function moved(prev, to) {
    if (to === undefined || to === prev) return;
    var from = prev === null || prev === undefined ? null : wrap(prev);
    if (from) {
      g.__frot_blur();
      lose(from, wrap(to));
      g.__frot_focus(to, true);
    }
    fire(wrap(to), 'focus', false, from);
    fire(wrap(to), 'focusin', true, from);
  }
  // Focus the first of `els` that can take it; its id, else undefined.
  function first(els) {
    for (var i = 0; i < els.length; i++) {
      var to = g.__frot_focus(id(els[i]));
      if (to !== undefined) return to;
    }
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
  // Showing one focuses its first `autofocus` descendant that can take focus,
  // and nothing else; hiding an auto or hint one gives focus back (Firefox
  // 153.0esr, bl-e5fa) — a manual one records nothing to give (bl-7f29).
  g.__frot_ifaceops(g.HTMLElement.prototype, {
    showPopover: function showPopover() {
      if (popover(this, null)) return;
      var back = g.__frot_focused();
      popover(this, true);
      slots(this).returnFocus = this.popover === 'manual' ? null : back;
      moved(back, first(this.querySelectorAll('[autofocus]')));
    },
    hidePopover: function hidePopover() {
      if (!popover(this, null)) return;
      popover(this, false);
      giveBack(this);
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
        if (prev !== id(this)) moved(prev, g.__frot_focus(id(this)));
      },
      // Such a host gives up focus its shadow tree holds, too.
      blur: function blur() {
        var was = g.__frot_blur(id(this));
        if (was !== undefined) lose(wrap(was), null);
      },
    });
  });

  // Dialogs: show() opens, showModal() opens modally, close() closes, hands
  // focus back (giveBack), and queues `close`.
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
    var to = first(auto.concat(inside));
    moved(back, to === undefined ? g.__frot_focus(id(dialog), true) : to);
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
      giveBack(this);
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
