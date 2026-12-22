//! The WebAssembly syscalls (`js.md` §26) — numbers and bytes in, numbers out.
//!
//! Everything a page sees of WebAssembly (`Module`, `Instance`, `Memory`, the
//! errors, the promises, argument coercion) is the prelude's; this table only
//! reaches the engine's one store ([`crate::js::wasm`]). A handle is an index
//! the store minted. Results a script must branch on come back as plain rows
//! rather than exceptions:
//!
//! - `compile` → `[handle]`, or `["", why]`;
//! - `instantiate` → `[["", start]]` then one `[name, kind, handle, index]`
//!   per export (`start` is the start function's handle or `""`), or one row
//!   `["link", why]`, `["range", ""]` or `["trap", code]`;
//! - `call`/`resume` → `[0, …results]`, `[1, depth, slot, …args]` (stopped at
//!   a page function: run it and `resume(depth, [result])`, or `unwind(depth)`
//!   if it threw), `[2, trap code]`, or `[3]` — the CPU budget is spent.

use rquickjs::{ArrayBuffer, BigInt, Ctx, FromJs, Function, IntoJs, Object, TypedArray, Value};

use super::Host;
use crate::js::engine::Realms;
use crate::js::wasm::{Linked, Num, Refusal, SharedWasm, Step, View, Wasm};

/// The one way into the store. Whatever a call did there, the engine is made
/// to agree before any script runs again: a buffer whose memory grew is
/// detached (the invariant `engine::Backing` rests on), and what the store
/// holds is taken off the engine heap's limit (§26.4).
#[derive(Clone)]
struct Door {
    wasm: SharedWasm,
    realms: Realms,
}

impl Door {
    fn enter<T>(&self, ctx: &Ctx<'_>, f: impl FnOnce(&mut Wasm) -> T) -> T {
        let (out, charged) = {
            let mut wasm = self.wasm.borrow_mut();
            let out = f(&mut wasm);
            (out, wasm.charged())
        };
        self.realms.aliases().settle(ctx);
        self.realms.reserve(ctx, charged);
        out
    }
}

type Bytes<'js> = TypedArray<'js, u8>;

/// The view's bytes; a detached view has none.
fn bytes<'a>(view: &'a Bytes<'_>) -> &'a [u8] {
    view.as_bytes().unwrap_or(&[])
}

impl<'js> FromJs<'js> for Num {
    fn from_js(_ctx: &Ctx<'js>, value: Value<'js>) -> rquickjs::Result<Self> {
        Ok(match (value.as_big_int(), value.as_number()) {
            (Some(big), _) => Num::Big(big.clone().to_i64().unwrap_or_default()),
            (None, Some(number)) => Num::Number(number),
            (None, None) => Num::Null,
        })
    }
}

impl<'js> IntoJs<'js> for Num {
    fn into_js(self, ctx: &Ctx<'js>) -> rquickjs::Result<Value<'js>> {
        match self {
            Num::Number(x) => x.into_js(ctx),
            Num::Big(x) => BigInt::from_i64(ctx.clone(), x).map(BigInt::into_value),
            Num::Null => Ok(Value::new_null(ctx.clone())),
        }
    }
}

/// A [`Step`] as the row the prelude reads (module doc).
fn row(step: Step) -> Vec<Num> {
    let n = |x: u32| Num::Number(x.into());
    match step {
        Step::Done(results) => [vec![n(0)], results].concat(),
        Step::Asked { depth, slot, args } => [vec![n(1), n(depth), n(slot)], args].concat(),
        Step::Trap(code) => vec![n(2), n(code.into())],
        Step::Budget => vec![n(3)],
    }
}

/// An instantiation's outcome as rows (module doc).
fn rows(linked: Result<Linked, Refusal>) -> Vec<Vec<String>> {
    match linked {
        Ok(linked) => {
            let start = linked.start.map_or(String::new(), |h| h.to_string());
            let exports = linked.exports.into_iter();
            let exports = exports.map(|(name, kind, h, index)| {
                vec![name, kind.into(), h.to_string(), index.to_string()]
            });
            std::iter::once(vec![String::new(), start])
                .chain(exports)
                .collect()
        }
        Err(Refusal::Link(why)) => vec![vec!["link".into(), why]],
        Err(Refusal::Range) => vec![vec!["range".into(), String::new()]],
        Err(Refusal::Trap(code)) => vec![vec!["trap".into(), code.to_string()]],
    }
}

pub fn install<'js>(ctx: &Ctx<'js>, g: &Object<'js>, h: &Host) -> rquickjs::Result<()> {
    let door = Door {
        wasm: h.wasm.clone(),
        realms: h.realms.clone(),
    };
    bind!(ctx, g, "__frot_wasm_validate", {
        let d = door.clone();
        move |b: Bytes<'js>| d.wasm.borrow().validate(bytes(&b))
    });
    bind!(ctx, g, "__frot_wasm_compile", {
        let d = door.clone();
        move |b: Bytes<'js>| match d.wasm.borrow_mut().compile(bytes(&b)) {
            Ok(module) => vec![module.to_string()],
            Err(why) => vec![String::new(), why],
        }
    });
    bind!(ctx, g, "__frot_wasm_imports", {
        let d = door.clone();
        move |m: u32| d.wasm.borrow().imports(m)
    });
    bind!(ctx, g, "__frot_wasm_exports", {
        let d = door.clone();
        move |m: u32| d.wasm.borrow().exports(m)
    });
    bind!(ctx, g, "__frot_wasm_sections", {
        let d = door.clone();
        move |m: u32, name: String| d.wasm.borrow().sections(m, &name)
    });
    bind!(ctx, g, "__frot_wasm_instantiate", {
        let d = door.clone();
        move |ctx: Ctx<'js>, m: u32, imports: Vec<f64>| {
            rows(d.enter(&ctx, |w| w.instantiate(m, &imports)))
        }
    });
    bind!(ctx, g, "__frot_wasm_signature", {
        let d = door.clone();
        move |f: u32| d.wasm.borrow().signature(f)
    });
    bind!(ctx, g, "__frot_wasm_call", {
        let d = door.clone();
        move |ctx: Ctx<'js>, f: u32, args: Vec<Num>| row(d.enter(&ctx, |w| w.call(f, &args)))
    });
    bind!(ctx, g, "__frot_wasm_resume", {
        let d = door.clone();
        move |ctx: Ctx<'js>, depth: u32, results: Vec<Num>| {
            row(d.enter(&ctx, |w| w.resume(depth, &results)))
        }
    });
    bind!(ctx, g, "__frot_wasm_unwind", {
        let d = door.clone();
        move |depth: u32| d.wasm.borrow_mut().unwind(depth)
    });
    memory(ctx, g, &door)?;
    objects::install(ctx, g, &door)
}

/// The memory syscalls: `memory(initial, maximum)` (`maximum` below zero for
/// none) answers a handle or −1; `grow`, the size before or −1; and
/// `buffer`, the `ArrayBuffer` that is the memory (§26.2).
fn memory<'js>(ctx: &Ctx<'js>, g: &Object<'js>, door: &Door) -> rquickjs::Result<()> {
    bind!(ctx, g, "__frot_wasm_memory", {
        let d = door.clone();
        move |ctx: Ctx<'js>, initial: u32, maximum: f64| {
            let maximum = (maximum >= 0.0).then_some(maximum as u32);
            let made = d.enter(&ctx, |w| w.memory_new(initial, maximum));
            made.map_or(-1.0, f64::from)
        }
    });
    bind!(ctx, g, "__frot_wasm_grow", {
        let d = door.clone();
        move |ctx: Ctx<'js>, h: u32, delta: u32| {
            let before = d.enter(&ctx, |w| w.grow(h, delta));
            // A grow by zero moves nothing and still detaches (Firefox 153).
            if before.is_some() {
                d.realms.aliases().drop_key(&ctx, h);
            }
            before.map_or(-1.0, |pages| pages as f64)
        }
    });
    bind!(ctx, g, "__frot_wasm_buffer", {
        let d = door.clone();
        move |ctx: Ctx<'js>, h: u32| -> rquickjs::Result<ArrayBuffer<'js>> {
            d.realms
                .aliases()
                .buffer(&ctx, h, &|| Box::new(View::of(&d.wasm, h)))
        }
    });
    Ok(())
}

mod objects;

#[cfg(test)]
mod tests;
