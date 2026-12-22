//! Numbers crossing between a page and a module.

use wasmi::{Val, ValType};

/// A value as the prelude passes it: a JavaScript Number, or a BigInt for an
/// `i64`. The prelude has already coerced it for the parameter it fills
/// (`ToInt32`, `fround`, `BigInt.asIntN`), so a conversion here never fails.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    Number(f64),
    Big(i64),
}

impl Num {
    fn number(self) -> f64 {
        match self {
            Num::Number(x) => x,
            Num::Big(x) => x as f64,
        }
    }

    fn big(self) -> i64 {
        match self {
            Num::Number(x) => x as i64,
            Num::Big(x) => x,
        }
    }

    /// This number as a `ty`; a reference or vector type takes its default
    /// (null, zero) — reference values arrive with tables (§26.9 stage 2).
    pub(super) fn typed(self, ty: ValType) -> Val {
        match ty {
            ValType::I32 => Val::I32(self.big() as i32),
            ValType::I64 => Val::I64(self.big()),
            ValType::F32 => Val::F32((self.number() as f32).into()),
            ValType::F64 => Val::F64(self.number().into()),
            _ => Val::default_for_ty(ty),
        }
    }
}

impl From<&Val> for Num {
    fn from(val: &Val) -> Self {
        match val {
            Val::I32(x) => Num::Number(f64::from(*x)),
            Val::I64(x) => Num::Big(*x),
            Val::F32(x) => Num::Number(f64::from(f32::from(*x))),
            Val::F64(x) => Num::Number(f64::from(*x)),
            _ => Num::Number(f64::NAN),
        }
    }
}

/// `args[i]` for each of `types`, a missing one read as zero.
pub(super) fn typed_all(types: &[ValType], args: &[Num]) -> Vec<Val> {
    let zero = Num::Number(0.0);
    let padded = args.iter().chain(std::iter::repeat(&zero));
    types.iter().zip(padded).map(|(t, a)| a.typed(*t)).collect()
}
