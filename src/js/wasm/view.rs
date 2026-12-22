//! A linear memory as the bytes of a JavaScript `ArrayBuffer` (`js.md` §26.2).

use super::SharedWasm;
use crate::js::engine::Backing;

/// Memory `handle` of `store`, as it was when the view was taken.
pub struct View {
    store: SharedWasm,
    handle: u32,
    span: (*mut u8, usize),
}

impl View {
    pub fn of(store: &SharedWasm, handle: u32) -> Self {
        let span = store.borrow().span(handle);
        View {
            store: store.clone(),
            handle,
            span,
        }
    }
}

// SAFETY: `span` is the base and length `wasmi` reports for a linear memory
// of the store this view keeps alive, so the bytes are allocated, initialised
// and writable for as long as the memory has not grown — growing is the only
// thing that moves or resizes a `wasmi` memory, and `live` answers `false`
// from that moment on. Nothing in frot holds a Rust reference to those bytes
// while a page script runs: the interpreter is finished or paused (`run`)
// whenever control is back in the engine.
unsafe impl Backing for View {
    fn span(&self) -> (*mut u8, usize) {
        self.span
    }

    fn live(&self) -> bool {
        self.store.borrow().span(self.handle) == self.span
    }
}
