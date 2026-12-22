//! What a module declares: its imports, exports and custom sections.

use wasmi::{ExternType, ValType};

use super::Wasm;

/// One letter per value type (the alphabet of [`Wasm::signature`]).
pub(super) fn letter(ty: ValType) -> char {
    match ty {
        ValType::I32 => 'i',
        ValType::I64 => 'I',
        ValType::F32 => 'f',
        ValType::F64 => 'd',
        ValType::V128 => 'v',
        ValType::FuncRef => 'F',
        ValType::ExternRef => 'r',
    }
}

/// The JavaScript API's name for an import or export kind.
pub(super) fn kind(ty: &ExternType) -> &'static str {
    match ty {
        ExternType::Func(_) => "function",
        ExternType::Table(_) => "table",
        ExternType::Memory(_) => "memory",
        ExternType::Global(_) => "global",
    }
}

impl Wasm {
    /// Module `m`'s imports, in order: `[module, name, kind]`.
    pub fn imports(&self, m: u32) -> Vec<Vec<String>> {
        let (module, _) = &self.modules[m as usize];
        module
            .imports()
            .map(|i| vec![i.module().into(), i.name().into(), kind(i.ty()).into()])
            .collect()
    }

    /// Module `m`'s exports, in order: `[name, kind]`.
    pub fn exports(&self, m: u32) -> Vec<Vec<String>> {
        let (module, names) = &self.modules[m as usize];
        let kind = |name: &String| kind(&module.get_export(name).expect("a declared export"));
        names
            .iter()
            .map(|n| vec![n.clone(), kind(n).into()])
            .collect()
    }

    /// The contents of module `m`'s custom sections called `name`.
    pub fn sections(&self, m: u32, name: &str) -> Vec<Vec<u8>> {
        let (module, _) = &self.modules[m as usize];
        module
            .custom_sections()
            .filter(|s| s.name() == name)
            .map(|s| s.data().to_vec())
            .collect()
    }
}
