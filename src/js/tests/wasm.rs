//! The WebAssembly JavaScript API (`bl-62f0`, js.md §26.6): `wasm/probe.js`
//! run in frot against Firefox 153.0esr's answers to the same probe
//! (`wasm/firefox153.json`, the identity.md §3.19 rig, 2026-12-21).
//!
//! The capture leaves out the members of the four interfaces frot does not
//! have (`Tag`, `Exception`, `Suspending`, `SuspendError`): their absence is
//! declared once each below, as `shape.ns.*`.

use super::firefox_misses;

const ORDER: &str = "compile instantiate validate compileStreaming instantiateStreaming Module \
                     Instance Memory Table Global CompileError LinkError RuntimeError @@toStringTag";
const PAGE_SIZE: &str = "CompileError: the custom page sizes proposal must be enabled to \
                         customize a memory's page size (at offset 0xb)";

/// What frot answers otherwise (js.md §26.6, "Declared differences").
const DECLARED: [(&str, &str); 25] = [
    // No exception handling, no JS promise integration (bl-e349).
    ("shape.order", ORDER),
    ("shape.ns.Tag", "none"),
    ("shape.ns.Exception", "none"),
    ("shape.ns.JSTag", "none"),
    ("shape.ns.promising", "none"),
    ("shape.ns.Suspending", "none"),
    ("shape.ns.SuspendError", "none"),
    // A function's `prototype` cannot follow properties defined after it.
    (
        "shape.i.Module.ctorOrder",
        "prototype name length imports exports customSections",
    ),
    // No resizable buffers over a memory.
    (
        "shape.i.Memory.protoOrder",
        "grow buffer constructor @@toStringTag",
    ),
    ("shape.i.Memory.proto.toFixedLengthBuffer", "null"),
    ("shape.i.Memory.proto.toResizableBuffer", "null"),
    ("mem.resizableApi", "undefined"),
    // The proposals the interpreter does not run: a module using one does
    // not validate.
    ("validate.exceptions", "false"),
    ("validate.exnref", "false"),
    ("validate.function_references", "false"),
    ("validate.gc", "false"),
    ("validate.relaxed_simd", "false"),
    ("validate.simd", "false"),
    ("validate.threads", "false"),
    (
        "memory.sharedOk",
        "TypeError: shared memory is not supported",
    ),
    // The validator's words, not SpiderMonkey's.
    ("err.gc_compile", PAGE_SIZE),
    (
        "err.wide_compile",
        "CompileError: wide arithmetic support is not enabled (at offset 0x25)",
    ),
    // The engine's words and its errors' own properties (js.md §8).
    ("inst.asCtor", "TypeError: not a constructor"),
    ("exp.setExport", "TypeError: 'add' is read-only"),
    ("module.trapProps", r#"["message,stack",true,true]"#),
];

#[test]
fn webassembly_answers_as_firefox_153_does() {
    let wrong = firefox_misses(
        "<!doctype html><html><body></body></html>",
        include_str!("wasm/probe.js"),
        include_str!("wasm/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
