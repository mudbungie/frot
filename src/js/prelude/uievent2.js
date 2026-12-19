// UIEvent's five subtypes (bl-ff46), over uievent.js's dictionaries: shapes,
// defaults and coercions read off Firefox 153.0esr (identity.md §3.19 rig;
// js/tests/uievent/firefox153.json).
(function (g) {
  'use strict';
  var slots = g.__frot_slots;
  var ops = g.__frot_ifaceops;
  var attrs = g.__frot_ifaceattrs;
  var ui = g.__frot_uievent;
  var cast = ui.cast;
  var DEG = 180 / Math.PI;
  var H = Math.PI / 2;

  function slot(key) {
    return function () {
      return slots(this)[key];
    };
  }
  function copy(key) {
    return function copied() {
      return slots(this)[key].slice();
    };
  }
  // getModifierState: the four flags, Accel as Control (Linux), the rest from
  // the init's modifier* members; OS is always false (measured).
  var MOD = Object.create(null);
  MOD.Alt = 'altKey';
  MOD.Control = MOD.Accel = 'ctrlKey';
  MOD.Shift = 'shiftKey';
  MOD.Meta = 'metaKey';
  ui.MODS.forEach(function (m) {
    if (m !== 'OS') MOD[m] = 'modifier' + m;
  });
  function modifiers(where) {
    return function getModifierState(key) {
      ui.argc(where, arguments.length);
      var k = MOD[String(key)];
      return k !== undefined && slots(this)[k];
    };
  }
  function flags(st, a) {
    st.ctrlKey = !!a[0];
    st.altKey = !!a[1];
    st.shiftKey = !!a[2];
    st.metaKey = !!a[3];
  }

  // --- MouseEvent -------------------------------------------------------------
  // A mouse event's coordinates are whole CSS pixels (floored); a pointer
  // event keeps the fraction. Movement truncates in both.
  function floor(v) {
    return cast(Math.floor(v));
  }
  function same(v) {
    return v;
  }
  function coords(round) {
    return function (st) {
      ['screenX', 'screenY', 'clientX', 'clientY'].forEach(function (k) {
        st[k] = round(st[k]);
      });
      st.movementX = cast(st.movementX);
      st.movementY = cast(st.movementY);
      st.mozPressure = st.mozInputSource = 0;
      st.round = round;
    };
  }
  // offsetX/Y: against the target's box (a text node's parent element's);
  // undispatched, the client point; any other target, 0. frot's boxes carry
  // no border, so the offset is from the border edge, not the padding edge.
  function offset(i) {
    return function () {
      var st = slots(this);
      var c = i ? st.clientY : st.clientX;
      var t = st.target;
      if (!t) return c;
      var el = t.nodeType === 1 ? t : t.nodeType ? t.parentElement : null;
      return el ? st.round(c - g.__frot_rect(slots(el).id)[i]) : 0;
    };
  }
  function related(where, v) {
    if (v === undefined || v === null) return null;
    if (v === Object(v) ? !(v instanceof g.EventTarget) : true)
      throw new TypeError(where + ': Argument 15 ' + (v === Object(v)
        ? 'does not implement interface EventTarget.' : 'is not an object.'));
    return v;
  }
  // initNSMouseEvent is initMouseEvent and then the pressure and input source.
  function initMouse(where, ns) {
    return function (type) {
      var a = arguments;
      var rt = related(where, a[14]);
      var st = ui.reinit(this, where, a, a[3]);
      if (!st) return;
      st.detail = a[4] | 0;
      st.screenX = a[5] | 0;
      st.screenY = a[6] | 0;
      st.clientX = a[7] | 0;
      st.clientY = a[8] | 0;
      flags(st, [a[9], a[10], a[11], a[12]]);
      st.button = (a[13] << 16) >> 16;
      st.relatedTarget = rt;
      if (!ns) return;
      st.mozPressure = Math.fround(+a[15] || 0);
      st.mozInputSource = a[16] & 0xffff;
    };
  }
  var MouseEvent = ui.make('MouseEvent', g.UIEvent, ['UIEventInit', 'EventModifierInit', 'MouseEventInit'],
    coords(floor), 'mouseevent mouseevents');
  ops(MouseEvent.prototype, {
    initMouseEvent: initMouse('MouseEvent.initMouseEvent'),
    getModifierState: modifiers('MouseEvent.getModifierState'),
    initNSMouseEvent: initMouse('MouseEvent.initNSMouseEvent', true),
  });
  var X = slot('clientX');
  var Y = slot('clientY');
  attrs(MouseEvent.prototype, {
    screenX: null, screenY: null, pageX: X, pageY: Y, clientX: null, clientY: null, x: X, y: Y,
    offsetX: offset(0), offsetY: offset(1), ctrlKey: null, shiftKey: null, altKey: null, metaKey: null,
    button: null, buttons: null, relatedTarget: null, movementX: null, movementY: null,
    mozPressure: null, mozInputSource: null,
  });
  var SOURCES = {};
  'UNKNOWN MOUSE PEN ERASER CURSOR TOUCH KEYBOARD'.split(' ').forEach(function (k, i) {
    SOURCES['MOZ_SOURCE_' + k] = i;
  });
  ui.consts(MouseEvent, SOURCES);

  // --- PointerEvent -----------------------------------------------------------
  // The two ways to state a pen's angle (Pointer Events 3, "converting between
  // tiltX/tiltY and altitudeAngle/azimuthAngle"): whichever pair the page gave
  // alone, the other is derived from it. Gecko first brings the azimuth into
  // [0, 2π), the altitude into [0, π/2] and each tilt into [-90, 90].
  function quadrant(az, lo, hi) {
    return az > lo && az < hi;
  }
  function tilts(alt, az) {
    alt = Math.min(Math.max(alt, 0), H);
    az = ((az % (4 * H)) + 4 * H) % (4 * H);
    if (alt !== 0) {
      var t = Math.tan(alt);
      return [Math.atan(Math.cos(az) / t), Math.atan(Math.sin(az) / t)];
    }
    var x = az < H || az > 3 * H ? H : quadrant(az, H, 3 * H) ? -H : 0;
    return [x, quadrant(az, 0, 2 * H) ? H : quadrant(az, 2 * H, 4 * H) ? -H : 0];
  }
  function wrap(t) {
    return t > 90 ? t - 180 * Math.ceil((t - 90) / 180) : t < -90 ? t + 180 * Math.ceil((-90 - t) / 180) : t;
  }
  function angles(tx, ty) {
    tx = wrap(tx);
    ty = wrap(ty);
    var x = tx / DEG;
    var y = ty / DEG;
    var flat = Math.abs(tx) === 90 || Math.abs(ty) === 90;
    var az = tx === 0 ? (ty > 0 ? H : ty < 0 ? 3 * H : 0) : ty === 0 ? (tx < 0 ? 2 * H : 0) : flat ? 0
      : (Math.atan2(Math.tan(y), Math.tan(x)) + 4 * H) % (4 * H);
    var alt = flat ? 0 : tx === 0 ? H - Math.abs(y) : ty === 0 ? H - Math.abs(x)
      : Math.atan(1 / Math.sqrt(Math.pow(Math.tan(x), 2) + Math.pow(Math.tan(y), 2)));
    return [alt, az];
  }
  var pointerCoords = coords(same);
  var PointerEvent = ui.make('PointerEvent', MouseEvent,
    ['UIEventInit', 'EventModifierInit', 'MouseEventInit', 'PointerEventInit'], function (st, given) {
      pointerCoords(st);
      st.mozPressure = st.pressure;
      var tilt = given.tiltX || given.tiltY;
      var angle = given.altitudeAngle || given.azimuthAngle;
      if (angle && !tilt) {
        var t = tilts(st.altitudeAngle, st.azimuthAngle);
        st.tiltX = Math.round(t[0] * DEG);
        st.tiltY = Math.round(t[1] * DEG);
      } else if (tilt && !angle) {
        var a = angles(st.tiltX, st.tiltY);
        st.altitudeAngle = a[0];
        st.azimuthAngle = a[1];
      }
    });
  ops(PointerEvent.prototype, {
    getCoalescedEvents: copy('coalescedEvents'),
    getPredictedEvents: copy('predictedEvents'),
  });
  attrs(PointerEvent.prototype, ['pointerId', 'width', 'height', 'pressure', 'tangentialPressure', 'tiltX',
    'tiltY', 'twist', 'altitudeAngle', 'azimuthAngle', 'pointerType', 'isPrimary', 'persistentDeviceId']);

  // --- KeyboardEvent ----------------------------------------------------------
  // A constructed key event is never composed, whatever its init says (measured).
  var KeyboardEvent = ui.make('KeyboardEvent', g.UIEvent, ['UIEventInit', 'EventModifierInit', 'KeyboardEventInit'],
    function (st) {
      st.composed = false;
    }, 'keyboardevent');
  ops(KeyboardEvent.prototype, {
    getModifierState: modifiers('KeyboardEvent.getModifierState'),
    initKeyboardEvent: function initKeyboardEvent(type) {
      var a = arguments;
      var st = ui.reinit(this, 'KeyboardEvent.initKeyboardEvent', a, a[3]);
      if (!st) return;
      st.key = a[4] === undefined ? '' : String(a[4]);
      st.location = a[5] >>> 0;
      flags(st, [a[6], a[7], a[8], a[9]]);
      st.keyCode = st.charCode = 0;
    },
  });
  attrs(KeyboardEvent.prototype, ['charCode', 'keyCode', 'altKey', 'ctrlKey', 'shiftKey', 'metaKey', 'location',
    'repeat', 'isComposing', 'key', 'code']);
  var KEYS = { DOM_KEY_LOCATION_STANDARD: 0, DOM_KEY_LOCATION_LEFT: 1, DOM_KEY_LOCATION_RIGHT: 2,
    DOM_KEY_LOCATION_NUMPAD: 3 };
  // Gecko's 186 virtual key codes, in its order: a name, `=code` where the
  // code is not the one before it plus one.
  var code = 0;
  ('CANCEL=3 HELP=6 BACK_SPACE=8 TAB CLEAR=12 RETURN SHIFT=16 CONTROL ALT PAUSE CAPS_LOCK KANA HANGUL=21 EISU '
    + 'JUNJA FINAL HANJA KANJI=25 ESCAPE=27 CONVERT NONCONVERT ACCEPT MODECHANGE SPACE PAGE_UP PAGE_DOWN END '
    + 'HOME LEFT UP RIGHT DOWN SELECT PRINT EXECUTE PRINTSCREEN INSERT DELETE 0=48 1 2 3 4 5 6 7 8 9 COLON '
    + 'SEMICOLON LESS_THAN EQUALS GREATER_THAN QUESTION_MARK AT A B C D E F G H I J K L M N O P Q R S T U V W '
    + 'X Y Z WIN CONTEXT_MENU=93 SLEEP=95 NUMPAD0 NUMPAD1 NUMPAD2 NUMPAD3 NUMPAD4 NUMPAD5 NUMPAD6 NUMPAD7 '
    + 'NUMPAD8 NUMPAD9 MULTIPLY ADD SEPARATOR SUBTRACT DECIMAL DIVIDE F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 '
    + 'F13 F14 F15 F16 F17 F18 F19 F20 F21 F22 F23 F24 NUM_LOCK=144 SCROLL_LOCK WIN_OEM_FJ_JISHO '
    + 'WIN_OEM_FJ_MASSHOU WIN_OEM_FJ_TOUROKU WIN_OEM_FJ_LOYA WIN_OEM_FJ_ROYA CIRCUMFLEX=160 EXCLAMATION '
    + 'DOUBLE_QUOTE HASH DOLLAR PERCENT AMPERSAND UNDERSCORE OPEN_PAREN CLOSE_PAREN ASTERISK PLUS PIPE '
    + 'HYPHEN_MINUS OPEN_CURLY_BRACKET CLOSE_CURLY_BRACKET TILDE VOLUME_MUTE=181 VOLUME_DOWN VOLUME_UP '
    + 'COMMA=188 PERIOD=190 SLASH BACK_QUOTE OPEN_BRACKET=219 BACK_SLASH CLOSE_BRACKET QUOTE META=224 ALTGR '
    + 'WIN_ICO_HELP=227 WIN_ICO_00 PROCESSKEY WIN_ICO_CLEAR WIN_OEM_RESET=233 WIN_OEM_JUMP WIN_OEM_PA1 '
    + 'WIN_OEM_PA2 WIN_OEM_PA3 WIN_OEM_WSCTRL WIN_OEM_CUSEL WIN_OEM_ATTN WIN_OEM_FINISH WIN_OEM_COPY '
    + 'WIN_OEM_AUTO WIN_OEM_ENLW WIN_OEM_BACKTAB ATTN CRSEL EXSEL EREOF PLAY ZOOM PA1=253 WIN_OEM_CLEAR')
    .split(' ').forEach(function (k) {
      var p = k.split('=');
      code = p.length > 1 ? +p[1] : code + 1;
      KEYS['DOM_VK_' + p[0]] = code;
    });
  ui.consts(KeyboardEvent, KEYS);

  // --- FocusEvent, InputEvent -------------------------------------------------
  var FocusEvent = ui.make('FocusEvent', g.UIEvent, ['UIEventInit', 'FocusEventInit'], null, 'focusevent');
  attrs(FocusEvent.prototype, ['relatedTarget']);
  var InputEvent = ui.make('InputEvent', g.UIEvent, ['UIEventInit', 'InputEventInit']);
  ops(InputEvent.prototype, { getTargetRanges: copy('targetRanges') });
  attrs(InputEvent.prototype, ['isComposing', 'inputType', 'data', 'dataTransfer']);
})(globalThis);
