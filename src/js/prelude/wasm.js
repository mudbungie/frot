// WebAssembly, part 1 of 3: values, errors and the call loop (js.md §26).
//
// The interpreter is Rust's (`__frot_wasm_*`, src/js/syscall/wasm.rs); every
// thing a page can see of WebAssembly is here and in wasmobj.js / wasmmod.js.
// Rust holds no JavaScript value: a wasm object is a handle (a number), a page
// function a module imports is a slot (a number), an externref value an id (a
// number) — and the three tables that turn them back live below, on the
// agent's shared loop state so every window of the agent reads one store.
// Shapes and messages are Firefox 153's, measured (tests/fixtures/js/
// webassembly-153.json).
(function (g) {
  'use strict';
  var brand = g.__frot_brand, slots = g.__frot_slots;
  var S = g.__frot_loop.wasm || (g.__frot_loop.wasm = {
    fns: [],            // slot -> { fn, params, results }: imported page functions
    objs: new Map(),    // handle -> the one JS object for that wasm object
    vals: [],           // id -> an externref's JavaScript value
    ids: new Map(),     // ... and back, so one value has one id
  });

  // The syscalls, taken off the window: they trust the handles they are
  // given, so a page must not be able to call one.
  var sys = {};
  Object.getOwnPropertyNames(g).forEach(function (k) {
    if (k.indexOf('__frot_wasm_') !== 0) return;
    sys[k.slice(12)] = g[k];
    delete g[k];
  });

  function hidden(obj, key, value) {
    Object.defineProperty(obj, key, { value: value, writable: true, configurable: true });
  }

  // CompileError, LinkError, RuntimeError: Error subclasses callable without
  // `new`, whose prototype owns message, name, constructor in that order.
  function errorType(name) {
    var E = brand(function (message) {
      return Reflect.construct(Error, arguments.length ? [message] : [], new.target || E);
    }, name);
    Object.setPrototypeOf(E, Error);
    E.prototype = Object.create(Error.prototype);
    hidden(E.prototype, 'message', '');
    hidden(E.prototype, 'name', name);
    hidden(E.prototype, 'constructor', E);
    Object.defineProperty(E, 'prototype', { writable: false });
    // Own keys in Firefox's order: prototype, length, name.
    delete E.length;
    delete E.name;
    Object.defineProperty(E, 'length', { value: 1, configurable: true });
    Object.defineProperty(E, 'name', { value: name, configurable: true });
    return E;
  }
  var CompileError = errorType('CompileError');
  var LinkError = errorType('LinkError');
  var RuntimeError = errorType('RuntimeError');

  // wasmi's trap codes (pinned by a Rust test) -> what Firefox says.
  var TRAPS = [, 'unreachable executed', 'index out of bounds', 'index out of bounds',
    'indirect call to null', 'integer divide by zero', 'integer overflow',
    'invalid conversion to integer', , 'indirect call signature mismatch'];
  function trap(code) {
    if (code === 8) return new g.InternalError('too much recursion');
    return new RuntimeError(TRAPS[code] || 'wasm trap');
  }

  function number(v) {
    if (typeof v === 'bigint') throw new TypeError("can't convert BigInt to number");
    return +v;
  }
  var NOT_EXPORTED = 'can only pass WebAssembly exported functions to funcref';
  // ToWebAssemblyValue: a JS value as the wasm type `t` (one letter, the
  // alphabet of __frot_wasm_signature). References cross as numbers or null.
  function toWasm(t, v) {
    switch (t) {
      case 'i': return number(v) | 0;
      case 'I':
        if (typeof v === 'number') throw new TypeError("can't convert " + v + ' to BigInt');
        return BigInt.asIntN(64, BigInt(v));
      case 'f': return Math.fround(number(v));
      case 'd': return number(v);
      case 'F':
        if (v === null) return null;
        if (typeof v !== 'function' || slots(v).wasm === undefined) throw new TypeError(NOT_EXPORTED);
        return slots(v).wasm;
      case 'r':
        if (v === null) return null;
        if (!S.ids.has(v)) { S.ids.set(v, S.vals.length); S.vals.push(v); }
        return S.ids.get(v);
      default: throw new TypeError('cannot pass value to or from JS');
    }
  }
  // ToJSValue, for the two types that do not arrive as themselves.
  function toJs(t, v) {
    if (t === 'v') throw new TypeError('cannot pass value to or from JS');
    if (v === null) return null;
    return t === 'F' ? func(v) : t === 'r' ? S.vals[v] : v;
  }

  // A page function's return value as a module's `results`.
  function results(types, out) {
    if (types.length === 0) return [];
    if (types.length === 1) return [toWasm(types, out)];
    var list = Array.from(out);
    if (list.length !== types.length) throw new TypeError('wrong number of values returned by JS function');
    return list.map(function (v, i) { return toWasm(types[i], v); });
  }

  // Run a call to its end. A row from Rust is [0, ...results], [1, depth,
  // slot, ...args] (stopped at a page function), [2, trap code], or [3]: the
  // CPU budget is spent — stop here, where the engine's interrupt ends the
  // run as it ends any script that outran its budget (js.md §26.4).
  function drive(row) {
    for (;;) {
      if (row[0] === 0) return row;
      if (row[0] === 2) throw trap(row[1]);
      if (row[0] === 3) for (;;) {}
      var depth = row[1], slot = S.fns[row[2]], answer;
      try {
        var args = [];
        for (var i = 3; i < row.length; i++) args.push(toJs(slot.params[i - 3], row[i]));
        answer = results(slot.results, slot.fn.apply(undefined, args));
      } catch (e) {
        sys.unwind(depth);
        throw e;
      }
      row = sys.resume(depth, answer);
    }
  }

  // The one JS function for wasm function `handle`: named by its function
  // index, `length` its parameter count, no `prototype`, not a constructor.
  function func(handle, index) {
    var made = S.objs.get(handle);
    if (made) return made;
    var sig = sys.signature(handle).split(':'), params = sig[0], out = sig[1];
    var f = (...args) => {
      var row = drive(sys.call(handle, Array.from(params, function (t, i) { return toWasm(t, args[i]); })));
      if (out.length === 0) return undefined;
      if (out.length === 1) return toJs(out, row[1]);
      return Array.from(out, function (t, i) { return toJs(t, row[i + 1]); });
    };
    // Own keys in Firefox's order: name, then length.
    delete f.length;
    delete f.name;
    brand(f, String(index === undefined ? handle : index));
    Object.defineProperty(f, 'length', { value: params.length, configurable: true });
    slots(f).wasm = handle;
    S.objs.set(handle, f);
    return f;
  }

  hidden(g, '__frot_wasm', {
    S: S, sys: sys, func: func, drive: drive, toWasm: toWasm, toJs: toJs, trap: trap,
    CompileError: CompileError, LinkError: LinkError, RuntimeError: RuntimeError,
  });
})(globalThis);
