//! A buffer over bytes the engine does not own, and its end.

use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::js::engine::{Engine, JS_MEM_LIMIT};

/// Sixteen bytes a test can read back, and a switch for "they moved".
#[derive(Clone)]
struct Bytes(Rc<[Cell<u8>; 16]>, Rc<Cell<bool>>);

impl Bytes {
    fn new() -> Self {
        Bytes(Rc::default(), Rc::new(Cell::new(true)))
    }
}

// SAFETY: the cells are allocated for as long as this value (it holds the
// `Rc`), `Cell` permits writes through a shared pointer, and no reference
// into them is held across a script.
unsafe impl Backing for Bytes {
    fn span(&self) -> (*mut u8, usize) {
        (self.0.as_ptr() as *mut u8, 16)
    }

    fn live(&self) -> bool {
        self.1.get()
    }
}

fn eval(engine: &Engine, src: &str) -> String {
    engine.eval(src).unwrap()
}

/// Bind the buffer for `key` to the global `name`.
fn expose(engine: &Engine, name: &str, key: u32, bytes: &Bytes) {
    engine.context().with(|ctx| {
        let buffer = engine
            .realms()
            .aliases()
            .buffer(&ctx, key, &|| Box::new(bytes.clone()));
        ctx.globals().set(name, buffer.unwrap()).unwrap();
    });
}

#[test]
fn a_buffer_is_the_bytes_it_was_made_over() {
    let (engine, bytes) = (Engine::new(), Bytes::new());
    bytes.0[3].set(7);
    expose(&engine, "a", 1, &bytes);
    assert_eq!(
        eval(&engine, "new Uint8Array(a)[3] + ',' + a.byteLength"),
        "7,16"
    );
    eval(&engine, "new Uint8Array(a)[4] = 9");
    assert_eq!(bytes.0[4].get(), 9);
    // One object per key, and a different one for another key.
    expose(&engine, "b", 1, &bytes);
    expose(&engine, "c", 2, &Bytes::new());
    assert_eq!(eval(&engine, "[a === b, a === c].join()"), "true,false");
}

#[test]
fn a_buffer_whose_bytes_moved_is_detached_and_replaced() {
    let (engine, bytes, other) = (Engine::new(), Bytes::new(), Bytes::new());
    expose(&engine, "a", 1, &bytes);
    expose(&engine, "o", 2, &other);
    let aliases = engine.realms().aliases().clone();
    engine.context().with(|ctx| aliases.settle(&ctx));
    assert_eq!(eval(&engine, "a.byteLength"), "16");
    bytes.1.set(false);
    engine.context().with(|ctx| aliases.settle(&ctx));
    assert_eq!(eval(&engine, "[a.byteLength, o.byteLength].join()"), "0,16");
    // The key's next buffer is a new object over the new bytes.
    expose(&engine, "b", 1, &Bytes::new());
    assert_eq!(eval(&engine, "[a === b, b.byteLength].join()"), "false,16");
    // A key is detached by name whether or not its bytes moved.
    engine.context().with(|ctx| aliases.drop_key(&ctx, 2));
    assert_eq!(eval(&engine, "[o.byteLength, b.byteLength].join()"), "0,16");
}

#[test]
fn a_detached_buffer_survives_collection_and_a_live_one_the_engine() {
    let (engine, bytes) = (Engine::new(), Bytes::new());
    expose(&engine, "a", 1, &bytes);
    expose(&engine, "b", 2, &bytes);
    engine.context().with(|ctx| {
        engine.realms().aliases().drop_key(&ctx, 1);
        ctx.globals().remove("a").unwrap();
        ctx.run_gc();
    });
    assert_eq!(eval(&engine, "b.byteLength"), "16");
    // `b` is still attached when the engine goes: nothing frees its bytes
    // but the test's own handle.
    drop(engine);
    assert_eq!(Rc::strong_count(&bytes.0), 1);
}

#[test]
fn a_heap_with_no_room_refuses_the_buffer_and_room_given_back_allows_it() {
    let (engine, bytes) = (Engine::new(), Bytes::new());
    let realms = engine.realms();
    let made = |reserved| {
        engine.context().with(|ctx| {
            realms.reserve(&ctx, reserved);
            let made = realms
                .aliases()
                .buffer(&ctx, 1, &|| Box::new(bytes.clone()))
                .is_ok();
            ctx.catch();
            made
        })
    };
    assert!(!made(JS_MEM_LIMIT));
    assert!(!made(usize::MAX));
    assert!(made(0));
}

#[test]
fn a_listed_buffer_cannot_be_transferred_in_any_realm() {
    let (engine, bytes) = (Engine::new(), Bytes::new());
    expose(&engine, "a", 1, &bytes);
    let refuses = "['transfer', 'transferToFixedLength', 'transferToImmutable'].map(k => {\
        try { a[k](k.length) } catch (e) { return e instanceof TypeError } }).join()";
    assert_eq!(eval(&engine, refuses), "true,true,true");
    assert_eq!(eval(&engine, "a.byteLength"), "16");
    // An ordinary buffer transfers as it always did.
    let moves = "var b = new ArrayBuffer(8), c = b.transfer(4); [b.detached, c.byteLength].join()";
    assert_eq!(eval(&engine, moves), "true,4");
    // A frame's realm has its own `ArrayBuffer`, guarded the same.
    engine.context().with(|ctx| {
        let frame = engine.realms().open(&ctx);
        let buffer = engine
            .realms()
            .aliases()
            .buffer(&frame, 1, &|| Box::new(bytes.clone()));
        frame.globals().set("a", buffer.unwrap()).unwrap();
        let held: bool = frame
            .eval("try { a.transfer(); false } catch (e) { e instanceof TypeError }")
            .unwrap();
        assert!(held);
    });
    // Once detached it is no longer listed, and is an ordinary detached buffer.
    engine
        .context()
        .with(|ctx| engine.realms().aliases().drop_key(&ctx, 1));
    let detached = "try { a.transfer() } catch (e) { String(e instanceof TypeError) }";
    assert_eq!(eval(&engine, detached), "true");
}
