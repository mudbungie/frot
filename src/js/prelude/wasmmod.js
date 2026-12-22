// WebAssembly, part 3 of 3: Module, Instance and the namespace (js.md §26.6).
// Published whole: the thirteen members Firefox 153 lists first, in its
// order. Tag, Exception, JSTag, promising, Suspending and SuspendError are
// absent — a page's feature test reads the true answer.
(function (g) {
  'use strict';
  var brand = g.__frot_brand, slots = g.__frot_slots, W = g.__frot_wasm, S = W.S, sys = W.sys;
  var isObject = W.isObject, isNew = W.isNew, atLeast = W.atLeast;
  delete g.__frot_wasm;
  var NOT_BYTES = 'first argument must be an ArrayBuffer or typed array object';

  // A BufferSource's bytes, copied: a module is what the bytes were when given.
  function bytes(v, otherwise) {
    // A detached buffer has no bytes — and the engine will not view one.
    if (ArrayBuffer.isView(v) || Object.prototype.toString.call(v) === '[object ArrayBuffer]') {
      if (!v.byteLength) return new Uint8Array(0);
      return new Uint8Array(v.buffer || v, v.byteOffset || 0, v.byteLength).slice();
    }
    throw new TypeError(otherwise || NOT_BYTES);
  }
  // CompileError text is the interpreter's own wording (a declared difference);
  // the asynchronous entry points prefix it as Firefox does.
  function compile(u8, prefix) {
    var made = sys.compile(u8);
    if (made[0] === '') {
      // The validator's own words, save for the one refusal measured exactly.
      var magic = u8[0] === 0 && u8[1] === 0x61 && u8[2] === 0x73 && u8[3] === 0x6d;
      throw new W.CompileError(prefix + (magic ? made[1] : 'at offset 0: failed to match magic number'));
    }
    var module = Object.create(Module.prototype);
    slots(module).module = +made[0];
    return module;
  }
  function handleOf(module) {
    var m = slots(module).module;
    if (m === undefined) throw new TypeError('first argument must be a WebAssembly.Module');
    return m;
  }

  function Module(source) {
    isNew(new.target, 'Module');
    atLeast(arguments, 1, 'WebAssembly.Module');
    return compile(bytes(source), '');
  }
  W.seal('Module', Module, {});
  var statics = {
    imports(module) {
      atLeast(arguments, 1, 'WebAssembly.Module.imports');
      return sys.imports(handleOf(module)).map(function (d) {
        return { module: d[0], name: d[1], kind: d[2] };
      });
    },
    exports(module) {
      atLeast(arguments, 1, 'WebAssembly.Module.exports');
      return sys.exports(handleOf(module)).map(function (d) {
        return { name: d[0], kind: d[1] };
      });
    },
    customSections(module, name) {
      atLeast(arguments, 2, 'WebAssembly.Module.customSections');
      return sys.sections(handleOf(module), String(name)).map(function (data) {
        return new Uint8Array(data).buffer;
      });
    },
  };
  Object.keys(statics).forEach(function (k) {
    Module[k] = brand(statics[k], k);
  });

  // What Rust is given for one declared import `d` = [module, name, kind,
  // type]: a wasm object's handle, or -(slot + 1) for a page function.
  function given(d, v) {
    function not(what) {
      return new W.LinkError("import object field '" + d[1] + "' is not a " + what);
    }
    var s = slots(v), type = d[3];
    if (d[2] === 'function') {
      if (typeof v !== 'function') throw not('Function');
      if (s.wasm !== undefined) return s.wasm;
      var sig = type.split(':');
      return -S.fns.push({ fn: v, params: sig[0], results: sig[1] });
    }
    if (d[2] === 'memory' || d[2] === 'table') {
      if (s[d[2]] === undefined) throw not(d[2] === 'memory' ? 'Memory' : 'Table');
      return s[d[2]];
    }
    if (s.global !== undefined) return s.global;
    // A plain value may stand for an immutable global.
    if (type[1] === '1') throw new W.LinkError('imported global mutability mismatch');
    if (type[0] === 'I' ? typeof v !== 'bigint' : 'ifd'.includes(type[0]) && typeof v !== 'number') {
      throw not(type[0] === 'I' ? 'BigInt' : 'Number');
    }
    return sys.global(type[0], false, W.toWasm(type[0], v));
  }

  function link(instance, m, imports) {
    var declared = sys.imports(m);
    if (imports !== undefined ? !isObject(imports) : declared.length) {
      throw new TypeError('second argument must be an object');
    }
    var rows = sys.instantiate(m, declared.map(function (d) {
      if (!isObject(imports[d[0]])) {
        throw new TypeError("import object field '" + d[0] + "' is not an Object");
      }
      return given(d, imports[d[0]][d[1]]);
    }));
    var head = rows[0];
    if (head[0] === 'link') throw new W.LinkError(head[1]);
    if (head[0] === 'range') throw new RangeError('out of memory');
    if (head[0] === 'trap') throw W.trap(+head[1]);
    var exports = Object.create(null);
    rows.slice(1).forEach(function (row) {
      var value = W.wrap(row[1], +row[2], +row[3]);
      Object.defineProperty(exports, row[0], { value: value, enumerable: true });
    });
    slots(instance).exports = Object.freeze(exports);
    // The start function, made an ordinary export by Rust (js.md §26.3).
    if (head[1] !== '') W.drive(sys.call(+head[1], []));
    return instance;
  }

  function Instance(module) {
    isNew(new.target, 'Instance');
    atLeast(arguments, 1, 'WebAssembly.Instance');
    link(this, handleOf(module), arguments[1]);
  }
  W.seal('Instance', Instance, {
    get exports() {
      W.own(this, 'exports', 'get exports');
      return slots(this).exports;
    },
  });

  // An asynchronous entry point: an argument error is a rejection, and the
  // work settles `hops` tasks on — measured: a compile settles after a zero
  // timer set in the same turn, and an instantiate begun before it, after it.
  function hop(n, run) {
    g.__frot_task(n > 1 ? function () { hop(n - 1, run); } : run);
  }
  function later(hops, prepare) {
    return function () {
      try {
        var work = prepare.apply(undefined, arguments);
      } catch (e) {
        return Promise.reject(e);
      }
      return new Promise(function (resolve, reject) {
        hop(hops, function () {
          try {
            resolve(work());
          } catch (e) {
            reject(e);
          }
        });
      });
    };
  }
  var ASYNC = 'wasm validation error: ';
  var compileLater = later(2, function (source) {
    atLeast(arguments, 1, 'WebAssembly.compile');
    var u8 = bytes(source);
    return function () {
      return compile(u8, ASYNC);
    };
  });
  var instantiateLater = later(3, function (source, imports) {
    atLeast(arguments, 1, 'WebAssembly.instantiate');
    var m = slots(source).module;
    if (m !== undefined) {
      if (imports !== undefined && !isObject(imports)) throw new TypeError('second argument must be an object');
      return function () {
        return link(Object.create(Instance.prototype), m, imports);
      };
    }
    var u8 = bytes(source, 'first argument must be a WebAssembly.Module, ArrayBuffer or typed array object');
    return function () {
      var module = compile(u8, ASYNC);
      var instance = link(Object.create(Instance.prototype), slots(module).module, imports);
      return { module: module, instance: instance };
    };
  });
  // The bytes of a Response, or of a promise for one.
  function streamed(source) {
    return Promise.resolve(source).then(function (response) {
      if (!(response instanceof g.Response)) {
        throw new TypeError('WebAssembly: Expected Response or Promise resolving to Response');
      }
      var mime = response.headers.get('Content-Type') || '';
      if (mime.toLowerCase() !== 'application/wasm') {
        throw new TypeError("WebAssembly: Response has unsupported MIME type '" + mime +
          "' expected 'application/wasm'");
      }
      if (!response.ok) throw new TypeError('WebAssembly: Response does not have ok status');
      return response.arrayBuffer();
    });
  }

  var WebAssembly = {
    compile(source) {
      return compileLater.apply(undefined, arguments);
    },
    instantiate(source) {
      return instantiateLater.apply(undefined, arguments);
    },
    validate(source) {
      atLeast(arguments, 1, 'WebAssembly.validate');
      return sys.validate(bytes(source));
    },
    compileStreaming(source) {
      return streamed(source).then(function (buffer) {
        return compileLater(buffer);
      });
    },
    instantiateStreaming(source) {
      var imports = arguments[1];
      return streamed(source).then(function (buffer) {
        return instantiateLater(buffer, imports);
      });
    },
  };
  Object.keys(WebAssembly).forEach(function (k) {
    brand(WebAssembly[k], k);
  });
  [Module, Instance, W.Memory, W.Table, W.Global, W.CompileError, W.LinkError, W.RuntimeError].forEach(function (C) {
    Object.defineProperty(WebAssembly, C.name, { value: C, writable: true, configurable: true });
  });
  Object.defineProperty(WebAssembly, Symbol.toStringTag, { value: 'WebAssembly', configurable: true });
  Object.defineProperty(g, 'WebAssembly', { value: WebAssembly, writable: true, configurable: true });
})(globalThis);
