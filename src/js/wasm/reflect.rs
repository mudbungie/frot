//! What a module declares: its imports, exports and custom sections.

use wasmi::{ExternType, FuncType, ValType};

use super::value::letter;

use super::Wasm;

/// A function type as [`Wasm::signature`] writes it.
pub(super) fn signature(ty: &FuncType) -> String {
    let letters = |types: &[ValType]| -> String { types.iter().map(|t| letter(*t)).collect() };
    format!("{}:{}", letters(ty.params()), letters(ty.results()))
}

/// What the prelude must know of an import's type to link it: a function's
/// signature, a global's letter and mutability (`1` or `0`), else nothing.
fn detail(ty: &ExternType) -> String {
    match ty {
        ExternType::Func(ty) => signature(ty),
        ExternType::Global(ty) => {
            format!(
                "{}{}",
                letter(ty.content()),
                u8::from(ty.mutability().is_mut())
            )
        }
        _ => String::new(),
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
    /// Module `m`'s imports, in order: `[module, name, kind, type]`.
    pub fn imports(&self, m: u32) -> Vec<Vec<String>> {
        let compiled = &self.modules[m as usize];
        let mut rows = vec![Vec::new(); compiled.imports.len()];
        for (import, place) in compiled.module.imports().zip(&compiled.imports) {
            let (module, name) = (import.module().into(), import.name().into());
            rows[*place] = vec![module, name, kind(import.ty()).into(), detail(import.ty())];
        }
        rows
    }

    /// Module `m`'s exports, in order: `[name, kind]`.
    pub fn exports(&self, m: u32) -> Vec<Vec<String>> {
        let (module, exports) = (
            &self.modules[m as usize].module,
            &self.modules[m as usize].exports,
        );
        let kind = |name: &str| kind(&module.get_export(name).expect("a declared export"));
        let row = |(name, _): &(String, u32)| vec![name.clone(), kind(name).into()];
        exports.iter().map(row).collect()
    }

    /// The contents of module `m`'s custom sections called `name`.
    pub fn sections(&self, m: u32, name: &str) -> Vec<Vec<u8>> {
        let module = &self.modules[m as usize].module;
        module
            .custom_sections()
            .filter(|s| s.name() == name)
            .map(|s| s.data().to_vec())
            .collect()
    }
}
