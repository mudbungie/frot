//! Instantiation: imports in, export handles out (`js.md` §26.1 steps 2–3).

use wasmi::errors::{ErrorKind, InstantiationError};
use wasmi::{Error, Extern, Instance, TrapCode};

use super::{fit, reflect, start, Wasm};

/// Why a module did not instantiate, as the JavaScript API tells them apart.
#[derive(Debug, PartialEq)]
pub enum Refusal {
    /// An import does not fit: `LinkError`.
    Link(String),
    /// A memory or table would pass the memory cap: `RangeError`.
    Range,
    /// A data or element segment is out of bounds: `RuntimeError`.
    Trap(u8),
}

/// An instance's exports — `(name, kind, handle, index)`, the index the
/// export's own in its kind's index space — and its start function.
pub struct Linked {
    pub exports: Vec<(String, &'static str, u32, u32)>,
    pub start: Option<u32>,
}

impl Wasm {
    /// The handle of a wasm object: the one it already has, or a new one. A
    /// `wasmi` handle has no equality, so its debug rendering — the store and
    /// the index it names — is the identity.
    pub(super) fn intern(&mut self, object: Extern) -> u32 {
        let next = self.externs.len() as u32;
        let handle = *self.ids.entry(format!("{object:?}")).or_insert(next);
        if handle == next {
            self.externs.push(object);
        }
        handle
    }

    /// Instantiate module `m`. `imports` has one number per import, in the
    /// order the module declares them:
    /// a handle (zero or more) for a wasm object the page passed, or `-(slot +
    /// 1)` for a page function, which becomes a stop at `slot` (§26.3).
    pub fn instantiate(&mut self, m: u32, imports: &[f64]) -> Result<Linked, Refusal> {
        let compiled = self.modules[m as usize].clone();
        let (module, declared) = (compiled.module, compiled.exports);
        let mut given = Vec::new();
        for (wanted, place) in module.imports().zip(&compiled.imports) {
            let import = imports[*place];
            let object = match wanted.ty().func() {
                Some(ty) if import < 0.0 => {
                    Extern::Func(self.asker((-import - 1.0) as u32, ty.clone()))
                }
                _ => self.externs[import as usize],
            };
            given.push(object);
        }
        // The first misfit in the order the module declares its imports.
        let fits = module.imports().zip(&given).zip(&compiled.imports);
        let misfits = fits.filter_map(|((wanted, object), place)| {
            Some((place, fit::misfit(&self.store, &wanted, object)?))
        });
        if let Some((_, why)) = misfits.min_by_key(|(place, _)| **place) {
            return Err(Refusal::Link(why));
        }
        let instance = Instance::new(&mut self.store, &module, &given).map_err(refusal)?;
        let handle = |wasm: &mut Self, name: &str| {
            let object = instance.get_export(&wasm.store, name)?;
            let kind = reflect::kind(&object.ty(&wasm.store));
            Some((kind, wasm.intern(object)))
        };
        // A page's own export of the private name means no rewrite happened:
        // a rewritten module with one would not have compiled (`start`).
        let start = match declared.iter().any(|(n, _)| n == start::NAME) {
            true => None,
            false => handle(self, start::NAME).map(|(_, h)| h),
        };
        let exports = declared.into_iter().map(|(name, index)| {
            let (kind, h) = handle(self, &name).expect("a declared export");
            (name, kind, h, index)
        });
        let linked = Linked {
            exports: exports.collect(),
            start,
        };
        Ok(linked)
    }
}

/// Sort an instantiation failure into the error a page sees.
fn refusal(error: Error) -> Refusal {
    use InstantiationError as Why;
    if let Some(code) = error.as_trap_code() {
        return Refusal::Trap(u8::from(code));
    }
    match error.kind() {
        ErrorKind::Instantiation(
            Why::FailedToInstantiateMemory(_) | Why::FailedToInstantiateTable(_),
        ) => Refusal::Range,
        // `wasmi` checks an active element segment before writing it, where
        // a data segment simply traps; to a page both are the same trap.
        ErrorKind::Instantiation(Why::ElementSegmentDoesNotFit { .. }) => {
            Refusal::Trap(TrapCode::TableOutOfBounds as u8)
        }
        _ => Refusal::Link(error.to_string()),
    }
}
