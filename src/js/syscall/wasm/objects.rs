//! The table and global syscalls (js.md §26.6). A type is one letter
//! (`__frot_wasm_signature`'s alphabet); a reference value is a function's
//! handle or an external value's id, or `null`.
//!
//! - `table(letter, initial, maximum, init)` (`maximum` below zero for none)
//!   → a handle or −1; `table_type` → the letter; `table_size`;
//!   `table_get(h, i)` → `[value]`, or `[]` past the end; `table_set` →
//!   whether `i` was in range; `table_grow(h, delta, init)` → the size before
//!   or −1.
//! - `global(letter, mutable, value)` → a handle; `global_type` → the letter
//!   then `1` (mutable) or `0`; `global_get`; `global_set`.

use rquickjs::{Ctx, Function, Object};

use super::{Door, Num};

fn letter(text: &str) -> char {
    text.chars().next().unwrap_or('r')
}

pub(super) fn install<'js>(ctx: &Ctx<'js>, g: &Object<'js>, door: &Door) -> rquickjs::Result<()> {
    bind!(ctx, g, "__frot_wasm_table", {
        let d = door.clone();
        move |ctx: Ctx<'js>, kind: String, initial: u32, maximum: f64, init: Num| {
            let maximum = (maximum >= 0.0).then_some(maximum as u32);
            let made = d.enter(&ctx, |w| w.table_new(letter(&kind), initial, maximum, init));
            made.map_or(-1.0, f64::from)
        }
    });
    bind!(ctx, g, "__frot_wasm_table_type", {
        let d = door.clone();
        move |h: u32| d.wasm.borrow().table_type(h).to_string()
    });
    bind!(ctx, g, "__frot_wasm_table_size", {
        let d = door.clone();
        move |h: u32| d.wasm.borrow().table_size(h) as f64
    });
    bind!(ctx, g, "__frot_wasm_table_get", {
        let d = door.clone();
        move |h: u32, index: u32| -> Vec<Num> {
            d.wasm
                .borrow_mut()
                .table_get(h, index)
                .into_iter()
                .collect()
        }
    });
    bind!(ctx, g, "__frot_wasm_table_set", {
        let d = door.clone();
        move |h: u32, index: u32, value: Num| d.wasm.borrow_mut().table_set(h, index, value)
    });
    bind!(ctx, g, "__frot_wasm_table_grow", {
        let d = door.clone();
        move |ctx: Ctx<'js>, h: u32, delta: u32, init: Num| {
            let before = d.enter(&ctx, |w| w.table_grow(h, delta, init));
            before.map_or(-1.0, |size| size as f64)
        }
    });
    bind!(ctx, g, "__frot_wasm_global", {
        let d = door.clone();
        move |kind: String, mutable: bool, value: Num| {
            d.wasm
                .borrow_mut()
                .global_new(letter(&kind), mutable, value)
        }
    });
    bind!(ctx, g, "__frot_wasm_global_type", {
        let d = door.clone();
        move |h: u32| d.wasm.borrow().global_type(h)
    });
    bind!(ctx, g, "__frot_wasm_global_get", {
        let d = door.clone();
        move |h: u32| d.wasm.borrow_mut().global_get(h)
    });
    bind!(ctx, g, "__frot_wasm_global_set", {
        let d = door.clone();
        move |h: u32, value: Num| d.wasm.borrow_mut().global_set(h, value)
    });
    Ok(())
}
