//! Running a module: one call path, metered, pausable (`js.md` §26.3, §26.4).

use wasmi::errors::HostError;
use wasmi::{Error, Func, ResumableCall, ResumableCallHostTrap, Val, ValType};

use super::value::typed_all;
use super::{Num, Wasm, FUEL_SLICE};

/// What a call came to.
#[derive(Debug, PartialEq)]
pub enum Step {
    /// It returned these results.
    Done(Vec<Num>),
    /// It stopped at the page function in import `slot`, called with `args`;
    /// answer with [`Wasm::resume`] at `depth`.
    Asked {
        depth: u32,
        slot: u32,
        args: Vec<Num>,
    },
    /// It trapped, with `wasmi`'s trap code (255: not a trap `wasmi` names).
    Trap(u8),
    /// The run's CPU budget is spent (§5).
    Budget,
}

/// The failure every imported page function is: which one, and its arguments.
#[derive(Debug)]
pub(super) struct Asked {
    pub(super) slot: u32,
    pub(super) args: Vec<Num>,
}

impl std::fmt::Display for Asked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "page function {}", self.slot)
    }
}

impl HostError for Asked {}

/// A call stopped at an import.
pub(super) enum Paused {
    /// Inside a module: the interpreter's paused state, and how many results
    /// the call will write.
    Inside(ResumableCallHostTrap, usize),
    /// The page called the import itself (a module may export what it
    /// imports): nothing is running, and the answer is the call's result once
    /// it has been through these types.
    Itself(Vec<ValType>),
}

impl Wasm {
    /// The host function that stands for the page function in `slot`.
    pub(super) fn asker(&mut self, slot: u32, ty: wasmi::FuncType) -> Func {
        Func::new(&mut self.store, ty, move |_caller, args, _results| {
            let args = args.iter().map(Num::from).collect();
            Err(Error::host(Asked { slot, args }))
        })
    }

    /// The function behind handle `f`.
    fn func(&self, f: u32) -> Func {
        self.externs[f as usize]
            .into_func()
            .expect("a function handle")
    }

    /// A function's parameter and result types, one letter each around a
    /// colon — `i` i32, `I` i64, `f` f32, `d` f64, `F` funcref, `r` externref,
    /// `v` v128 — for the prelude to coerce by.
    pub fn signature(&self, f: u32) -> String {
        let ty = self.func(f).ty(&self.store);
        let letters = |types: &[wasmi::ValType]| -> String {
            types.iter().map(|t| super::reflect::letter(*t)).collect()
        };
        format!("{}:{}", letters(ty.params()), letters(ty.results()))
    }

    /// Call function `f`.
    pub fn call(&mut self, f: u32, args: &[Num]) -> Step {
        let func = self.func(f);
        let ty = func.ty(&self.store);
        let ins = typed_all(ty.params(), args);
        let mut outs = vec![Val::I32(0); ty.results().len()];
        let state = func.call_resumable(&mut self.store, &ins, &mut outs);
        // An import called directly is not a pause inside `wasmi`: it is the
        // import's failure, handed straight back.
        let itself = state.as_ref().err().and_then(Error::downcast_ref::<Asked>);
        if let Some(asked) = itself {
            let (slot, args) = (asked.slot, asked.args.clone());
            return self.ask(slot, args, Paused::Itself(ty.results().to_vec()));
        }
        self.step(state, outs)
    }

    /// Answer the call stopped at `depth` with what its page function
    /// returned. Calls stopped above it were abandoned (their page function
    /// threw) and are dropped.
    pub fn resume(&mut self, depth: u32, results: &[Num]) -> Step {
        self.paused.truncate(depth as usize + 1);
        match self.paused.pop().expect("a paused call") {
            Paused::Inside(call, outs) => {
                let ty = call.host_func().ty(&self.store);
                let ins = typed_all(ty.results(), results);
                let mut outs = vec![Val::I32(0); outs];
                let state = call.resume(&mut self.store, &ins, &mut outs);
                self.step(state, outs)
            }
            Paused::Itself(types) => {
                Step::Done(typed_all(&types, results).iter().map(Num::from).collect())
            }
        }
    }

    /// Drop the call stopped at `depth` and every call above it: its page
    /// function threw instead of returning.
    pub fn unwind(&mut self, depth: u32) {
        self.paused.truncate(depth as usize);
    }

    /// Record a call stopped at page function `slot`.
    fn ask(&mut self, slot: u32, args: Vec<Num>, paused: Paused) -> Step {
        self.paused.push(paused);
        let depth = self.paused.len() as u32 - 1;
        Step::Asked { depth, slot, args }
    }

    /// Drive a call until it finishes, traps, stops at an import, or the
    /// budget ends. Out of fuel is not an outcome: it is where the deadline
    /// is read. Fuel is the store's, not the call's, so a thousand short calls
    /// reach that reading as surely as one long one.
    fn step(&mut self, mut state: Result<ResumableCall, Error>, mut outs: Vec<Val>) -> Step {
        loop {
            match state {
                Ok(ResumableCall::Finished) => {
                    return Step::Done(outs.iter().map(Num::from).collect());
                }
                Ok(ResumableCall::HostTrap(call)) => {
                    let asked: &Asked = call.host_error().downcast_ref().expect("an import");
                    let (slot, args) = (asked.slot, asked.args.clone());
                    return self.ask(slot, args, Paused::Inside(call, outs.len()));
                }
                Ok(ResumableCall::OutOfFuel(call)) => {
                    if self.cpu.expired() {
                        return Step::Budget;
                    }
                    let fuel = FUEL_SLICE.max(call.required_fuel());
                    self.store.set_fuel(fuel).expect("fuel metering is on");
                    state = call.resume(&mut self.store, &mut outs);
                }
                Err(error) => {
                    let code = error.as_trap_code().map_or(u8::MAX, u8::from);
                    return Step::Trap(code);
                }
            }
        }
    }
}
