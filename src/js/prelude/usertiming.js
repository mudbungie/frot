// User Timing (bl-95e5): performance.mark/measure/clearMarks/clearMeasures and
// the PerformanceMark/PerformanceMeasure entries, as Firefox 153.0esr answers
// them (js/tests/usertiming/). redhat.com's inline head scripts mark and
// measure before anything else runs. The two buffers are this window's;
// getEntries* answer them with the resource entries, in start-time order, and
// a PerformanceObserver that asked for `mark` or `measure` hears each new one
// (perfobserver.js, through `__frot_perf_user`, which this module removes).
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var brand = g.__frot_brand;
  var user = g.__frot_perf_user;
  delete g.__frot_perf_user;
  var P = g.Performance.prototype;
  var marks = [], measures = [];
  user.entries = function (type) {
    return (type === 'mark' ? marks : measures).slice();
  };

  // The PerformanceTiming attributes: no mark may take one's name, and a
  // measure reads one as a time. frot measures no navigation, so every one
  // reads navigationStart's 0 (js.md §5, declared).
  var TIMING = ' navigationStart unloadEventStart unloadEventEnd redirectStart redirectEnd fetchStart ' +
    'domainLookupStart domainLookupEnd connectStart connectEnd secureConnectionStart requestStart ' +
    'responseStart responseEnd domLoading domInteractive domContentLoadedEventStart ' +
    'domContentLoadedEventEnd domComplete loadEventStart loadEventEnd ';
  function timing(name) {
    return TIMING.indexOf(' ' + name + ' ') >= 0;
  }
  function argc(at, args) {
    if (!args.length) throw new TypeError(at + 'At least 1 argument required, but only 0 passed');
  }
  function clone(v) {
    return v === undefined || v === null ? null : g.structuredClone(v);
  }
  function entry(proto, name, type, start, duration, detail) {
    var e = Object.create(proto);
    Object.assign(slots(e), { name: name, entryType: type, startTime: start, duration: duration,
      detail: detail });
    return e;
  }

  var Mark = g.__frot_extends(g.__frot_iface('PerformanceMark', null, function (inst, args) {
    return make('PerformanceMark constructor: ', args, Object.getPrototypeOf(inst));
  }), g.PerformanceEntry);
  Object.defineProperty(Mark, 'length', { value: 1, configurable: true });
  var Measure = g.__frot_extends(g.__frot_iface('PerformanceMeasure'), g.PerformanceEntry);
  [Mark, Measure].forEach(function (C) {
    g.__frot_ifaceattrs(C.prototype, {
      detail: function () {
        return slots(this).detail;
      },
    });
  });
  function make(at, args, proto) {
    argc(at, args);
    var name = String(args[0]), o = args[1] || {};
    if (timing(name)) throw g.__frot_domerror('SyntaxError', at + 'markName cannot be a performance timing attribute');
    var start = o.startTime === undefined ? g.performance.now() : +o.startTime;
    if (start < 0) throw new TypeError(at + 'Expected startTime >= 0');
    return entry(proto, name, 'mark', start, 0, clone(o.detail));
  }

  // A mark name (its latest mark) or a timing attribute, or a time.
  function time(at, v) {
    if (typeof v === 'number') return v;
    var name = String(v);
    if (timing(name)) return 0;
    for (var i = marks.length - 1; i >= 0; i--) if (slots(marks[i]).name === name) return slots(marks[i]).startTime;
    throw g.__frot_domerror('SyntaxError', at + 'Given mark name, ' + name + ', is unknown');
  }
  function measure(name) {
    var at = 'Performance.measure: ', from = arguments[1], endMark = arguments[2];
    argc(at, arguments);
    var opts = from !== null && typeof from === 'object' ? from : null;
    var has = function (k) {
      return opts !== null && opts[k] !== undefined;
    };
    if (opts && endMark !== undefined)
      throw new TypeError(at + 'Cannot provide separate endMark argument if PerformanceMeasureOptions argument is given');
    if (has('start') && has('duration') && has('end'))
      throw new TypeError(at + 'PerformanceMeasureOptions cannot have all of the following members: start, duration, and end');
    var end = endMark !== undefined ? time(at, endMark)
      : has('end') ? time(at, opts.end)
        : has('start') && has('duration') ? time(at, opts.start) + +opts.duration
          : g.performance.now();
    var start = has('start') ? time(at, opts.start)
      : has('duration') && has('end') ? end - +opts.duration
        : !opts && from !== undefined ? time(at, from) : 0;
    var e = entry(Measure.prototype, String(name), 'measure', start, end - start, clone(opts && opts.detail));
    measures.push(e);
    user.emit(e);
    return e;
  }
  function clear(list, name) {
    for (var i = list.length - 1; i >= 0; i--)
      if (name === undefined || slots(list[i]).name === String(name)) list.splice(i, 1);
  }

  // In the binary's order: after getEntriesByName, before timeOrigin.
  var origin = Object.getOwnPropertyDescriptor(P, 'timeOrigin');
  delete P.timeOrigin;
  g.__frot_ifaceops(P, {
    mark: function mark(name) {
      var e = make('Performance.mark: ', arguments, Mark.prototype);
      marks.push(e);
      user.emit(e);
      return e;
    },
    clearMarks: function clearMarks(name) {
      clear(marks, name);
    },
    measure: measure,
    clearMeasures: function clearMeasures(name) {
      clear(measures, name);
    },
  });
  Object.defineProperty(P, 'timeOrigin', origin);

  // Every buffer, in start-time order (a stable sort: ties keep their order).
  function sorted(list) {
    return list.map(function (e, i) {
      return [e, i];
    }).sort(function (a, b) {
      return a[0].startTime - b[0].startTime || a[1] - b[1];
    }).map(function (p) {
      return p[0];
    });
  }
  ['getEntries', 'getEntriesByType', 'getEntriesByName'].forEach(function (k) {
    var base = P[k];
    P[k] = brand(function () {
      var a = arguments, all = base.apply(this, a);
      var mine = marks.concat(measures).filter(function (e) {
        return k === 'getEntries' || (k === 'getEntriesByType' ? e.entryType === String(a[0])
          : e.name === String(a[0]) && (a[1] === undefined || e.entryType === String(a[1])));
      });
      return sorted(all.concat(mine));
    }, k);
    Object.defineProperty(P[k], 'length', { value: base.length, configurable: true });
  });
})(globalThis);
