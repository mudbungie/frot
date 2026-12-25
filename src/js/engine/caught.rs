//! An uncaught exception, as the page and the report see it (js.md §10): one
//! text and one reporting path for every evaluation seam.

use rquickjs::convert::Coerced;
use rquickjs::{Ctx, Exception, Function, Object, Value};

/// HTML "report the exception" for `v`, thrown by page code and caught at
/// the engine seam: a classic script's or a module's top level, a module's
/// rejected evaluation, an inserted script. The realm's prelude dispatches a
/// trusted, cancelable `ErrorEvent` at its window (`__frot_report_exception`,
/// quiet: it counts nothing), so `window.onerror` and `error` listeners hear
/// it as Firefox 153.0esr's do (`bl-f92e`, measured). `Err` carries the text
/// the caller counts it under; `Ok` means nothing is left to count — a
/// handler canceled it, or `v` is the budget's uncatchable interrupt, which
/// no page code may see and the caller already counts as the stop. A realm
/// without the prelude has no listener, so nothing cancels.
pub(crate) fn report<'js>(ctx: &Ctx<'js>, v: Value<'js>) -> Result<(), String> {
    if v.is_uncatchable_error() {
        return Ok(());
    }
    let text = caught_text(&v);
    let reporter = ctx.globals().get::<_, Function>("__frot_report_exception");
    match reporter.and_then(|f| f.call::<_, bool>((v, true))) {
        Ok(false) => Ok(()),
        _ => Err(text),
    }
}

/// rquickjs's own text for an `Error` — `Error: <message>\n<stack>` — and the
/// same for a DOMException (`bl-7658`): quickjs-ng's DOMException is its own
/// class, not the engine's `Error`. Any other thrown value reads as Firefox
/// 153.0esr's error event says it (`bl-8802`, measured): `uncaught exception:
/// ` and the value as `String()` gives it, or `unknown (can't convert to
/// string)` when that throws. rquickjs's text for those named a heap address
/// (`Object(0x…)`), different every run.
pub(crate) fn caught_text(v: &Value<'_>) -> String {
    let o = v.as_object();
    o.and_then(|o| Exception::from_object(o.clone()))
        .map(|e| e.to_string())
        .or_else(|| o.and_then(stacked))
        .unwrap_or_else(|| uncaught(v))
}

/// An object carrying a string `stack` reads as an `Error` does.
fn stacked(o: &Object<'_>) -> Option<String> {
    let stack: String = o.get("stack").ok()?;
    let message: String = o.get("message").unwrap_or_default();
    Some(format!("Error: {message}\n{stack}"))
}

/// `uncaught exception: <String(v)>`. A symbol is `Symbol(<description>)`,
/// as `String()` writes one; anything else is `ToString`, which runs the
/// value's own `toString`. Also what `events.js` reports an exception a
/// listener throws with (`__frot_uncaught`), so the words have one home.
pub(crate) fn uncaught(v: &Value<'_>) -> String {
    let text = match v.as_symbol() {
        Some(s) => s
            .description()
            .and_then(|d| d.get::<Option<String>>())
            .map(|d| format!("Symbol({})", d.unwrap_or_default())),
        None => v.get::<Coerced<String>>().map(|c| c.0),
    };
    let text = text.unwrap_or_else(|_| "unknown (can't convert to string)".into());
    format!("uncaught exception: {text}")
}
