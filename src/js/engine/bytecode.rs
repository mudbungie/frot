//! The prelude as bytecode (js.md §27): what `build.rs` compiled from
//! `js::prelude`'s concatenated source, embedded, and run in a realm.
//!
//! QuickJS reads bytecode without verifying it — malformed bytes are memory
//! unsafety, not an error (quickjs.h: "only enable JS_READ_OBJ_BYTECODE on
//! input from a trusted source"). So nothing here takes bytes: the one input
//! is the binary's own [`PRELUDE`], written by the same engine version at build
//! time. A version skew is still caught, not trusted — `JS_ReadObject` checks
//! the format version and throws, and the throw reaches the caller below.

use rquickjs::{qjs, Ctx, Error};

use super::Engine;

/// The bytecode `build.rs` wrote for the prelude.
const PRELUDE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/prelude.bc"));

/// Run the prelude in `ctx` as the source path did — strict global code, its
/// completion value dropped. A throw (the compute budget tripping inside a
/// frame's prelude, js.md §14) is left pending on `ctx` as
/// [`Error::Exception`], as rquickjs's own evals leave it.
pub(super) fn eval_prelude(ctx: &Ctx<'_>) -> rquickjs::Result<()> {
    let c = ctx.as_raw().as_ptr();
    // SAFETY: `c` is the live context `ctx` locks, and `PRELUDE` is trusted
    // input (above). `JS_EvalFunction` takes ownership of what `JS_ReadObject`
    // returns, and answers a failed read (the exception value) with a throw of
    // its own; its result is freed here unless it is the exception marker.
    unsafe {
        let func = qjs::JS_ReadObject(
            c,
            PRELUDE.as_ptr(),
            PRELUDE.len() as _,
            qjs::JS_READ_OBJ_BYTECODE as i32,
        );
        let done = qjs::JS_EvalFunction(c, func);
        if qjs::JS_IsException(done) {
            return Err(Error::Exception);
        }
        qjs::JS_FreeValue(c, done);
    }
    Ok(())
}

impl Engine {
    /// Evaluate the prelude in the top realm as host setup (`Engine::setup`:
    /// outside the page bounds), then drain the microtasks it queued — what
    /// `eval_setup` did with the prelude's source.
    pub fn eval_prelude(&self) -> rquickjs::Result<()> {
        self.setup(|| {
            let out = self.ctx.with(|ctx| eval_prelude(&ctx));
            self.drain_jobs();
            out
        })
    }
}
