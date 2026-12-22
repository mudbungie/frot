// WebAssembly, part 2 of 3: Memory, Table and Global (js.md §26.6), over
// wasm.js. Each is a handle into the Rust store kept off the object (brand.js
// `slots`), so an instance owns nothing, as in Firefox 153.
(function (g) {
  'use strict';
  var brand = g.__frot_brand, slots = g.__frot_slots, W = g.__frot_wasm, S = W.S, sys = W.sys;
  var MAX = 4294967295;

  function isObject(v) {
    return v !== null && (typeof v === 'object' || typeof v === 'function');
  }
  function isNew(target, name) {
    if (!target) throw new TypeError('calling a builtin ' + name + ' constructor without new is forbidden');
  }
  function atLeast(args, n, where) {
    if (args.length < n) {
      throw new TypeError(where + ': At least ' + n + ' argument' + (n > 1 ? 's' : '') +
        ' required, but only ' + args.length + ' passed');
    }
  }
  // The handle behind `self`, or the WebIDL-style refusal of a foreign receiver.
  function own(self, kind, method) {
    var h = slots(self)[kind];
    if (h === undefined) throw new TypeError(method + ' method called on incompatible Object');
    return h;
  }
  // [EnforceRange] unsigned long, then the type's own ceiling.
  function range(v, message, most) {
    var n = Math.trunc(Number(v));
    if (!(n >= 0 && n <= MAX)) throw new TypeError(message);
    if (n > most) throw new RangeError(message);
    return n;
  }
  function limits(descriptor, what, most) {
    if (descriptor.initial === undefined) throw new TypeError('Missing required argument initial');
    var initial = range(descriptor.initial, 'bad ' + what + ' initial size', most), maximum = -1;
    if (descriptor.maximum !== undefined) {
      maximum = range(descriptor.maximum, 'bad ' + what + ' maximum size', most);
      if (initial > maximum) throw new RangeError('initial ' + what + ' size cannot be greater than maximum');
    }
    return [initial, maximum];
  }

  // Finish an interface: brand its members native, close the prototype with
  // `constructor` and the tag, last and in that order.
  function seal(name, Ctor, proto) {
    Object.keys(proto).forEach(function (k) {
      var d = Object.getOwnPropertyDescriptor(proto, k);
      brand(d.value, k);
      brand(d.get, 'get ' + k);
      brand(d.set, 'set ' + k);
    });
    brand(Ctor, name);
    Object.defineProperty(proto, 'constructor', { value: Ctor, writable: true, configurable: true });
    Object.defineProperty(proto, Symbol.toStringTag, { value: 'WebAssembly.' + name, configurable: true });
    Ctor.prototype = proto;
    Object.defineProperty(Ctor, 'prototype', { writable: false });
    // Own keys in Firefox's order: prototype, name, length.
    delete Ctor.length;
    delete Ctor.name;
    Object.defineProperty(Ctor, 'name', { value: name, configurable: true });
    Object.defineProperty(Ctor, 'length', { value: 1, configurable: true });
    return Ctor;
  }

  // Bind `obj` to wasm object `handle`: one object per handle, both ways.
  function adopt(obj, kind, handle) {
    var s = slots(obj);
    s[kind] = handle;
    if (kind === 'table') s.type = sys.table_type(handle);
    if (kind === 'global') {
      var type = sys.global_type(handle);
      s.type = type[0];
      s.mutable = type[1] === '1';
    }
    S.objs.set(handle, obj);
    return obj;
  }

  function Memory(descriptor) {
    isNew(new.target, 'Memory');
    atLeast(arguments, 1, 'WebAssembly.Memory');
    if (!isObject(descriptor)) throw new TypeError('first argument must be a memory descriptor');
    var lim = limits(descriptor, 'Memory', 65536);
    // No threads (js.md §26.6): a shared memory is the declared difference.
    if (descriptor.shared) {
      throw new TypeError(descriptor.maximum === undefined
        ? "'shared' is true but maximum is not specified" : 'shared memory is not supported');
    }
    var handle = sys.memory(lim[0], lim[1]);
    if (handle < 0) throw new RangeError('could not allocate memory');
    adopt(this, 'memory', handle);
  }
  seal('Memory', Memory, {
    grow(delta) {
      var handle = own(this, 'memory', 'grow');
      atLeast(arguments, 1, 'WebAssembly.Memory.grow');
      var before = sys.grow(handle, range(delta, 'bad Memory grow delta', MAX));
      if (before < 0) throw new RangeError('failed to grow memory');
      return before;
    },
    get buffer() {
      return sys.buffer(own(this, 'memory', 'get buffer'));
    },
  });

  // A reference type's value when none is given.
  function unset(type, args, i) {
    return W.toWasm(type, args.length > i && args[i] !== undefined ? args[i] : type === 'r' ? undefined : null);
  }

  function Table(descriptor) {
    isNew(new.target, 'Table');
    atLeast(arguments, 1, 'WebAssembly.Table');
    if (!isObject(descriptor)) throw new TypeError('first argument must be a table descriptor');
    var type = { anyfunc: 'F', externref: 'r' }[descriptor.element];
    if (!type) throw new TypeError('bad value type');
    var lim = limits(descriptor, 'Table', MAX);
    var handle = sys.table(type, lim[0], lim[1], unset(type, arguments, 1));
    if (handle < 0) throw new RuntimeError('too many table elements');
    adopt(this, 'table', handle);
  }
  var RuntimeError = W.RuntimeError;
  seal('Table', Table, {
    get(index) {
      var handle = own(this, 'table', 'get');
      atLeast(arguments, 1, 'WebAssembly.Table.get');
      var found = sys.table_get(handle, range(index, 'bad Table get address', MAX));
      if (!found.length) throw new RangeError('bad Table get address');
      return W.toJs(slots(this).type, found[0]);
    },
    set(index, value) {
      var handle = own(this, 'table', 'set');
      atLeast(arguments, 1, 'WebAssembly.Table.set');
      var at = range(index, 'bad Table set address', MAX);
      if (!sys.table_set(handle, at, unset(slots(this).type, arguments, 1))) {
        throw new RangeError('bad Table set address');
      }
    },
    grow(delta) {
      var handle = own(this, 'table', 'grow');
      atLeast(arguments, 1, 'WebAssembly.Table.grow');
      var by = range(delta, 'bad Table grow delta', MAX);
      var before = sys.table_grow(handle, by, unset(slots(this).type, arguments, 1));
      if (before < 0) throw new RangeError('failed to grow table');
      return before;
    },
    get length() {
      return sys.table_size(own(this, 'table', 'get length'));
    },
  });

  var TYPES = { i32: 'i', i64: 'I', f32: 'f', f64: 'd', anyfunc: 'F', externref: 'r', v128: 'v' };
  function zero(type, args) {
    if (args.length > 1 && args[1] !== undefined) return W.toWasm(type, args[1]);
    return type === 'I' ? 0n : type === 'F' ? null : W.toWasm(type, type === 'r' ? undefined : 0);
  }
  function read(self, method) {
    var handle = own(self, 'global', method);
    return W.toJs(slots(self).type, sys.global_get(handle));
  }

  function Global(descriptor) {
    isNew(new.target, 'Global');
    atLeast(arguments, 1, 'WebAssembly.Global');
    if (!isObject(descriptor)) throw new TypeError('first argument must be a global descriptor');
    var type = TYPES[descriptor.value];
    if (!type) throw new TypeError('bad value type');
    if (type === 'v') throw new TypeError('cannot pass value to or from JS');
    adopt(this, 'global', sys.global(type, !!descriptor.mutable, zero(type, arguments)));
  }
  seal('Global', Global, {
    valueOf() {
      return read(this, 'valueOf');
    },
    get value() {
      return read(this, 'get value');
    },
    set value(v) {
      var handle = own(this, 'global', 'set value');
      atLeast(arguments, 1, 'WebAssembly.Global setter');
      if (!slots(this).mutable) throw new TypeError("can't set value of immutable global");
      sys.global_set(handle, W.toWasm(slots(this).type, v));
    },
  });

  // The JS object for an export: the one already made for that wasm object
  // (a page's own Memory passed in and exported back is the same object), or
  // a new one.
  var KINDS = { memory: Memory, table: Table, global: Global };
  W.wrap = function (kind, handle, index) {
    if (kind === 'function') return W.func(handle, index);
    return S.objs.get(handle) || adopt(Object.create(KINDS[kind].prototype), kind, handle);
  };
  W.isObject = isObject;
  W.isNew = isNew;
  W.atLeast = atLeast;
  W.own = own;
  W.seal = seal;
  W.Memory = Memory;
  W.Table = Table;
  W.Global = Global;
})(globalThis);
