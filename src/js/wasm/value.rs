//! Values crossing between a page and a module.

use wasmi::{ExternRef, Nullable, Ref, Val, ValType};

use super::Wasm;

/// A value as the prelude passes it: a JavaScript Number, a BigInt for an
/// `i64`, or `null`. The prelude has already coerced it for the type it fills
/// (`ToInt32`, `fround`, `BigInt.asIntN`), so a conversion here never fails.
///
/// A reference is a number too, because Rust holds no JavaScript value
/// (js.md §26.3): a `funcref` is the function's handle, an `externref` the id
/// the prelude gave the value, and either is `null` for a null reference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    Number(f64),
    Big(i64),
    Null,
}

impl Num {
    fn number(self) -> f64 {
        match self {
            Num::Number(x) => x,
            Num::Big(x) => x as f64,
            Num::Null => 0.0,
        }
    }

    fn big(self) -> i64 {
        match self {
            Num::Big(x) => x,
            other => other.number() as i64,
        }
    }
}

/// The letter for each value type — the alphabet of a signature
/// ([`Wasm::signature`]) and of a global's or table's type.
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

/// The type a letter names; the prelude sends no other letters.
pub(super) fn unletter(letter: char) -> ValType {
    match letter {
        'i' => ValType::I32,
        'I' => ValType::I64,
        'f' => ValType::F32,
        'd' => ValType::F64,
        'F' => ValType::FuncRef,
        _ => ValType::ExternRef,
    }
}

impl Wasm {
    /// `n` as a wasm value of type `ty`.
    pub(super) fn val(&mut self, ty: ValType, n: Num) -> Val {
        match ty {
            ValType::I32 => Val::I32(n.big() as i32),
            ValType::I64 => Val::I64(n.big()),
            ValType::F32 => Val::F32((n.number() as f32).into()),
            ValType::FuncRef | ValType::ExternRef => self.reference(ty, n).into(),
            // `f64` — and `v128`, which no module frot accepts can declare.
            _ => Val::F64(n.number().into()),
        }
    }

    /// `n` as a reference of type `ty`: a function by its handle, or the
    /// external reference standing for the prelude's value `n`.
    pub(super) fn reference(&mut self, ty: ValType, n: Num) -> Ref {
        let Num::Number(n) = n else {
            return match ty {
                ValType::FuncRef => Ref::Func(Nullable::Null),
                _ => Ref::Extern(Nullable::Null),
            };
        };
        if ty == ValType::FuncRef {
            return Ref::Func(Nullable::Val(self.func(n as u32)));
        }
        // One store entry per value, however often it crosses.
        let (id, store) = (n as u32, &mut self.store);
        let outside = self
            .outside
            .entry(id)
            .or_insert_with(|| ExternRef::new(store, id));
        Ref::Extern(Nullable::Val(*outside))
    }

    /// A wasm value as the prelude reads it.
    pub(super) fn num(&mut self, val: &Val) -> Num {
        match val {
            Val::I32(x) => Num::Number(f64::from(*x)),
            Val::I64(x) => Num::Big(*x),
            Val::F32(x) => Num::Number(f64::from(f32::from(*x))),
            Val::F64(x) => Num::Number(f64::from(*x)),
            Val::FuncRef(Nullable::Val(func)) => {
                Num::Number(self.intern(wasmi::Extern::Func(*func)).into())
            }
            Val::ExternRef(Nullable::Val(outside)) => {
                let id: &u32 = outside.data(&self.store).downcast_ref().expect("an id");
                Num::Number(f64::from(*id))
            }
            // A null reference — and `v128`, which cannot occur (above).
            _ => Num::Null,
        }
    }

    /// `args[i]` for each of `types`, a missing one read as zero.
    pub(super) fn vals(&mut self, types: &[ValType], args: &[Num]) -> Vec<Val> {
        let zero = Num::Number(0.0);
        let padded = args.iter().chain(std::iter::repeat(&zero));
        let typed = types.iter().zip(padded);
        typed.map(|(ty, arg)| self.val(*ty, *arg)).collect()
    }

    /// Each of `vals` as the prelude reads it.
    pub(super) fn nums(&mut self, vals: &[Val]) -> Vec<Num> {
        vals.iter().map(|val| self.num(val)).collect()
    }
}
