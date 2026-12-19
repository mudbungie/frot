// Receiver-check sweep (bl-9df0): every getter, setter and operation of every
// interface prototype the window exposes, called on a plain object. Only the
// answers that are NOT the WebIDL receiver error are kept (`odd`), with the
// constructors that are no interface (`plain`): run on Firefox 153.0esr
// (identity.md §3.19 rig) they are sweep153.json. ECMAScript's own
// classes are the engine's, with the engine's messages, and are left out.
var ES = /^(ArrayBuffer|SharedArrayBuffer|DataView|Map|Set|WeakMap|WeakSet|WeakRef|FinalizationRegistry|Promise|Symbol|BigInt|Iterator|DisposableStack|AsyncDisposableStack)$/;
var seen = [], odd = {}, waits = [], plain = [];
function call(I, label, member, fn) {
  var key = I + '.' + label;
  seen.push(key);
  var want = "TypeError:'" + member + "' called on an object that does not implement interface " + I + '.';
  function put(how, e) {
    var got = e && e.name + ':' + e.message;
    odd[key] = how + (got === want ? '' : ' ' + got);
  }
  try {
    var v = fn.call({});
    if (v instanceof Promise) {
      waits.push(v.then(function () { odd[key] = 'RESOLVED'; }, function (e) { put('REJECT', e); }));
    } else {
      odd[key] = 'VALUE ' + typeof v;
    }
  } catch (e) {
    put('THROW', e);
    if (odd[key] === 'THROW') delete odd[key];
  }
}
Object.getOwnPropertyNames(window).sort().forEach(function (I) {
  var C = Object.getOwnPropertyDescriptor(window, I).value;
  if (typeof C !== 'function' || !C.prototype || ES.test(I)) return;
  var P = C.prototype, tag = Object.getOwnPropertyDescriptor(P, Symbol.toStringTag);
  // A constructor whose prototype carries no tag is no interface: ECMAScript's.
  if (!tag && /^[A-Z]/.test(I)) plain.push(I);
  if (!tag || tag.value !== I) return;
  Reflect.ownKeys(P).forEach(function (k) {
    var d = Object.getOwnPropertyDescriptor(P, k), s = typeof k === 'symbol' ? '@@' + k.description.slice(7) : k;
    if (k === 'constructor') return;
    if (d.get) call(I, 'get ' + s, 'get ' + s, d.get);
    if (d.set) call(I, 'set ' + s, 'set ' + s, d.set);
    if (typeof d.value === 'function') call(I, s, d.value.name, d.value);
  });
});
Promise.all(waits).then(function () { resolve({ seen: seen, odd: odd, plain: plain }); });
