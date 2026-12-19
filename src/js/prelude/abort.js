// AbortController / AbortSignal (bl-e81b): Firefox 140esr's abort surface.
// framer-motion's lazy feature chunk constructs `new AbortController` bare
// (react-router carries its own typeof-guarded fallback), so absence is a
// ReferenceError that kills the route render into the app's error boundary.
// Signals inherit EventTarget, riding events.js's one listener registry;
// abort() flips state once, then fires 'abort' (onabort among its listeners).
// Runs after events.js (needs g.EventTarget / g.Event) and loop.js (the virtual-clock
// setTimeout for AbortSignal.timeout). Deliberate residual: no subfetch
// integration — frot's network policy is once-then-frozen (js.md §6), nothing
// in flight is cancellable, so aborting only marks the signal, which is
// exactly the fact these libraries read back.
(function (g) {
  'use strict';

  // DOMException-shaped errors (quickjs lacks DOMException) — brand.js's one
  // maker (bl-273b).
  var named = g.__frot_domerror;
  var attrs = g.__frot_ifaceattrs;
  // `aborted`/`reason`/`onabort` were instance DATA — three own properties on
  // every signal, where Gecko answers them from `AbortSignal.prototype`
  // accessors and the instance owns nothing. They are prototype accessors here
  // now, over brand.js's one instance-state WeakMap (bl-3bdc, §3.16).
  var slots = g.__frot_slots;

  // An AbortSignal IS an EventTarget — in Firefox by inheritance, and here too
  // since `bl-6438` moved the listener trio onto `EventTarget.prototype`: a
  // signal's `addEventListener` is now the ONE implementation it inherits, not
  // three methods stamped onto each instance by the constructor.
  // A page cannot construct one (measured: `Illegal constructor.`, with or
  // without `new`); the controller and the three statics make them.
  function AbortSignal() {
    throw new TypeError('Illegal constructor.');
  }
  function makeSignal() {
    var s = Object.create(AbortSignal.prototype);
    slots(s).aborted = false;
    return s;
  }
  AbortSignal.prototype = Object.create(g.EventTarget.prototype);
  Object.defineProperty(AbortSignal.prototype, 'constructor', {
    value: AbortSignal,
    configurable: true,
    writable: true,
  });
  AbortSignal.prototype.throwIfAborted = function () {
    if (this.aborted) throw this.reason;
  };
  attrs(AbortSignal.prototype, ['aborted', 'reason']);
  g.__frot_onevent(AbortSignal.prototype, 'onabort');

  // The one place a signal flips: state moves, then 'abort' is dispatched —
  // `onabort` runs in its registration place among the listeners (measured).
  function doAbort(sig, reason) {
    var st = slots(sig);
    if (st.aborted) return;
    st.aborted = true;
    st.reason = reason;
    sig.dispatchEvent(new g.Event('abort'));
  }
  // A pre-aborted signal: the same flip, minus the dispatch nobody can be
  // listening for yet — one path, not a second hand-set of the two slots.
  function aborted(reason) {
    var s = makeSignal();
    slots(s).aborted = true;
    slots(s).reason = reason;
    return s;
  }
  function orAbortError(reason) {
    return reason !== undefined ? reason : named('AbortError', 'The operation was aborted. ');
  }

  var Controller = function AbortController() {
    g.__frot_new(new.target, 'AbortController');
    slots(this).signal = makeSignal();
  };
  // Operation before attribute: that is the order Gecko's WebIDL codegen emits
  // members in on all 41 prototypes read in `bl-706b` (identity.md §3.15).
  Controller.prototype.abort = function (reason) {
    doAbort(this.signal, orAbortError(reason));
  };
  attrs(Controller.prototype, ['signal']);
  g.AbortController = Controller;

  AbortSignal.abort = function (reason) {
    return aborted(orAbortError(reason));
  };
  AbortSignal.timeout = function (ms) {
    var s = makeSignal();
    g.setTimeout(function () {
      doAbort(s, named('TimeoutError', 'The operation timed out.'));
    }, ms);
    return s;
  };
  AbortSignal.any = function (signals) {
    var list = Array.prototype.slice.call(signals);
    for (var i = 0; i < list.length; i++)
      if (list[i].aborted) return aborted(list[i].reason);
    var s = makeSignal();
    list.forEach(function (src) {
      src.addEventListener('abort', function () {
        doAbort(s, src.reason);
      });
    });
    return s;
  };
  g.AbortSignal = AbortSignal;
  [Controller, AbortSignal].forEach(function (C) {
    Object.defineProperty(C.prototype, Symbol.toStringTag, { value: C.name, configurable: true });
  });
})(globalThis);
