//! The named-properties primitive on a bare engine (js.md §25): what the
//! hook answers, that a miss still ends a global lookup in ReferenceError,
//! and that the three bounds and the collector reach it.

use std::time::Duration;

use super::super::*;

/// `h`: a named object over `{inherited: 'proto'}` answering `known` (and a
/// symbol, as its description) and nothing else; `calls` counts the resolver.
const HOST: &str = "var calls = 0, proto = {inherited: 'proto'};\
    var h = __frot_named_object(proto, function (k) {\
      calls++; if (this !== h) throw new Error('receiver');\
      return k === 'known' ? 'named' : typeof k === 'symbol' ? k.description : undefined;\
    }, false);";

fn eval(src: &str) -> String {
    let engine = Engine::new();
    engine.eval(HOST).unwrap();
    engine.eval(src).unwrap()
}

#[test]
fn a_named_object_answers_what_it_does_not_own() {
    assert_eq!(eval("[h.known, h.nope, h[Symbol('s')]].join()"), "named,,s");
    assert_eq!(eval("['known' in h, 'nope' in h].join()"), "true,false");
    let desc = "var d = Object.getOwnPropertyDescriptor(h, 'known');\
                [d.value, d.writable, d.enumerable, d.configurable, Object.keys(h).length].join()";
    assert_eq!(eval(desc), "named,false,false,true,0");
    assert_eq!(
        eval("String(Object.getOwnPropertyDescriptor(h, 'nope'))"),
        "undefined"
    );
}

#[test]
fn own_properties_come_first_and_the_prototype_last() {
    assert_eq!(
        eval("h.own = 1; h.known2 = 2; [h.own, calls].join()"),
        "1,2"
    );
    assert_eq!(eval("[h.inherited, calls].join()"), "proto,1");
    let shadow = "Object.defineProperty(h, 'known', {value: 'own', configurable: true});\
                  var a = h.known; delete h.known; [a, h.known].join()";
    assert_eq!(eval(shadow), "own,named");
}

#[test]
fn a_named_property_cannot_be_deleted() {
    assert_eq!(
        eval("[delete h.known, h.known, delete h.nope, delete h.inherited].join()"),
        "false,named,true,true"
    );
    let strict =
        "(function () { 'use strict'; try { delete h.known } catch (e) { return e.name } })()";
    assert_eq!(eval(strict), "TypeError");
}

#[test]
fn an_index_key_reaches_the_resolver_as_a_string() {
    let src = "var seen; var o = __frot_named_object(Object.prototype, function (k) {\
               seen = typeof k + k; return k === '7' ? 'seven' : undefined; }, false);\
               [o[7], seen, 8 in o].join()";
    assert_eq!(Engine::new().eval(src).unwrap(), "seven,string7,false");
}

#[test]
fn a_named_property_is_writable_only_if_told() {
    // Unwritable: an assignment is refused (thrown, in strict code).
    assert_eq!(eval("h.known = 5; h.known"), "named");
    let strict =
        eval("(function () { 'use strict'; try { h.known = 5 } catch (e) { return e.name } })()");
    assert_eq!(strict, "TypeError");
    // Writable, and inherited: the assignment lands on the receiver.
    let src = "var p = __frot_named_object(Object.prototype, function (k) {\
               return k === 'x' ? 'named' : undefined; }, true);\
               var o = Object.create(p), a = o.x; o.x = 5;\
               [a, o.x, Object.keys(o), p.x, delete o.x, o.x].join()";
    assert_eq!(
        Engine::new().eval(src).unwrap(),
        "named,5,x,named,true,named"
    );
}

#[test]
fn under_the_global_a_miss_is_still_a_reference_error() {
    let engine = Engine::new();
    let setup = "Object.setPrototypeOf(globalThis, __frot_named_object(Object.prototype,\
                 function (k) { return k === 'known' ? 'named' : undefined; }, true));";
    engine.eval(setup).unwrap();
    assert_eq!(
        engine
            .eval("[known, typeof nope, toString === Object.prototype.toString].join()")
            .unwrap(),
        "named,undefined,true"
    );
    let err = engine.eval("nope").unwrap_err();
    assert!(
        matches!(&err, EvalError::Exception(m) if m.contains("nope is not defined")),
        "{err:?}"
    );
    let strict = engine
        .eval("(function () { 'use strict'; return nope })()")
        .unwrap_err();
    assert!(
        matches!(&strict, EvalError::Exception(m) if m.contains("nope is not defined")),
        "{strict:?}"
    );
}

#[test]
fn a_resolver_that_throws_throws_from_the_read() {
    let engine = Engine::new();
    let host = "var t = __frot_named_object(Object.prototype, function (k) { throw new RangeError('r:' + k); }, false);";
    engine.eval(host).unwrap();
    for read in [
        "t.x",
        "'x' in t",
        "Object.getOwnPropertyDescriptor(t, 'x')",
        "t.x = 1",
        "delete t.x",
    ] {
        let caught =
            format!("try {{ {read}; 'no throw' }} catch (e) {{ e.name + ' ' + e.message }}");
        assert_eq!(engine.eval(&caught).unwrap(), "RangeError r:x", "{read}");
    }
}

#[test]
fn the_cpu_budget_interrupts_a_resolver() {
    let engine = Engine::with_bounds(
        JS_MEM_LIMIT,
        Deadline::on(Clock::cpu(), Duration::from_millis(20)),
        NetBudget::network(),
    );
    let src = "var s = __frot_named_object(Object.prototype, function () { for (;;) {} }, false);\
               try { s.x } catch (e) {} 'swallowed'";
    assert_eq!(engine.eval(src), Err(EvalError::Budget));
}

#[test]
fn the_heap_cap_refuses_a_named_object_and_a_lookup_cleanly() {
    // Fill the heap to the cap with small objects, then ask for one more
    // named object: it is refused like any allocation, nothing leaks (the
    // engine's teardown aborts on a leaked object), and with the heap freed
    // the same call works. A resolver that cannot allocate throws likewise.
    // (`out` has its three slots already: recording an answer allocates
    // nothing.)
    let engine = Engine::with_bounds(8 << 20, Deadline::compute(), NetBudget::network());
    let src = "var f = function () { return [1, 2, 3, 4, 5, 6, 7, 8]; }, out = ['', '', ''], n = null;\
               var live = __frot_named_object(Object.prototype, f, false);\
               try { for (;;) n = {n: n}; } catch (e) {}\
               try { __frot_named_object(Object.prototype, f, false); out[0] = 'made'; } catch (e) { out[0] = 'refused'; }\
               try { live.x; out[1] = 'answered'; } catch (e) { out[1] = 'refused'; }\
               n = null; out[2] = typeof __frot_named_object(Object.prototype, f, false); out.join()";
    assert_eq!(engine.eval(src).unwrap(), "refused,refused,object");
}

#[test]
fn a_collection_keeps_a_resolver_alive_and_frees_a_cycle() {
    // The resolver is reachable only through its object's slot, and closes
    // over that object: a cycle the collector must see through `mark`.
    let src = "function make(i) { var o = __frot_named_object(Object.prototype,\
               function (k) { return o && k === 'i' ? i : undefined; }, false); return o; }\
               var keep = make(7), junk = [];\
               for (var i = 0; i < 20000; i++) { make(i); junk.push({a: [i]}); }\
               junk = null; keep.i";
    assert_eq!(Engine::new().eval(src).unwrap(), "7");
}

#[test]
fn the_arguments_are_checked() {
    let engine = Engine::new();
    for call in [
        "__frot_named_object(null, function () {}, false)",
        "__frot_named_object({}, 5, false)",
    ] {
        assert!(
            matches!(engine.eval(call), Err(EvalError::Exception(_))),
            "{call}"
        );
    }
}
