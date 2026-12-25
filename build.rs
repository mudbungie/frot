//! Compile frot's JS prelude to QuickJS bytecode at build time (js.md §27).
//!
//! Every document `--js` opens — the top window and each frame's — runs the
//! same 741 KB prelude. Parsing it from source was ~57 % of that run; reading
//! bytecode is a tenth of the parse. The bytecode is produced here, by the very
//! engine version the binary links (the one `rquickjs` entry in `Cargo.lock`
//! serves this build-dependency and the dependency alike), and embedded with
//! `include_bytes!` (`src/js/engine/bytecode.rs`): nothing is cached on disk,
//! nothing outlives a build, and the bytes a binary loads are only ever its own.
//!
//! The compile flags are the ones the source path used: strict global code under
//! the file name `eval_script` (rquickjs's default), no backtrace barrier.
//! Source and debug information are kept, so every function's `toString` and
//! every stack frame read exactly as before.

#[path = "src/js/prelude.rs"]
mod prelude;

use rquickjs::{qjs, Context, Ctx, Runtime};
use std::ffi::CString;

fn main() {
    println!("cargo:rerun-if-changed=src/js/prelude.rs");
    println!("cargo:rerun-if-changed=src/js/prelude");
    let rt = Runtime::new().expect("quickjs runtime");
    let ctx = Context::full(&rt).expect("quickjs context");
    let bytecode = ctx.with(|ctx| compile(&ctx, prelude::SOURCE));
    let out = std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR");
    std::fs::write(std::path::Path::new(&out).join("prelude.bc"), bytecode)
        .expect("write prelude bytecode");
}

/// `src` compiled (not run) as strict global code, serialised as bytecode.
fn compile(ctx: &Ctx<'_>, src: &str) -> Vec<u8> {
    let c = ctx.as_raw().as_ptr();
    let text = CString::new(src).expect("the prelude holds no NUL");
    let flags =
        qjs::JS_EVAL_TYPE_GLOBAL | qjs::JS_EVAL_FLAG_STRICT | qjs::JS_EVAL_FLAG_COMPILE_ONLY;
    // SAFETY: `c` is the live context `ctx` locks; `text` is NUL-terminated and
    // `src.len()` excludes the NUL, as `JS_Eval` requires; the function value is
    // freed once written, and the buffer `JS_WriteObject` allocates is copied
    // out and freed with the context's allocator.
    unsafe {
        let func = qjs::JS_Eval(
            c,
            text.as_ptr(),
            src.len() as _,
            c"eval_script".as_ptr(),
            flags as i32,
        );
        if qjs::JS_IsException(func) {
            panic!("the prelude does not compile: {:?}", ctx.catch());
        }
        let mut len = 0;
        let buf = qjs::JS_WriteObject(c, &mut len, func, qjs::JS_WRITE_OBJ_BYTECODE as i32);
        qjs::JS_FreeValue(c, func);
        assert!(!buf.is_null(), "the prelude does not serialise");
        let bytecode = std::slice::from_raw_parts(buf, len as usize).to_vec();
        qjs::js_free(c, buf.cast());
        bytecode
    }
}
