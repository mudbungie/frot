//! The text a caught throw is reported as (js.md §10), one function for every
//! evaluation path.

use rquickjs::{CaughtError, Object};

/// rquickjs's own text — `Error: <message>\n<stack>` for an `Error` — and the
/// same for a DOMException (`bl-7658`): quickjs-ng's DOMException is its own
/// class, not the engine's `Error`, so rquickjs would print it as
/// `Object(0x…)`, an address. Anything else thrown keeps rquickjs's text.
pub(crate) fn caught_text(e: CaughtError<'_>) -> String {
    let stacked = match &e {
        CaughtError::Value(v) => v.as_object().and_then(stacked),
        _ => None,
    };
    stacked.unwrap_or_else(|| e.to_string())
}

/// An object carrying a string `stack` reads as an `Error` does.
fn stacked(o: &Object<'_>) -> Option<String> {
    let stack: String = o.get("stack").ok()?;
    let message: String = o.get("message").unwrap_or_default();
    Some(format!("Error: {message}\n{stack}"))
}
