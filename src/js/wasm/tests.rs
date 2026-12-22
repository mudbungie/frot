//! The store driven directly: no engine, no prelude. Fixtures are the `.wat`
//! files under `tests/fixtures/wasm/`, committed beside their binaries.

use std::time::Duration;

use super::*;
use crate::js::engine::{Backing, Clock};
use wasmi::ValType;

mod objects;
mod start;

const CAP: usize = 64 << 20;

/// The module `tests/fixtures/wasm/<name>.hex` spells out.
pub(crate) fn fixture(name: &str) -> Vec<u8> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/wasm");
    let hex = std::fs::read_to_string(format!("{dir}/{name}.hex")).unwrap();
    let digits: Vec<u8> = hex.bytes().filter(u8::is_ascii_hexdigit).collect();
    let byte = |pair: &[u8]| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16);
    digits.chunks(2).map(|pair| byte(pair).unwrap()).collect()
}

fn n(x: f64) -> Num {
    Num::Number(x)
}

/// A store, and a clock that spends its 1 ms CPU budget when advanced.
fn store() -> (Wasm, Clock) {
    let clock = Clock::manual();
    let cpu = Deadline::on(clock.clone(), Duration::from_millis(1));
    cpu.arm();
    (Wasm::new(cpu, CAP), clock)
}

/// `calc` instantiated with both imports as page functions 0 and 1.
fn calc() -> (Wasm, Linked, Clock) {
    let (mut w, clock) = store();
    let m = w.compile(&fixture("calc")).unwrap();
    let linked = w.instantiate(m, &[-1.0, -2.0]).ok().unwrap();
    (w, linked, clock)
}

fn export(linked: &Linked, name: &str) -> u32 {
    linked.exports.iter().find(|e| e.0 == name).unwrap().2
}

fn done(w: &mut Wasm, linked: &Linked, name: &str, args: &[Num]) -> Vec<Num> {
    match w.call(export(linked, name), args) {
        Step::Done(results) => results,
        other => panic!("{name}: {other:?}"),
    }
}

#[test]
fn validate_accepts_a_module_and_refuses_garbage() {
    let (w, _) = store();
    assert!(w.validate(&fixture("calc")));
    assert!(!w.validate(b"nope"));
}

#[test]
fn compile_refuses_garbage_with_a_reason() {
    let (mut w, _) = store();
    assert!(w.compile(b"nope").unwrap_err().contains("magic"));
}

#[test]
fn a_module_declares_its_imports_exports_and_sections() {
    let (mut w, _) = store();
    let m = w.compile(&fixture("named")).unwrap();
    assert_eq!(w.imports(m)[0], ["env", "cb", "function", "i:i"]);
    assert_eq!(w.exports(m)[0], ["mem", "memory"]);
    assert_eq!(w.exports(m)[1], ["add", "function"]);
    assert_eq!(w.sections(m, "name").len(), 1);
    assert!(w.sections(m, "absent").is_empty());
    let t = w.compile(&fixture("table")).unwrap();
    assert_eq!(w.exports(t), [["t", "table"], ["g", "global"]]);
    let kinds: String = [
        ValType::I32,
        ValType::I64,
        ValType::F32,
        ValType::F64,
        ValType::V128,
        ValType::FuncRef,
        ValType::ExternRef,
    ]
    .map(value::letter)
    .iter()
    .collect();
    assert_eq!(kinds, "iIfdvFr");
}

#[test]
fn every_number_type_crosses_both_ways() {
    let (mut w, l, _) = calc();
    assert_eq!(w.signature(export(&l, "add")), "ii:i");
    assert_eq!(w.signature(export(&l, "pair")), ":iI");
    assert_eq!(w.signature(export(&l, "takes")), "r:i");
    assert_eq!(done(&mut w, &l, "add", &[n(2.0), n(3.0)]), [n(5.0)]);
    // A missing argument reads as zero.
    assert_eq!(done(&mut w, &l, "add", &[n(2.0)]), [n(2.0)]);
    assert_eq!(done(&mut w, &l, "wide", &[Num::Big(41)]), [Num::Big(42)]);
    assert_eq!(done(&mut w, &l, "half", &[Num::Big(3)]), [n(1.5)]);
    assert_eq!(done(&mut w, &l, "twice", &[n(1.25)]), [n(2.5)]);
    assert_eq!(done(&mut w, &l, "pair", &[]), [n(7.0), Num::Big(8)]);
    assert_eq!(done(&mut w, &l, "nothing", &[]), []);
    assert_eq!(done(&mut w, &l, "takes", &[n(9.0)]), [n(1.0)]);
    assert_eq!(done(&mut w, &l, "ref", &[]), [Num::Null]);
}

#[test]
fn an_import_stops_the_call_and_resume_finishes_it() {
    let (mut w, l, _) = calc();
    let asked = w.call(export(&l, "via"), &[n(5.0)]);
    assert_eq!(
        asked,
        Step::Asked {
            depth: 0,
            slot: 0,
            args: vec![n(5.0)]
        }
    );
    assert_eq!(w.resume(0, &[n(10.0)]), Step::Done(vec![n(11.0)]));
    // Every argument type arrives as the page will see it.
    let Step::Asked { slot, args, .. } = w.call(export(&l, "tell"), &[]) else {
        panic!("tell stops at note")
    };
    assert_eq!((slot, args), (1, vec![Num::Big(5), n(1.5), n(2.5)]));
    assert_eq!(w.resume(0, &[]), Step::Done(vec![]));
}

#[test]
fn a_stop_names_its_page_function() {
    let (slot, args) = (3, Vec::new());
    let stop = run::Asked { slot, args };
    assert_eq!(stop.to_string(), "page function 3");
}

#[test]
fn stops_nest_and_a_throwing_page_function_unwinds_them() {
    let (mut w, l, _) = calc();
    let via = export(&l, "via");
    let depth = |step| match step {
        Step::Asked { depth, .. } => depth,
        other => panic!("{other:?}"),
    };
    // The page function for the first stop calls back in, twice deep.
    assert_eq!(depth(w.call(via, &[n(1.0)])), 0);
    assert_eq!(depth(w.call(via, &[n(2.0)])), 1);
    assert_eq!(depth(w.call(via, &[n(3.0)])), 2);
    // The innermost page function throws: its call is dropped …
    w.unwind(2);
    // … and resuming the outermost drops the one between.
    assert_eq!(w.resume(0, &[n(7.0)]), Step::Done(vec![n(8.0)]));
    assert!(w.paused.is_empty());
}

/// `prelude/wasm.js` words a trap by its code: the codes are `wasmi`'s
/// discriminants, so an upgrade that moves one fails here.
#[test]
fn trap_codes_are_the_ones_the_prelude_words() {
    use wasmi::TrapCode as T;
    let codes = [
        T::UnreachableCodeReached,
        T::MemoryOutOfBounds,
        T::TableOutOfBounds,
        T::IndirectCallToNull,
        T::IntegerDivisionByZero,
        T::IntegerOverflow,
        T::BadConversionToInteger,
        T::StackOverflow,
        T::BadSignature,
    ];
    let numbers: Vec<u8> = codes.into_iter().map(|code| code as u8).collect();
    assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
}

#[test]
fn a_trap_reports_its_code() {
    let (mut w, l, _) = calc();
    let unreachable = wasmi::TrapCode::UnreachableCodeReached as u8;
    assert_eq!(w.call(export(&l, "boom"), &[]), Step::Trap(unreachable));
}

#[test]
fn a_spinning_module_stops_at_the_cpu_budget_and_not_before() {
    let (mut w, l, clock) = calc();
    // Many slices of work inside the budget: fuel runs out and is refilled.
    for _ in 0..3 * FUEL_SLICE / 4 {
        w.call(export(&l, "add"), &[]);
    }
    clock.advance(Duration::from_millis(2));
    assert_eq!(w.call(export(&l, "spin"), &[]), Step::Budget);
}

#[test]
fn instantiation_refusals_are_told_apart() {
    let (mut w, _) = store();
    let calc = w.compile(&fixture("calc")).unwrap();
    // An import of the wrong kind is refused in the interpreter's words.
    let mem = w.memory_new(1, None).unwrap();
    let wrong = w.instantiate(calc, &[f64::from(mem), -1.0]);
    assert!(matches!(wrong, Err(Refusal::Link(_))));
    for (oob, code) in [
        ("oob", wasmi::TrapCode::MemoryOutOfBounds),
        ("oobelem", wasmi::TrapCode::TableOutOfBounds),
    ] {
        let m = w.compile(&fixture(oob)).unwrap();
        assert_eq!(w.instantiate(m, &[]).err(), Some(Refusal::Trap(code as u8)));
    }
    for big in ["huge", "bigtable"] {
        let m = w.compile(&fixture(big)).unwrap();
        assert_eq!(w.instantiate(m, &[]).err(), Some(Refusal::Range));
    }
}

#[test]
fn wasm_objects_pass_back_in_as_imports_and_keep_one_handle() {
    let (mut w, l, _) = calc();
    let wants = w.compile(&fixture("wants")).unwrap();
    let (add, mem) = (export(&l, "mem"), export(&l, "mem"));
    assert_eq!(add, mem);
    w.call(export(&l, "poke"), &[n(0.0), n(77.0)]);
    let again = w.instantiate(wants, &[-1.0, f64::from(mem)]).ok().unwrap();
    // The memory it exports is the one it was given.
    assert_eq!(export(&again, "m"), mem);
    assert_eq!(done(&mut w, &again, "first", &[]), [n(77.0)]);
    // A re-exported page function is still a stop.
    let asked = w.call(export(&again, "f"), &[n(4.0)]);
    assert!(matches!(asked, Step::Asked { slot: 0, .. }), "{asked:?}");
    assert_eq!(w.resume(0, &[n(6.0)]), Step::Done(vec![n(6.0)]));
    // And a wasm function satisfies a function import.
    let f = export(&again, "f");
    assert!(w
        .instantiate(wants, &[f64::from(f), f64::from(mem)])
        .is_ok());
}

#[test]
fn memories_are_charged_to_the_cap() {
    let (mut w, _) = store();
    assert_eq!(w.charged(), 0);
    let m = w.memory_new(1, Some(2)).unwrap();
    assert_eq!(w.charged(), 65536);
    assert_eq!(w.grow(m, 1), Some(1));
    assert_eq!(w.charged(), 131072);
    // Past its own maximum; limits that are no memory type; past the cap.
    assert_eq!(w.grow(m, 1), None);
    assert_eq!(w.memory_new(2, Some(1)), None);
    assert_eq!(w.memory_new(2000, None), None);
    let table = w.compile(&fixture("table")).unwrap();
    w.instantiate(table, &[]).ok().unwrap();
    assert_eq!(w.charged(), 131072 + 2 * 16);
}

#[test]
fn a_view_is_live_until_its_memory_grows() {
    let (w, l, _) = calc();
    let mem = export(&l, "mem");
    let shared = Rc::new(RefCell::new(w));
    let view = View::of(&shared, mem);
    assert_eq!(view.span().1, 65536);
    assert!(view.live());
    let more = export(&l, "more");
    assert_eq!(
        shared.borrow_mut().call(more, &[n(1.0)]),
        Step::Done(vec![n(1.0)])
    );
    assert!(!view.live());
}
