//! The engine heap's cap, shared with what lives outside the heap.

use std::cell::Cell;
use std::rc::Rc;

use rquickjs::{qjs, Ctx};

/// The cap ([`JS_MEM_LIMIT`](crate::js::engine::JS_MEM_LIMIT) in shipping) and
/// how much of it is spent outside the engine heap. Cloning shares the count.
#[derive(Clone)]
pub(super) struct Heap {
    cap: usize,
    reserved: Rc<Cell<usize>>,
}

impl Heap {
    pub(super) fn new(cap: usize) -> Self {
        Heap {
            cap,
            reserved: Rc::default(),
        }
    }

    /// What the engine heap itself may hold: the cap less what is reserved —
    /// and never 0, which quickjs reads as "unlimited".
    fn limit(&self) -> usize {
        self.cap.saturating_sub(self.reserved.get()).max(1)
    }

    /// Run `f` with the heap limit lifted, restoring it after.
    pub(super) fn uncapped<T>(&self, ctx: &Ctx<'_>, f: impl FnOnce() -> T) -> T {
        // SAFETY: the runtime is locked (we are inside a call on `ctx`), and a
        // memory limit is plain runtime state; 0 is quickjs's "unlimited".
        let rt = unsafe { qjs::JS_GetRuntime(ctx.as_raw().as_ptr()) };
        unsafe { qjs::JS_SetMemoryLimit(rt, 0) };
        let out = f();
        unsafe { qjs::JS_SetMemoryLimit(rt, self.limit() as _) };
        out
    }

    /// Charge `bytes` held outside the engine heap — WebAssembly's memories
    /// and tables (js.md §26.4) — to the cap: the heap's own limit becomes the
    /// cap less `bytes`, so the two never sum past it.
    pub(super) fn reserve(&self, ctx: &Ctx<'_>, bytes: usize) {
        self.reserved.set(bytes);
        self.uncapped(ctx, || ());
    }
}
