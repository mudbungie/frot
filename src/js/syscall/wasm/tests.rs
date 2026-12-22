//! The WebAssembly syscalls, driven through the API the prelude builds on
//! them — the only way to one: the prelude takes them off the window
//! (`prelude/wasm.js`). What Firefox answers is `js/tests/wasm.rs`'s; here is
//! what a probe cannot show — the budget, the heap, the aliased buffer.

use std::time::Duration;

use super::{row, Num, Step};
use crate::dom::Document;
use crate::fetch::FetchSession;
use crate::js::engine::{Clock, Deadline, EvalError, NetBudget};
use crate::js::wasm::tests::fixture;
use crate::js::{Env, Session, StyleSource};

fn sess_on(cpu: Deadline) -> Session {
    let env = Env {
        url: "https://example.com/".into(),
        stands_for: None,
        user_agent: "frot-test/1".into(),
        accept_language: "en-US,en;q=0.5".into(),
        images: false,
        referrer: String::new(),
    };
    let fetch = FetchSession::new(Vec::new());
    let doc = Document::parse("<html></html>");
    Session::with_bounds(
        doc,
        StyleSource::Bare,
        env,
        &fetch,
        cpu,
        NetBudget::network(),
    )
}

fn sess() -> Session {
    sess_on(Deadline::compute())
}

/// `globalThis.<name>` = the exports of fixture `name`, instantiated with
/// the import object `imports`.
fn load(s: &Session, name: &str, imports: &str) {
    let bytes = fixture(name);
    s.eval(&format!(
        "globalThis.{name}_m = new WebAssembly.Module(new Uint8Array({bytes:?}));\
         globalThis.{name} = new WebAssembly.Instance({name}_m, {imports}).exports;"
    ))
    .unwrap();
}

fn json(s: &Session, src: &str) -> String {
    s.eval(&format!(
        "JSON.stringify({src}, (k, v) => typeof v === 'bigint' ? v + 'n' : v)"
    ))
    .unwrap()
}

/// What evaluating `src` throws, as `Name: message`.
fn thrown(s: &Session, src: &str) -> String {
    let caught = format!(
        "(() => {{ try {{ {src} }} catch (e) {{ return e.constructor.name + ': ' + e.message }} }})()"
    );
    s.eval(&caught).unwrap()
}

const CALC: &str = "{ env: { cb: x => x * 2, note() {} } }";

#[test]
fn no_syscall_is_left_on_the_window() {
    let s = sess();
    let left = "Object.getOwnPropertyNames(globalThis).filter(k => k.startsWith('__frot_wasm'))";
    assert_eq!(json(&s, left), "[]");
}

#[test]
fn a_module_is_validated_compiled_and_described() {
    let s = sess();
    let bytes = fixture("named");
    s.eval(&format!("globalThis.b = new Uint8Array({bytes:?})"))
        .unwrap();
    assert_eq!(
        json(
            &s,
            "[WebAssembly.validate(b), WebAssembly.validate(new Uint8Array(4))]"
        ),
        "[true,false]"
    );
    s.eval("globalThis.m = new WebAssembly.Module(b)").unwrap();
    // The validator's own words, for any refusal but the magic number.
    let refused = thrown(
        &s,
        "new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 9, 0, 0, 0]))",
    );
    assert!(refused.starts_with("CompileError: "), "{refused}");
    assert_eq!(
        json(&s, "WebAssembly.Module.imports(m)[1]"),
        r#"{"module":"env","name":"note","kind":"function"}"#
    );
    assert_eq!(
        json(&s, "WebAssembly.Module.exports(m)[0]"),
        r#"{"name":"mem","kind":"memory"}"#
    );
    let sections = "WebAssembly.Module.customSections(m, 'name')";
    assert_eq!(
        json(
            &s,
            &format!("[{sections}.length, {sections}[0].byteLength > 9]")
        ),
        "[1,true]"
    );
    // A detached view has no bytes: not a module.
    s.eval("b.buffer.transfer()").unwrap();
    assert_eq!(json(&s, "WebAssembly.validate(b)"), "false");
}

#[test]
fn instantiation_answers_exports_or_the_refusal() {
    let s = sess();
    load(&s, "calc", CALC);
    assert_eq!(
        json(
            &s,
            "Object.keys(calc).slice(0, 2).map(k => [k, typeof calc[k], calc[k].name])"
        ),
        r#"[["mem","object",null],["add","function","2"]]"#
    );
    // A start function runs, and its private export never shows.
    s.eval("globalThis.seen = []").unwrap();
    load(&s, "start", "{ env: { cb: x => (seen.push(x), x) } }");
    assert_eq!(
        json(&s, "[seen.length, Object.keys(start)]"),
        r#"[1,["seen"]]"#
    );
    let made = |name: &str, imports: &str| {
        let bytes = fixture(name);
        let module = format!("new WebAssembly.Module(new Uint8Array({bytes:?}))");
        thrown(
            &s,
            &format!("new WebAssembly.Instance({module}, {imports})"),
        )
    };
    assert!(made("huge", "{}").starts_with("RangeError: "));
    assert_eq!(made("oob", "{}"), "RuntimeError: index out of bounds");
    let f = "{ env: { f: calc.wide, m: calc.mem } }";
    assert_eq!(
        made("wants", f),
        "LinkError: imported function 'env.f' signature mismatch"
    );
}

#[test]
fn a_call_answers_results_a_stop_or_a_trap() {
    let s = sess();
    load(&s, "calc", "{ env: { cb: x => hook(x), note() {} } }");
    s.eval("globalThis.hook = x => x * 2").unwrap();
    assert_eq!(json(&s, "[calc.add(2, 3), calc.wide(41n)]"), r#"[5,"42n"]"#);
    assert_eq!(json(&s, "calc.via(5)"), "11");
    // A page function that calls back in, and one that throws from two
    // calls deep: both stopped calls are abandoned, and the next is clean.
    let deep =
        "globalThis.hook = x => { if (x === 6) throw new RangeError('no'); return calc.via(6) }";
    s.eval(deep).unwrap();
    assert_eq!(thrown(&s, "calc.via(5)"), "RangeError: no");
    s.eval("globalThis.hook = x => x").unwrap();
    assert_eq!(json(&s, "calc.via(1)"), "2");
    assert_eq!(
        thrown(&s, "calc.boom()"),
        "RuntimeError: unreachable executed"
    );
    assert_eq!(row(Step::Budget), [Num::Number(3.0)]);
}

#[test]
fn a_spent_budget_inside_a_module_ends_the_run_as_any_script_does() {
    let s = sess_on(Deadline::on(Clock::cpu(), Duration::from_millis(20)));
    load(&s, "calc", CALC);
    assert!(matches!(s.eval("calc.spin()"), Err(EvalError::Budget)));
}

#[test]
fn a_memory_buffer_is_the_memory_until_it_grows() {
    let s = sess();
    load(&s, "calc", CALC);
    s.eval("globalThis.m = calc.mem; globalThis.b = m.buffer")
        .unwrap();
    assert_eq!(json(&s, "[b.byteLength, b === m.buffer]"), "[65536,true]");
    // A page write is what the module reads, and the reverse.
    s.eval("new Uint8Array(b)[5] = 200; calc.poke(6, 201)")
        .unwrap();
    assert_eq!(
        json(&s, "[calc.peek(5), new Uint8Array(b)[6]]"),
        "[200,201]"
    );
    // The page cannot take the bytes away, and the guard reads as the engine's.
    assert_eq!(
        thrown(&s, "b.transfer()"),
        "TypeError: cannot transfer WebAssembly/asm.js ArrayBuffer"
    );
    let t = "ArrayBuffer.prototype.transfer";
    let shape = format!(
        "[String({t}).includes('[native code]'), {t}.name, {t}.length, 'prototype' in {t}]"
    );
    assert_eq!(json(&s, &shape), r#"[true,"transfer",0,false]"#);
    // The module grows its memory: the old buffer is gone before the call
    // returns, and the new one carries the bytes.
    assert_eq!(json(&s, "calc.more(1)"), "1");
    s.eval("globalThis.c = m.buffer").unwrap();
    assert_eq!(
        json(&s, "[b.byteLength, c.byteLength, new Uint8Array(c)[5]]"),
        "[0,131072,200]"
    );
    // The page grows it — by nothing, which still detaches — then past its
    // maximum, which changes nothing.
    assert_eq!(json(&s, "[m.grow(0), c.byteLength]"), "[2,0]");
    s.eval("globalThis.d = m.buffer").unwrap();
    assert!(thrown(&s, "m.grow(5)").starts_with("RangeError: "));
    assert_eq!(json(&s, "d.byteLength"), "131072");
}

#[test]
fn page_made_objects_are_charged_to_the_engine_heap() {
    let s = sess();
    let memory = |pages: u32| format!("new WebAssembly.Memory({{ initial: {pages} }})");
    assert!(thrown(&s, &memory(2000)).starts_with("RangeError: "));
    let table = "new WebAssembly.Table({ element: 'anyfunc', initial: 9000000 })";
    assert_eq!(thrown(&s, table), "RuntimeError: too many table elements");
    // 900 pages are 56 MiB of the 64: the heap has 8 left, and 16 do not fit.
    s.eval(&format!("globalThis.kept = {}", memory(900)))
        .unwrap();
    let big = s.eval("new Uint8Array(16 << 20).length");
    assert!(matches!(big, Err(EvalError::Exception(_))), "{big:?}");
    assert_eq!(json(&s, "new Uint8Array(1 << 20).length"), "1048576");
}
