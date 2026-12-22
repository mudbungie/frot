//! Linear memories a script made or was handed (`js.md` §26.2).

use wasmi::{Extern, Memory, MemoryType};

use super::Wasm;

impl Wasm {
    /// The memory behind handle `h`.
    fn memory(&self, h: u32) -> Memory {
        self.externs[h as usize]
            .into_memory()
            .expect("a memory handle")
    }

    /// A new memory of `initial` pages, growable to `maximum` — or `None`
    /// when the limits are not a memory type or the cap refuses it.
    pub fn memory_new(&mut self, initial: u32, maximum: Option<u32>) -> Option<u32> {
        let mut ty = MemoryType::builder();
        ty.min(initial.into()).max(maximum.map(Into::into));
        let memory = Memory::new(&mut self.store, ty.build().ok()?).ok()?;
        Some(self.intern(Extern::Memory(memory)))
    }

    /// Memory `h`'s size in pages.
    pub fn pages(&self, h: u32) -> u64 {
        self.memory(h).size(&self.store)
    }

    /// Grow memory `h` by `delta` pages, answering its size before — `None`
    /// when its maximum or the cap refuses.
    pub fn grow(&mut self, h: u32, delta: u32) -> Option<u64> {
        self.memory(h).grow(&mut self.store, delta.into()).ok()
    }

    /// Where memory `h`'s bytes are right now, and how many.
    pub(super) fn span(&self, h: u32) -> (*mut u8, usize) {
        let memory = self.memory(h);
        (memory.data_ptr(&self.store), memory.data_size(&self.store))
    }
}
