// The UI events (bl-ff46): UIEvent and the five a page constructs and
// dispatches itself — MouseEvent, PointerEvent, KeyboardEvent, FocusEvent,
// InputEvent. frot fires no input events (js.md §11); these serve the page
// that builds a synthetic click and the one that feature-tests
// `'PointerEvent' in window`. Every shape, default, coercion and message is
// Firefox 153.0esr's (identity.md §3.19 rig; js/tests/uievent/firefox153.json).
// Each instance's state is its init dictionary, converted member by member
// into its slots; the attributes read it back.
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var iface = g.__frot_iface;
  var Event = g.Event;
  var HALF_PI = Math.PI / 2;

  function isObject(v) {
    return v !== null && (typeof v === 'object' || typeof v === 'function');
  }
  // A long out of range is what Gecko's float-to-int cast gives: INT_MIN.
  function cast(v) {
    return v >= -2147483648 && v < 2147483648 ? v | 0 : -2147483648;
  }
  function sequence(iface) {
    return function (v, bad) {
      if (!isObject(v) || typeof v[Symbol.iterator] !== 'function') throw bad("can't be converted to a sequence.");
      return Array.from(v, function (x) {
        if (!isObject(x)) throw bad('is not an object.', 'Element of ');
        if (iface !== 'PointerEvent' || !(x instanceof g.PointerEvent))
          throw bad('does not implement interface ' + iface + '.', 'Element of ');
        return x;
      });
    };
  }
  function instance(iface, ok) {
    return function (v, bad) {
      if (v === null) return v;
      if (!isObject(v)) throw bad('is not an object.');
      if (!ok(v)) throw bad('does not implement interface ' + iface + '.');
      return v;
    };
  }
  function isWindow(v) {
    return v.window === v;
  }
  // WebIDL's conversions, by member type; `bad(what)` makes the TypeError.
  var CONVERT = {
    long: function (v) {
      return v | 0;
    },
    short: function (v) {
      return (v << 16) >> 16;
    },
    ushort: function (v) {
      return v & 0xffff;
    },
    ulong: function (v) {
      return v >>> 0;
    },
    bool: Boolean,
    str: String,
    strnull: function (v) {
      return v === null ? null : String(v);
    },
    double: function (v, bad) {
      v = +v;
      if (!isFinite(v)) throw bad('is not a finite floating-point value.');
      return v;
    },
    float: function (v, bad) {
      return Math.fround(CONVERT.double(v, bad));
    },
    view: function (v, bad) {
      if (v !== null && !(isObject(v) && isWindow(v))) throw bad('does not implement interface Window.');
      return v;
    },
    target: instance('EventTarget', function (v) {
      return v instanceof g.EventTarget;
    }),
    // frot has neither a DataTransfer nor a StaticRange, so no object is one.
    transfer: instance('DataTransfer', function () {
      return false;
    }),
    pointers: sequence('PointerEvent'),
    ranges: sequence('StaticRange'),
  };
  var DEFAULT = { str: '', strnull: null, view: null, target: null, transfer: null, bool: false, pointers: [], ranges: [] };

  // The dictionaries, each member `name:type` or `name:type=default`, in the
  // order WebIDL reads them (lexicographic within a dictionary, base first).
  function members(spec) {
    return spec.split(' ').map(function (m) {
      var p = m.split(/[:=]/);
      return { name: p[0], type: p[1], value: p.length > 2 ? +p[2] : p[1] in DEFAULT ? DEFAULT[p[1]] : 0 };
    });
  }
  var MODS = 'AltGraph CapsLock Fn FnLock NumLock OS ScrollLock Symbol SymbolLock'.split(' ');
  var DICT = {
    UIEventInit: members('detail:long view:view'),
    EventModifierInit: members('altKey:bool ctrlKey:bool metaKey:bool ' + MODS.map(function (m) {
      return 'modifier' + m + ':bool';
    }).join(' ') + ' shiftKey:bool'),
    MouseEventInit: members('button:short buttons:ushort clientX:double clientY:double movementX:double '
      + 'movementY:double relatedTarget:target screenX:double screenY:double'),
    PointerEventInit: members('altitudeAngle:double=' + HALF_PI + ' azimuthAngle:double '
      + 'coalescedEvents:pointers height:double=1 isPrimary:bool persistentDeviceId:long pointerId:long '
      + 'pointerType:str predictedEvents:pointers pressure:float tangentialPressure:float tiltX:long '
      + 'tiltY:long twist:long width:double=1'),
    KeyboardEventInit: members('charCode:ulong code:str isComposing:bool key:str keyCode:ulong location:ulong '
      + 'repeat:bool which:ulong'),
    FocusEventInit: members('relatedTarget:target'),
    InputEventInit: members('data:strnull dataTransfer:transfer inputType:str isComposing:bool '
      + 'targetRanges:ranges'),
  };

  // Convert `init` through `dicts` into the event's slots `st`; answers which
  // members the page gave.
  function fill(name, dicts, st, init) {
    var given = {};
    st.which = 0;
    dicts.forEach(function (dict) {
      DICT[dict].forEach(function (m) {
        var v = init[m.name];
        given[m.name] = v !== undefined;
        st[m.name] = v === undefined ? m.value : CONVERT[m.type](v, function (what, pre) {
          return new TypeError(name + ' constructor: ' + (pre || '') + "'" + m.name + "' member of " + dict + ' ' + what);
        });
      });
    });
    return given;
  }

  // `after(st, given)` derives what the dictionary does not state outright;
  // `created` names it for document.createEvent, whose event's view is the
  // window (measured).
  function make(name, Parent, dicts, after, created) {
    var C = iface(name, null, function (inst, args) {
      if (!args.length) throw new TypeError(name + ' constructor: At least 1 argument required, but only 0 passed');
      var init = isObject(args[1]) ? args[1] : {};
      g.__frot_event_init(inst, args[0], init);
      var st = slots(inst);
      var given = fill(name, dicts, st, init);
      if (after) after(st, given);
    });
    g.__frot_extends(C, Parent);
    Object.defineProperty(C, 'length', { value: 1, configurable: true });
    if (created)
      g.__frot_event_creatable(created, C, function (e) {
        var given = fill(name, dicts, slots(e), { view: g });
        if (after) after(slots(e), given);
      });
    return C;
  }
  function consts(C, table) {
    [C.prototype, C].forEach(function (o) {
      Object.keys(table).forEach(function (k) {
        Object.defineProperty(o, k, { value: table[k], enumerable: true });
      });
    });
  }
  function argc(where, n) {
    if (n < 1) throw new TypeError(where + ': At least 1 argument required, but only 0 passed');
  }
  // The legacy init* methods: a no-op while the event is dispatched.
  function reinit(ev, where, args, view) {
    argc(where, args.length);
    if (view !== undefined && view !== null && !(isObject(view) && isWindow(view)))
      throw new TypeError(where + ': Argument 4 does not implement interface Window.');
    var st = slots(ev);
    if (st.dispatching) return null;
    Event.prototype.initEvent.call(ev, args[0], args[1], args[2]);
    st.view = view === undefined ? null : view;
    return st;
  }
  function zero() {
    return 0;
  }
  function none() {
    return null;
  }

  var UIEvent = make('UIEvent', Event, ['UIEventInit'], null, 'uievent uievents');
  g.__frot_ifaceops(UIEvent.prototype, {
    initUIEvent: function initUIEvent(type) {
      var st = reinit(this, 'UIEvent.initUIEvent', arguments, arguments[3]);
      if (st) st.detail = arguments[4] | 0;
    },
  });
  g.__frot_ifaceattrs(UIEvent.prototype, {
    view: null,
    detail: null,
    layerX: zero,
    layerY: zero,
    // A mouse event's is its button + 1; a key event's, its init's `which`.
    which: function () {
      var st = slots(this);
      return st.button === undefined ? st.which : st.button + 1;
    },
    rangeParent: none,
    rangeOffset: zero,
  });
  consts(UIEvent, { SCROLL_PAGE_UP: -32768, SCROLL_PAGE_DOWN: 32768 });
  // What uievent2.js builds the five subtypes from; a page never sees it.
  Object.defineProperty(g, '__frot_uievent', {
    value: { make: make, cast: cast, reinit: reinit, argc: argc, consts: consts, MODS: MODS, zero: zero },
    configurable: true,
  });
})(globalThis);
