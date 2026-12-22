//! Whether what a page passed fits the import it is for, said as Firefox 153
//! says it (`LinkError`; js.md §26.6). The prelude has already matched kinds.

use wasmi::{AsContext, Extern, ImportType};

/// Why `given` does not fit `wanted`, or `None` when it does — or when it
/// misfits in a way not measured here, which `wasmi` then refuses in its
/// own words.
pub(super) fn misfit(store: impl AsContext, wanted: &ImportType, given: &Extern) -> Option<String> {
    let store = store.as_context();
    let ty = wanted.ty();
    match given {
        Extern::Func(func) => {
            let (have, at) = (func.ty(store), (wanted.module(), wanted.name()));
            let wrong = ty.func().filter(|want| **want != have);
            wrong.map(|_| format!("imported function '{}.{}' signature mismatch", at.0, at.1))
        }
        Extern::Global(global) => {
            let have = global.ty(store);
            let mutability = ty
                .global()
                .filter(|want| want.mutability() != have.mutability());
            let content = ty.global().filter(|want| want.content() != have.content());
            let wrong = mutability.map(|_| "mutability").or(content.map(|_| "type"));
            wrong.map(|what| format!("imported global {what} mismatch"))
        }
        Extern::Memory(memory) => {
            let have = (memory.size(store), memory.ty(store).maximum());
            let want = ty.memory().map(|want| (want.minimum(), want.maximum()));
            want.and_then(|want| limits("Memory", have, want))
        }
        Extern::Table(table) => {
            let have = (table.size(store), table.ty(store).maximum());
            let want = ty.table().map(|want| (want.minimum(), want.maximum()));
            want.and_then(|want| limits("Table", have, want))
        }
    }
}

type Limits = (u64, Option<u64>);

/// Why a memory or table of size and maximum `have` does not fit the limits
/// `want`: too small, or free to grow past the maximum the module declares.
fn limits(kind: &str, have: Limits, want: Limits) -> Option<String> {
    let unbounded = want.1.filter(|most| have.1.is_none_or(|max| max > *most));
    let small = (have.0 < want.0).then_some("size");
    let wrong = small.or(unbounded.map(|_| "maximum size"));
    wrong.map(|what| format!("imported {kind} with incompatible {what}"))
}
