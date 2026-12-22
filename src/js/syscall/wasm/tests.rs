//! The WebAssembly syscalls driven raw, as `syscall/tests.rs` drives the rest:
//! the binding layer is covered here, the page-facing API by the prelude's
//! tests.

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

/// `globalThis.<name>` = fixture `name` compiled; `<name>_x` = its exports by
/// name once instantiated with `imports`.
fn load(s: &Session, name: &str, imports: &str) {
    let bytes = fixture(name);
    s.eval(&format!(
        "globalThis.{name} = +__frot_wasm_compile(new Uint8Array({bytes:?}))[0];\
         globalThis.{name}_rows = __frot_wasm_instantiate({name}, {imports});\
         globalThis.{name}_x = Object.fromEntries({name}_rows.slice(1).map(r => [r[0], +r[2]]));"
    ))
    .unwrap();
}

fn json(s: &Session, src: &str) -> String {
    s.eval(&format!(
        "JSON.stringify({src}, (k, v) => typeof v === 'bigint' ? v + 'n' : v)"
    ))
    .unwrap()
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
            "[__frot_wasm_validate(b), __frot_wasm_validate(new Uint8Array(4))]"
        ),
        "[true,false]"
    );
    assert_eq!(json(&s, "__frot_wasm_compile(b)"), r#"["0"]"#);
    let refused = json(&s, "__frot_wasm_compile(new Uint8Array(4))");
    assert!(
        refused.starts_with(r#"["","#) && refused.contains("magic"),
        "{refused}"
    );
    assert_eq!(
        json(&s, "__frot_wasm_imports(0)[1]"),
        r#"["env","note","function"]"#
    );
    assert_eq!(json(&s, "__frot_wasm_exports(0)[0]"), r#"["mem","memory"]"#);
    assert_eq!(json(&s, "__frot_wasm_sections(0, 'name').length"), "1");
    assert_eq!(
        json(&s, "__frot_wasm_sections(0, 'name')[0].length > 9"),
        "true"
    );
    // A detached view has no bytes: not a module.
    s.eval("b.buffer.transfer()").unwrap();
    assert_eq!(json(&s, "__frot_wasm_validate(b)"), "false");
}

#[test]
fn instantiation_answers_exports_or_the_refusal() {
    let s = sess();
    load(&s, "calc", "[-1, -2]");
    assert_eq!(
        json(&s, "calc_rows.slice(0, 3)"),
        r#"[["",""],["mem","memory","0"],["add","function","1"]]"#
    );
    load(&s, "start", "[-1]");
    assert_eq!(
        json(&s, "start_rows"),
        r#"[["","16"],["seen","function","17"]]"#
    );
    load(&s, "huge", "[]");
    assert_eq!(json(&s, "huge_rows"), r#"[["range",""]]"#);
    load(&s, "oob", "[]");
    assert_eq!(json(&s, "oob_rows[0][0]"), r#""trap""#);
    assert_eq!(
        json(&s, "__frot_wasm_instantiate(calc, [])[0][0]"),
        r#""link""#
    );
}

#[test]
fn a_call_answers_results_a_stop_or_a_trap() {
    let s = sess();
    load(&s, "calc", "[-1, -2]");
    assert_eq!(json(&s, "__frot_wasm_signature(calc_x.wide)"), r#""I:I""#);
    assert_eq!(json(&s, "__frot_wasm_call(calc_x.add, [2, 3])"), "[0,5]");
    assert_eq!(
        json(&s, "__frot_wasm_call(calc_x.wide, [41n])"),
        r#"[0,"42n"]"#
    );
    assert_eq!(json(&s, "__frot_wasm_call(calc_x.via, [5])"), "[1,0,0,5]");
    assert_eq!(json(&s, "__frot_wasm_call(calc_x.via, [6])"), "[1,1,0,6]");
    assert_eq!(json(&s, "__frot_wasm_unwind(1)"), "undefined");
    assert_eq!(json(&s, "__frot_wasm_resume(0, [10])"), "[0,11]");
    assert_eq!(json(&s, "__frot_wasm_call(calc_x.boom, []).length"), "2");
    assert_eq!(json(&s, "__frot_wasm_call(calc_x.boom, [])[0]"), "2");
    assert_eq!(row(Step::Budget), [Num::Number(3.0)]);
}

#[test]
fn a_spent_budget_inside_a_module_ends_the_run_as_any_script_does() {
    let s = sess_on(Deadline::on(Clock::cpu(), Duration::from_millis(20)));
    load(&s, "calc", "[-1, -2]");
    // What the prelude does with a `[3]`: stop where the engine's own
    // interrupt ends the run.
    let run = s.eval("if (__frot_wasm_call(calc_x.spin, [])[0] === 3) for (;;) {}");
    assert!(matches!(run, Err(EvalError::Budget)));
}

#[test]
fn a_memory_buffer_is_the_memory_until_it_grows() {
    let s = sess();
    load(&s, "calc", "[-1, -2]");
    s.eval("globalThis.m = calc_x.mem; globalThis.b = __frot_wasm_buffer(m)")
        .unwrap();
    assert_eq!(
        json(
            &s,
            "[b.byteLength, b === __frot_wasm_buffer(m), __frot_wasm_pages(m)]"
        ),
        "[65536,true,1]"
    );
    // A page write is what the module reads, and the reverse.
    s.eval("new Uint8Array(b)[5] = 200; __frot_wasm_call(calc_x.poke, [6, 201])")
        .unwrap();
    assert_eq!(
        json(
            &s,
            "[__frot_wasm_call(calc_x.peek, [5])[1], new Uint8Array(b)[6]]"
        ),
        "[200,201]"
    );
    // The page cannot take the bytes away, and the guard reads as the engine's.
    let refused = "(() => { try { b.transfer() } catch (e) { return e.message } })()";
    assert_eq!(
        json(&s, refused),
        r#""can't transfer a WebAssembly.Memory buffer""#
    );
    let t = "ArrayBuffer.prototype.transfer";
    let shape = format!(
        "[String({t}).includes('[native code]'), {t}.name, {t}.length, 'prototype' in {t}]"
    );
    assert_eq!(json(&s, &shape), r#"[true,"transfer",0,false]"#);
    // The module grows its memory: the old buffer is gone before the call
    // returns, and the new one carries the bytes.
    assert_eq!(json(&s, "__frot_wasm_call(calc_x.more, [1])"), "[0,1]");
    s.eval("globalThis.c = __frot_wasm_buffer(m)").unwrap();
    assert_eq!(
        json(&s, "[b.byteLength, c.byteLength, new Uint8Array(c)[5]]"),
        "[0,131072,200]"
    );
    // The page grows it — by nothing, which still detaches — then past its
    // maximum, which changes nothing.
    assert_eq!(json(&s, "[__frot_wasm_grow(m, 0), c.byteLength]"), "[2,0]");
    s.eval("globalThis.d = __frot_wasm_buffer(m)").unwrap();
    assert_eq!(
        json(&s, "[__frot_wasm_grow(m, 5), d.byteLength]"),
        "[-1,131072]"
    );
}

#[test]
fn a_page_made_memory_is_charged_to_the_engine_heap() {
    let s = sess();
    assert_eq!(json(&s, "__frot_wasm_memory(1, 2)"), "0");
    assert_eq!(
        json(
            &s,
            "[__frot_wasm_memory(2, 1), __frot_wasm_memory(2000, -1)]"
        ),
        "[-1,-1]"
    );
    // 900 pages are 56 MiB of the 64: the heap has 8 left, and 16 do not fit.
    assert_eq!(json(&s, "__frot_wasm_memory(900, -1)"), "1");
    let big = s.eval("new Uint8Array(16 << 20).length");
    assert!(matches!(big, Err(EvalError::Exception(_))), "{big:?}");
    assert_eq!(json(&s, "new Uint8Array(1 << 20).length"), "1048576");
}
