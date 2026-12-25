// Unhandled promise rejections (HTML "HostPromiseRejectionTracker" and
// "notify about rejected promises", bl-293b): PromiseRejectionEvent, and the
// `unhandledrejection` / `rejectionhandled` events Firefox 153.0esr fires at
// the window (measured, js/loader/tests/rejection.rs). The engine's tracker
// calls `__frot_track_rejection` in the realm the promise rejected in; the
// state is this realm's own and dies with it. After loop.js (`__frot_task`)
// and events.js (`__frot_dispatch`).
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var at = 'PromiseRejectionEvent constructor: ';

  var PromiseRejectionEvent = g.__frot_iface('PromiseRejectionEvent', null, function (inst, args) {
    if (args.length < 2)
      throw new TypeError(at + 'At least 2 arguments required, but only ' + args.length + ' passed');
    var init = args[1];
    if (init !== null && init !== undefined && typeof init !== 'object' && typeof init !== 'function')
      throw new TypeError(at + "Value can't be converted to a dictionary.");
    var p = init == null ? undefined : init.promise;
    if (p === undefined) throw new TypeError(at + "Missing required 'promise' member of PromiseRejectionEventInit.");
    if (p === null || typeof p !== 'object' && typeof p !== 'function')
      throw new TypeError(at + "'promise' member of PromiseRejectionEventInit is not an object.");
    g.__frot_event_init(inst, args[0], init);
    slots(inst).promise = p;
    slots(inst).reason = init.reason;
  });
  g.__frot_extends(PromiseRejectionEvent, g.Event);
  g.__frot_ifaceattrs(PromiseRejectionEvent.prototype, ['promise', 'reason']);
  Object.defineProperty(PromiseRejectionEvent, 'length', { value: 2, configurable: true });

  function fire(type, p, reason) {
    var ev = new PromiseRejectionEvent(type, { cancelable: type === 'unhandledrejection', promise: p, reason: reason });
    slots(ev).trusted = true;
    return g.__frot_dispatch(g, ev);
  }

  // The about-to-be-notified rejected promises, in rejection order: promise →
  // { reason, handled }. Emptied by each notification task, so it holds only
  // what rejected since the last one. `last`/`prev` are the two newest
  // entries, for the engine artifact below. The outstanding rejected promises
  // are a WeakSet: notified, unhandled, and not kept alive by being so.
  var fresh = new Map(), notifying = null, last = null, prev = null;
  var outstanding = new WeakSet();
  var queued = false;
  var micro = g.queueMicrotask;

  function track(p, reason, handled) {
    if (!handled) {
      prev = last;
      last = { reason: reason, handled: false };
      fresh.set(p, last);
      // HTML queues the notification at the microtask checkpoint; a microtask
      // queued now reaches the task queue after every task the current one
      // queued, as Firefox's does (measured: a 0 ms timer set after the
      // rejection still runs first).
      if (!queued) {
        queued = true;
        micro(function () {
          g.__frot_task(notify);
        });
      }
      return;
    }
    var e = fresh.get(p) || (notifying && notifying.get(p));
    if (e) {
      e.handled = true;
      // quickjs-ng runs a module body as an async function: when it throws,
      // that function's own promise — never visible to a script — is reported
      // rejected and dropped, then the module's evaluation promise with the
      // same reason, which the engine handles at once (`engine::module`, a
      // dynamic import). That pair is one error, already reported elsewhere.
      if (e === last && prev && !prev.handled && prev.reason === reason) prev.handled = true;
    } else if (outstanding.has(p)) {
      outstanding.delete(p);
      g.__frot_task(function () {
        fire('rejectionhandled', p, reason);
      });
    }
  }

  // The notification task: each promise still unhandled hears
  // `unhandledrejection`; one nothing canceled is reported to the error
  // accounting (js.md §10) as the console line Firefox writes. The batch is
  // let go however the task ends — a heap at its cap throws out of `fire`.
  function notify() {
    var batch = fresh;
    queued = false;
    last = prev = null;
    fresh = new Map();
    notifying = batch;
    try {
      batch.forEach(function (e, p) {
        if (e.handled) return;
        if (fire('unhandledrejection', p, e.reason)) g.__frot_report_error('Uncaught (in promise) ' + text(e.reason));
        if (!e.handled) outstanding.add(p);
      });
    } finally {
      notifying = null;
    }
  }

  function text(v) {
    try {
      return String(v);
    } catch (_) {
      return "unknown (can't convert to string)";
    }
  }

  Object.defineProperty(g, '__frot_track_rejection', { value: g.__frot_brand(track, '__frot_track_rejection'), configurable: true });
})(globalThis);
