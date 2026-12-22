//! WebAssembly: the interpreter seam (`docs/design/js.md` §26).
//!
//! One [`Wasm`] per engine holds everything a page's modules own — the `wasmi`
//! store, the compiled modules, and every function, memory, table and global a
//! script has been handed — behind integer handles. Nothing here knows about
//! JavaScript: the syscalls (`js::syscall::wasm`) pass numbers and bytes in and
//! out, and the `WebAssembly` API a page sees is the prelude's. No `wasmi` type
//! escapes this module.
//!
//! Three rules shape it:
//!
//! - **An import is a stop, not a callback** (§26.3). A page function a module
//!   imports is a host function that fails with [`run::Asked`]; `wasmi` pauses
//!   the call and [`Step::Asked`] goes back to the prelude, which runs the page
//!   function and [`resume`](Wasm::resume)s. Rust never calls into the engine.
//! - **One call path** (§26.4). `wasmi` never runs a start function itself:
//!   [`start::export`] turns it into an export the prelude calls like any
//!   other, so every instruction a module executes is metered by
//!   [`Wasm::call`]/[`Wasm::resume`] — fuel slices read against the run's CPU
//!   [`Deadline`].
//! - **One memory cap** (§26.4). [`charge::Charge`] grants a memory or table
//!   only inside the engine's heap cap, and the syscall layer takes what was
//!   granted off the engine heap's own limit.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use wasmi::{CompilationMode, Config, Engine, Extern, ExternRef, Module, Store};

use super::engine::Deadline;

mod charge;
mod fit;
mod link;
mod memory;
mod objects;
mod reflect;
mod run;
mod start;
mod value;
mod view;

pub use link::{Linked, Refusal};
pub use run::Step;
pub use value::Num;
pub use view::View;

/// Fuel one slice of interpretation may burn before the CPU deadline is read
/// again (§26.4). Measured: 2.7 ms of the tightest loop there is (`loop br
/// 0`), release build, on the reference machine — so a module overruns the
/// budget by at most about that.
const FUEL_SLICE: u64 = 1_000_000;

/// A compiled module, and what its binary alone says of it.
#[derive(Clone)]
struct Compiled {
    module: Module,
    /// What it exports, in declared order.
    exports: Vec<start::Exported>,
    /// For each import as `wasmi` lists it, its place in declared order.
    imports: Vec<usize>,
}

/// The engine's one store, shared by the syscall closures of every window.
pub type SharedWasm = Rc<RefCell<Wasm>>;

/// Everything WebAssembly an invocation holds.
pub struct Wasm {
    store: Store<charge::Charge>,
    /// Each compiled module, and what it exports in declared order.
    modules: Vec<Compiled>,
    /// Every wasm object a script holds; a handle is an index here.
    externs: Vec<Extern>,
    /// A wasm object's identity → its handle, so one object is one handle
    /// however many times it is exported (`link::Wasm::intern`).
    ids: HashMap<String, u32>,
    /// The external reference standing for each of the prelude's values, by
    /// the id the prelude gave it (`value::Wasm::reference`).
    outside: HashMap<u32, ExternRef>,
    /// Calls stopped at an import, innermost last.
    paused: Vec<run::Paused>,
    cpu: Deadline,
}

impl Wasm {
    /// A store whose execution is metered against `cpu` and whose memories and
    /// tables are charged to `cap` bytes.
    pub fn new(cpu: Deadline, cap: usize) -> Self {
        let engine = Engine::new(&features());
        let mut store = Store::new(&engine, charge::Charge::new(cap));
        store.limiter(|charge| charge);
        store.set_fuel(FUEL_SLICE).expect("fuel metering is on");
        Wasm {
            store,
            modules: Vec::new(),
            externs: Vec::new(),
            ids: HashMap::new(),
            outside: HashMap::new(),
            paused: Vec::new(),
            cpu,
        }
    }

    /// A store behind the handle the syscall table shares.
    pub fn shared(cpu: Deadline, cap: usize) -> SharedWasm {
        Rc::new(RefCell::new(Self::new(cpu, cap)))
    }

    /// Whether `bytes` are a module this interpreter accepts.
    pub fn validate(&self, bytes: &[u8]) -> bool {
        Module::validate(self.store.engine(), bytes).is_ok()
    }

    /// Compile `bytes`, answering the module's handle or why it is refused.
    /// A start function becomes a private export first ([`start::export`]).
    pub fn compile(&mut self, bytes: &[u8]) -> Result<u32, String> {
        let exported = start::export(bytes);
        let compiled = exported.as_deref().unwrap_or(bytes);
        let module = Module::new(self.store.engine(), compiled).map_err(|e| e.to_string())?;
        let (exports, imports) = (start::exports(bytes), start::imports(bytes));
        let compiled = Compiled {
            module,
            exports,
            imports,
        };
        self.modules.push(compiled);
        Ok(self.modules.len() as u32 - 1)
    }

    /// Bytes of linear memory and table slots granted so far (§26.4).
    pub fn charged(&self) -> usize {
        self.store.data().used()
    }
}

/// The feature list (§26.5), stated rather than inherited: what Firefox 153
/// accepts and `wasmi` implements is on; custom page sizes and wide
/// arithmetic, which Firefox refuses, are off. Exceptions, GC, typed function
/// references and threads are absent from `wasmi` — the declared difference.
/// Functions are validated at compile time and translated on first call, so a
/// bad module is refused where a browser refuses it and a large one costs
/// only what it runs.
fn features() -> Config {
    let mut config = Config::default();
    config
        .consume_fuel(true)
        .compilation_mode(CompilationMode::LazyTranslation)
        .wasm_mutable_global(true)
        .wasm_sign_extension(true)
        .wasm_saturating_float_to_int(true)
        .wasm_multi_value(true)
        .wasm_multi_memory(true)
        .wasm_bulk_memory(true)
        .wasm_reference_types(true)
        .wasm_tail_call(true)
        .wasm_extended_const(true)
        .wasm_memory64(true)
        .wasm_custom_page_sizes(false)
        .wasm_wide_arithmetic(false);
    config
}

#[cfg(test)]
pub(crate) mod tests;
