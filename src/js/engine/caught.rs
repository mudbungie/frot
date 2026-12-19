//! The text a caught throw is reported as (js.md §10), one function for every
//! evaluation path.

use rquickjs::convert::Coerced;
use rquickjs::{CaughtError, Object, Value};

/// rquickjs's own text — `Error: <message>\n<stack>` for an `Error` — and the
/// same for a DOMException (`bl-7658`): quickjs-ng's DOMException is its own
/// class, not the engine's `Error`. Any other thrown value reads as Firefox
/// 153.0esr's error event says it (`bl-8802`, measured): `uncaught exception:
/// ` and the value as `String()` gives it, or `unknown (can't convert to
/// string)` when that throws. rquickjs's text for those named a heap address
/// (`Object(0x…)`), different every run.
pub(crate) fn caught_text(e: CaughtError<'_>) -> String {
    match &e {
        CaughtError::Value(v) => v
            .as_object()
            .and_then(stacked)
            .unwrap_or_else(|| uncaught(v)),
        _ => e.to_string(),
    }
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
