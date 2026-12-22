//! Tables and globals a script made or was handed (js.md §26.6).

use wasmi::{Global, Mutability, Table, TableType, Val};

use super::value::{letter, unletter};
use super::{Num, Wasm};

impl Wasm {
    fn table(&self, h: u32) -> Table {
        self.externs[h as usize]
            .into_table()
            .expect("a table handle")
    }

    fn global(&self, h: u32) -> Global {
        self.externs[h as usize]
            .into_global()
            .expect("a global handle")
    }

    /// A new table of `initial` slots of the reference type `kind` names,
    /// each `init` — or `None` when the cap refuses it.
    pub fn table_new(
        &mut self,
        kind: char,
        initial: u32,
        maximum: Option<u32>,
        init: Num,
    ) -> Option<u32> {
        let element = unletter(kind);
        let init = self.reference(element, init);
        let ty = TableType::new(init.ty(), initial, maximum);
        let table = Table::new(&mut self.store, ty, init).ok()?;
        Some(self.intern(wasmi::Extern::Table(table)))
    }

    /// The letter of table `h`'s element type.
    pub fn table_type(&self, h: u32) -> char {
        letter(self.table(h).ty(&self.store).element().into())
    }

    pub fn table_size(&self, h: u32) -> u64 {
        self.table(h).size(&self.store)
    }

    /// Slot `index` of table `h` — `None` past its end.
    pub fn table_get(&mut self, h: u32, index: u32) -> Option<Num> {
        let found = self.table(h).get(&self.store, index.into())?;
        Some(self.num(&Val::from(found)))
    }

    /// Write slot `index` of table `h`; `false` past its end.
    pub fn table_set(&mut self, h: u32, index: u32, value: Num) -> bool {
        let table = self.table(h);
        let value = self.reference(table.ty(&self.store).element().into(), value);
        table.set(&mut self.store, index.into(), value).is_ok()
    }

    /// Grow table `h` by `delta` slots of `init`, answering its size before —
    /// `None` when its maximum or the cap refuses.
    pub fn table_grow(&mut self, h: u32, delta: u32, init: Num) -> Option<u64> {
        let table = self.table(h);
        let init = self.reference(table.ty(&self.store).element().into(), init);
        table.grow(&mut self.store, delta.into(), init).ok()
    }

    /// A new global of the type `kind` names, holding `value`.
    pub fn global_new(&mut self, kind: char, mutable: bool, value: Num) -> u32 {
        let value = self.val(unletter(kind), value);
        let mutability = match mutable {
            true => Mutability::Var,
            false => Mutability::Const,
        };
        let global = Global::new(&mut self.store, value, mutability);
        self.intern(wasmi::Extern::Global(global))
    }

    /// Global `h`'s type: its letter, then `1` if it is mutable, else `0`.
    pub fn global_type(&self, h: u32) -> String {
        let ty = self.global(h).ty(&self.store);
        format!(
            "{}{}",
            letter(ty.content()),
            u8::from(ty.mutability().is_mut())
        )
    }

    pub fn global_get(&mut self, h: u32) -> Num {
        let value = self.global(h).get(&self.store);
        self.num(&value)
    }

    /// Write global `h`, which the caller has checked is mutable.
    pub fn global_set(&mut self, h: u32, value: Num) {
        let global = self.global(h);
        let value = self.val(global.ty(&self.store).content(), value);
        global
            .set(&mut self.store, value)
            .expect("a mutable global");
    }
}
