//! The subfetch syscalls (js.md §6) — the host ops behind `fetch`,
//! `XMLHttpRequest`, and external `<script src>`. `__frot_subfetch(url)` is the
//! GET; `__frot_subpost(url, body, contentType)` is the page script's own POST
//! (`challenge.md` §2/§3), the only request with a body frot can issue. Method
//! policy is the prelude's — it is the one place a verb is named, and every
//! method but GET and POST is rejected there and never reaches the wire.
//!
//! Each returns a plain object the prelude shapes into a
//! `Response`/XHR: a success carries `ok`/`status`/`url`/`body`/`text`/`headers`
//! — `body` the wire bytes (a `Uint8Array`, bl-2932), `text` them decoded as
//! `XMLHttpRequest.responseText` reads them (the `Content-Type` charset, else
//! UTF-8; `Response.text()` decodes `body` as UTF-8 in the prelude); a
//! refusal or transport failure carries only `error` (a string), which the
//! prelude turns into a rejected promise / XHR error — counted through the §10
//! unified failure channel like any other unhandled error.

use rquickjs::{Array, Ctx, Function, Object, String as JsString, TypedArray, Value};

use super::Host;
use crate::fetch::{decode_declared, header_value};
use crate::js::subfetch::{Outcome, Timing};

/// Bind one named host function, keeping the `?` paths on the call line so line
/// coverage sees the executed `set` (the core table's `bind!` shape).
macro_rules! bind {
    ($ctx:expr, $g:expr, $name:literal, $f:expr) => {
        $g.set($name, Function::new($ctx.clone(), $f)?.with_name($name)?)?
    };
}

/// Register `__frot_subfetch` on the realm, capturing a clone of the shared
/// once-then-frozen cache (§6).
pub fn install<'js>(ctx: &Ctx<'js>, g: &Object<'js>, host: &Host) -> rquickjs::Result<()> {
    bind!(ctx, g, "__frot_subfetch", {
        let sf = host.subfetch.clone();
        move |ctx: Ctx<'js>, url: String| -> rquickjs::Result<Object<'js>> {
            let outcome = sf.borrow_mut().get(&url, crate::fetch::Intent::FetchXhr);
            outcome_obj(&ctx, outcome)
        }
    });
    bind!(ctx, g, "__frot_subpost", {
        let sf = host.subfetch.clone();
        move |ctx: Ctx<'js>,
              url: String,
              body: String,
              ctype: String|
              -> rquickjs::Result<Object<'js>> {
            let outcome = sf.borrow_mut().post(&url, &body, &ctype);
            outcome_obj(&ctx, outcome)
        }
    });
    // The real resource-timing measurements (`bl-e707`, js.md §8): one
    // `[name, startMs, durationMs, initiator, status, contentType]` per request
    // that truly hit the network, which
    // `performance.getEntriesByType('resource')` shapes into entries. Only real
    // measured requests — no fabricated navigation/DNS/TLS numbers (js.md §6).
    bind!(ctx, g, "__frot_resource_timings", {
        let sf = host.subfetch.clone();
        move |ctx: Ctx<'js>| -> rquickjs::Result<Array<'js>> {
            timings_array(&ctx, sf.borrow().timings())
        }
    });
    Ok(())
}

/// Shape the recorded measurements into an array of `[name, start, duration,
/// initiator, status, contentType]` rows the `performance` prelude reads (§8).
/// One uniform fallible pass, the header-array shape above.
fn timings_array<'js>(ctx: &Ctx<'js>, timings: Vec<Timing>) -> rquickjs::Result<Array<'js>> {
    let arr = Array::new(ctx.clone())?;
    for (i, t) in timings.into_iter().enumerate() {
        let e = Array::new(ctx.clone())?;
        e.set(0, t.name)?;
        e.set(1, t.start_ms)?;
        e.set(2, t.dur_ms)?;
        e.set(3, t.initiator)?;
        e.set(4, t.status)?;
        e.set(5, t.content_type)?;
        arr.set(i, e)?;
    }
    Ok(arr)
}

/// Shape an [`Outcome`] into the prelude's result object. A failure sets only
/// `error`; a success sets the response fields and a `[[name, value], …]`
/// headers array.
///
/// The success fields are built first and written in one uniform pass. That
/// keeps the two kinds of step honest and separate: converting a Rust value
/// into a JS one either allocates (a string, the headers array) and is spelled
/// fallibly, or cannot fail at all (a bool, an integer) and is spelled
/// infallibly — rather than every field riding a `?` that, for the immediates,
/// can never fire. Writing the fields *is* uniformly fallible, so it is one
/// loop with one failure path instead of five interleaved ones.
fn outcome_obj<'js>(ctx: &Ctx<'js>, outcome: Outcome) -> rquickjs::Result<Object<'js>> {
    let obj = Object::new(ctx.clone())?;
    match outcome {
        Outcome::Failed(reason) => obj.set("error", reason)?,
        Outcome::Got(f) => {
            let ctype = header_value(&f.headers, "content-type");
            let text = decode_declared(&f.bytes, ctype.as_deref());
            let headers = Array::new(ctx.clone())?;
            for (i, (name, value)) in f.headers.into_iter().enumerate() {
                let pair = Array::new(ctx.clone())?;
                pair.set(0, name)?;
                pair.set(1, value)?;
                headers.set(i, pair)?;
            }
            let fields = [
                ("ok", Value::new_bool(ctx.clone(), f.ok)),
                ("status", Value::new_int(ctx.clone(), f.status.into())),
                ("url", js_string(ctx, &f.url)?),
                ("body", TypedArray::new(ctx.clone(), f.bytes)?.into_value()),
                ("text", js_string(ctx, &text)?),
                ("headers", headers.into_value()),
            ];
            for (name, value) in fields {
                obj.set(name, value)?;
            }
        }
    }
    Ok(obj)
}

/// A JS string value. Allocating, hence fallible — unlike the immediates above.
fn js_string<'js>(ctx: &Ctx<'js>, s: &str) -> rquickjs::Result<Value<'js>> {
    Ok(JsString::from_str(ctx.clone(), s)?.into_value())
}

#[cfg(test)]
mod tests;
