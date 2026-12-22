//! `ArrayBuffer`s over memory the engine does not own (`js.md` §26.2).
//!
//! A WebAssembly memory's `buffer` must *be* the module's linear memory: a
//! page keeps typed-array views of it and the module reads what they wrote.
//! quickjs can build an `ArrayBuffer` over foreign bytes; this is the one
//! place frot does, and the place that takes such a buffer away again.
//!
//! rquickjs's own safe constructor for this (`ArrayBuffer::from_source`) is
//! not used: quickjs calls a buffer's free function when the buffer is
//! detached *and again* when it is collected, and that constructor's free
//! function drops its owner both times. So these buffers have no free
//! function. What keeps their bytes alive is this registry instead: every
//! buffer that is not detached is listed here with its [`Backing`], and the
//! list is emptied only by detaching ([`Aliases::settle`], [`Aliases::drop_key`])
//! or when the engine itself goes ([`Aliases::clear`]), after which no script
//! runs.
//!
//! One thing else can take a buffer's bytes: `ArrayBuffer.prototype.transfer`
//! and its two siblings, which in quickjs hand the same pointer to a new
//! buffer — or `realloc` it — and neither is survivable for bytes quickjs does
//! not own. [`Aliases::guard`] closes that in every realm before any other
//! script can run there: a listed buffer refuses to be transferred, which is
//! also what a browser's WebAssembly memory does.

use std::cell::RefCell;
use std::rc::Rc;

use rquickjs::function::{Rest, This};
use rquickjs::{qjs, ArrayBuffer, Ctx, Exception, Function, Object, Persistent, Value};

/// Bytes an [`Aliases`] buffer may sit on.
///
/// # Safety
///
/// While the implementor is alive and [`live`](Backing::live) answers `true`,
/// [`span`](Backing::span) must be the base and length of bytes that are
/// valid for reads and writes and that no Rust reference observes while a
/// script runs. `span` must not change over the implementor's life.
pub unsafe trait Backing {
    /// Base pointer and length in bytes.
    fn span(&self) -> (*mut u8, usize);
    /// Whether the bytes are still where and what [`span`](Backing::span) says.
    fn live(&self) -> bool;
}

struct Alias {
    key: u32,
    buffer: Persistent<ArrayBuffer<'static>>,
    backing: Box<dyn Backing>,
}

#[derive(Default)]
struct Lists {
    list: RefCell<Vec<Alias>>,
    /// The transferring methods [`Aliases::guard`] replaced, three per realm.
    reals: RefCell<Vec<Persistent<Function<'static>>>>,
}

/// The engine's foreign-backed buffers, one per key at most. Cloning shares
/// the list.
#[derive(Clone, Default)]
pub struct Aliases(Rc<Lists>);

/// The methods that move a buffer's bytes to a new buffer.
const TRANSFERS: [&str; 3] = ["transfer", "transferToFixedLength", "transferToImmutable"];

impl Aliases {
    /// Make every buffer listed here untransferable in `ctx`'s realm: each
    /// of its `ArrayBuffer`'s transferring methods is replaced by a native
    /// function that refuses a listed buffer and otherwise calls the method
    /// it replaced — which no script can reach any more. Called once per
    /// realm, at its birth; nothing here runs script, so no budget stop can
    /// leave a realm half guarded.
    pub(super) fn guard<'js>(&self, ctx: &Ctx<'js>) {
        let proto = ctx.globals().get::<_, Object>("ArrayBuffer");
        let proto: Object = proto
            .and_then(|c| c.get("prototype"))
            .expect("an intrinsic");
        for name in TRANSFERS {
            let real: Function = proto.get(name).expect("an intrinsic");
            let real = Persistent::save(ctx, real);
            let at = self.0.reals.borrow().len();
            self.0.reals.borrow_mut().push(real);
            let list = self.clone();
            let guarded = move |ctx: Ctx<'js>, this: This<Value<'js>>, args: Rest<Value<'js>>| {
                if list.holds(&ctx, &this.0) {
                    let refusal = "cannot transfer WebAssembly/asm.js ArrayBuffer";
                    return Err(Exception::throw_type(&ctx, refusal));
                }
                let real = list.0.reals.borrow()[at].clone().restore(&ctx);
                real.expect("one runtime").call::<_, Value>((this, args))
            };
            let guarded = Function::new(ctx.clone(), guarded).and_then(|f| f.with_name(name));
            let room = "a realm at birth has room";
            proto.set(name, guarded.expect(room)).expect(room);
        }
    }

    /// Whether `value` is a buffer listed here.
    fn holds<'js>(&self, ctx: &Ctx<'js>, value: &Value<'js>) -> bool {
        let same = |alias: &Alias| {
            let buffer = alias.buffer.clone().restore(ctx).expect("one runtime");
            buffer.as_value() == value
        };
        self.0.list.borrow().iter().any(same)
    }

    /// The buffer for `key`: the one already made, or a new one over
    /// `backing()`. One object per key until it is detached, which is what
    /// `memory.buffer === memory.buffer` needs.
    pub fn buffer<'js>(
        &self,
        ctx: &Ctx<'js>,
        key: u32,
        backing: &dyn Fn() -> Box<dyn Backing>,
    ) -> rquickjs::Result<ArrayBuffer<'js>> {
        if let Some(alias) = self.0.list.borrow().iter().find(|a| a.key == key) {
            return alias.buffer.clone().restore(ctx);
        }
        let backing = backing();
        let (base, len) = backing.span();
        // SAFETY: `ctx` is live and locked (we are inside a call on it). The
        // bytes are valid by `Backing`'s contract for as long as the alias is
        // listed, and it is unlisted only by detaching the buffer or at
        // engine teardown. No free function: the registry, not quickjs, owns
        // the backing. A failed allocation answers the exception value, which
        // `from_raw` owns and `from_value` then refuses.
        let made = unsafe {
            let opaque = std::ptr::null_mut();
            let raw =
                qjs::JS_NewArrayBuffer(ctx.as_raw().as_ptr(), base, len as _, None, opaque, false);
            Value::from_raw(ctx.clone(), raw)
        };
        let buffer = ArrayBuffer::from_value(made).ok_or(rquickjs::Error::Exception)?;
        self.0.list.borrow_mut().push(Alias {
            key,
            buffer: Persistent::save(ctx, buffer.clone()),
            backing,
        });
        Ok(buffer)
    }

    /// Detach every buffer whose backing has moved or resized. Called on every
    /// path from the interpreter back to a script, before the script can run.
    pub fn settle(&self, ctx: &Ctx<'_>) {
        self.detach(ctx, |alias| !alias.backing.live());
    }

    /// Detach the buffer for `key`, if one is listed.
    pub fn drop_key(&self, ctx: &Ctx<'_>, key: u32) {
        self.detach(ctx, |alias| alias.key == key);
    }

    fn detach(&self, ctx: &Ctx<'_>, gone: impl Fn(&Alias) -> bool) {
        self.0.list.borrow_mut().retain(|alias| {
            let gone = gone(alias);
            if gone {
                let mut buffer = alias.buffer.clone().restore(ctx).expect("one runtime");
                buffer.detach();
            }
            !gone
        });
    }

    /// Forget every buffer (engine teardown, before the runtime is freed).
    pub(in crate::js::engine) fn clear(&self) {
        self.0.list.borrow_mut().clear();
        self.0.reals.borrow_mut().clear();
    }
}

#[cfg(test)]
mod tests;
