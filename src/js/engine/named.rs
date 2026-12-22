//! Named-properties objects — the engine half of `window.someId`,
//! `document.formName` and `form.controlName` (js.md §25).
//!
//! A named object is an ordinary object with one difference: asked for a
//! property it does not own, it calls its resolver, `resolver.call(object,
//! key)`, and anything but `undefined` is that property's value — which
//! `delete` then refuses to remove. It is a quickjs class with two exotic
//! methods, `get_own_property` and `delete_property`. quickjs asks
//! that method per object as it walks a prototype chain and carries on up the
//! chain on a miss, so a global lookup that finds nothing still ends in its
//! ReferenceError — which rquickjs's own exotic classes lose (they install
//! `get_property`, whose answer quickjs returns as final).
//!
//! All of frot's unsafe code for this lives in this file, and no raw pointer
//! leaves it. The class id belongs to the runtime ([`Named`], held by
//! `Realms`); the method table is an immutable `static`; each object owns one
//! heap cell ([`Slot`]), freed by the class finalizer.

use std::ffi::c_int;
use std::ptr::NonNull;

use rquickjs::function::This;
use rquickjs::{qjs, Ctx, Error, Function, Object, Value};

/// The global the primitive is bound as; the prelude takes it and deletes it.
const GLOBAL: &str = "__frot_named_object";

/// What one named object owns: a reference to its resolver function, and the
/// flags its named properties report.
struct Slot {
    resolver: qjs::JSValue,
    flags: c_int,
}

/// The class's exotic methods: `get_own_property` and `delete_property`,
/// both one question to the resolver, and nothing else. quickjs
/// keeps a pointer to this table for the runtime's life and never writes it.
static EXOTIC: qjs::JSClassExoticMethods = qjs::JSClassExoticMethods {
    get_own_property: Some(get_own_property),
    get_own_property_names: None,
    delete_property: Some(delete_property),
    define_own_property: None,
    has_property: None,
    get_property: None,
    set_property: None,
};

/// The named-properties class of one runtime.
#[derive(Clone, Copy)]
pub struct Named(qjs::JSClassID);

impl Named {
    /// Register the class on `ctx`'s runtime — once per runtime — and bind the
    /// primitive in `ctx`.
    pub(super) fn install(ctx: &Ctx<'_>) -> Self {
        let def = qjs::JSClassDef {
            class_name: c"NamedProperties".as_ptr(),
            finalizer: Some(finalize),
            gc_mark: Some(mark),
            call: None,
            exotic: (&raw const EXOTIC).cast_mut(),
        };
        let mut id = 0;
        // SAFETY: `ctx` is live and its runtime locked (we hold a `Ctx`).
        // `JS_NewClassID` hands out the runtime's next free id; `JS_NewClass`
        // copies `def` and the class name, keeping only the `exotic` pointer,
        // which is to a `static`.
        let failed = unsafe {
            let rt = qjs::JS_GetRuntime(ctx.as_raw().as_ptr());
            qjs::JS_NewClassID(rt, &mut id);
            qjs::JS_NewClass(rt, id, &def)
        };
        let named = (failed == 0)
            .then_some(Named(id))
            .expect("register the named-properties class");
        named.bind(ctx);
        named
    }

    /// Bind `__frot_named_object(proto, resolver, writable)` on `ctx`'s
    /// global: a realm's own copy of the primitive. Engine setup, like the
    /// intrinsics: only a real allocation failure can refuse it.
    pub(super) fn bind<'js>(self, ctx: &Ctx<'js>) {
        let make = move |ctx: Ctx<'js>, proto: Object<'js>, resolver: Function<'js>, w: bool| {
            self.object(&ctx, &proto, resolver, w)
        };
        Function::new(ctx.clone(), make)
            .and_then(|f| f.with_name(GLOBAL))
            .and_then(|f| ctx.globals().set(GLOBAL, f))
            .expect("bind the named-properties primitive");
    }

    /// A new named object with prototype `proto`, answering through
    /// `resolver`; its named properties are configurable, not enumerable, and
    /// writable if `writable`.
    fn object<'js>(
        self,
        ctx: &Ctx<'js>,
        proto: &Object<'js>,
        resolver: Function<'js>,
        writable: bool,
    ) -> rquickjs::Result<Value<'js>> {
        let writable = qjs::JS_PROP_WRITABLE * u32::from(writable);
        let flags = (qjs::JS_PROP_CONFIGURABLE | writable) as c_int;
        let raw = ctx.as_raw().as_ptr();
        // SAFETY: `ctx` is live and locked; `proto` is an object, borrowed for
        // the call; `self.0` is a class of this runtime (`install`). The new
        // value is ours, so the handle owns it.
        let made = unsafe {
            Value::from_raw(
                ctx.clone(),
                qjs::JS_NewObjectProtoClass(raw, proto.as_raw(), self.0),
            )
        };
        if made.is_exception() {
            // The heap cap refused the object; its exception is pending.
            return Err(Error::Exception);
        }
        // SAFETY: the slot takes its own reference to the resolver, released
        // by `finalize`. The slot is Rust's allocation, so nothing has run on
        // the engine's heap since the object was made: no collection can meet
        // the object before its slot is attached.
        let resolver = unsafe { qjs::JS_DupValue(raw, resolver.as_raw()) };
        let slot = Box::into_raw(Box::new(Slot { resolver, flags }));
        unsafe { qjs::JS_SetOpaque(made.as_raw(), slot.cast()) };
        Ok(made)
    }
}

/// The slot of a named object. SAFETY (callers): `obj` is an object of the
/// named class, so its opaque is the `Slot` that `object` attached — quickjs
/// calls the hooks below for no other object.
unsafe fn slot_of(obj: qjs::JSValue) -> *mut Slot {
    let mut class = 0;
    unsafe { qjs::JS_GetAnyOpaque(obj, &mut class) }.cast()
}

/// Ask `obj`'s resolver for `prop`: its answer, or `None` if the resolver
/// threw — a page's throw, the heap cap, or the CPU budget's interrupt — with
/// that exception pending in `ctx`.
///
/// SAFETY: as quickjs calls an exotic method — inside a running call (runtime
/// locked, `ctx` live), `obj` a live object of the named class, kept alive
/// by quickjs for the length of the call. Every value taken here is held by
/// an rquickjs handle, so each reference is released on every path.
unsafe fn resolve<'js>(
    ctx: *mut qjs::JSContext,
    obj: qjs::JSValue,
    prop: qjs::JSAtom,
) -> Option<Value<'js>> {
    let cx = unsafe { Ctx::from_raw(NonNull::new_unchecked(ctx)) };
    let own = |v: qjs::JSValue| unsafe { Value::from_raw(cx.clone(), v) };
    let held = |v: qjs::JSValue| own(unsafe { qjs::JS_DupValue(ctx, v) });
    // The key as a string or symbol. An index key is a new string, which the
    // heap cap can refuse: that failure is `None` like the resolver's own.
    let key = Some(own(unsafe { qjs::JS_AtomToValue(ctx, prop) })).filter(|k| !k.is_exception());
    let resolver = held(unsafe { (*slot_of(obj)).resolver }).into_function();
    let ask =
        |(key, resolver): (Value<'js>, Function<'js>)| resolver.call((This(held(obj)), key)).ok();
    key.zip(resolver).and_then(ask)
}

/// `[[GetOwnProperty]]` for a key the object does not own: 1 with `desc`
/// filled (when quickjs wants one) if the resolver answers, 0 if it answers
/// `undefined`, -1 with the exception pending if it throws.
///
/// SAFETY: [`resolve`]'s; and `desc` is null or points to a descriptor to
/// fill, as quickjs passes it.
unsafe extern "C" fn get_own_property(
    ctx: *mut qjs::JSContext,
    desc: *mut qjs::JSPropertyDescriptor,
    obj: qjs::JSValue,
    prop: qjs::JSAtom,
) -> c_int {
    let Some(value) = (unsafe { resolve(ctx, obj, prop) }) else {
        return -1;
    };
    if let Some(desc) = unsafe { desc.as_mut() }.filter(|_| !value.is_undefined()) {
        desc.flags = unsafe { (*slot_of(obj)).flags };
        desc.getter = qjs::JS_UNDEFINED;
        desc.setter = qjs::JS_UNDEFINED;
        // The descriptor takes a reference of its own.
        desc.value = unsafe { qjs::JS_DupValue(ctx, value.as_raw()) };
    }
    c_int::from(!value.is_undefined())
}

/// `[[Delete]]` for a key the object does not own: a named property cannot
/// be deleted (0, which strict code throws on), anything else is not there
/// (1); -1 with the exception pending if the resolver throws.
///
/// SAFETY: [`resolve`]'s.
unsafe extern "C" fn delete_property(
    ctx: *mut qjs::JSContext,
    obj: qjs::JSValue,
    prop: qjs::JSAtom,
) -> c_int {
    unsafe { resolve(ctx, obj, prop) }.map_or(-1, |value| c_int::from(value.is_undefined()))
}

/// The class finalizer: free the slot and release its resolver.
/// SAFETY: quickjs calls this once, as it frees an object of the class.
unsafe extern "C" fn finalize(rt: *mut qjs::JSRuntime, obj: qjs::JSValue) {
    let slot = unsafe { Box::from_raw(slot_of(obj)) };
    unsafe { qjs::JS_FreeValueRT(rt, slot.resolver) };
}

/// The class GC mark: the resolver is the one value the object holds outside
/// its properties (and it closes over the realm, so the cycle is real).
/// SAFETY: quickjs calls this during a collection, on a live object of the
/// class.
unsafe extern "C" fn mark(rt: *mut qjs::JSRuntime, obj: qjs::JSValue, mark: qjs::JS_MarkFunc) {
    unsafe { qjs::JS_MarkValue(rt, (*slot_of(obj)).resolver, mark) };
}

#[cfg(test)]
#[path = "named_tests.rs"]
mod tests;
