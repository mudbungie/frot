//! `CSS.supports()` (js.md §21): the prelude's `CSS` object asks
//! [`crate::css::supports`], which answers from Firefox's measured table.

use rquickjs::function::Opt;
use rquickjs::{Ctx, Function};

use super::Host;

pub(super) fn install<'js>(
    ctx: &Ctx<'js>,
    g: &rquickjs::Object<'js>,
    _: &Host,
) -> rquickjs::Result<()> {
    // One argument is a condition; two are a property and a value.
    bind!(
        ctx,
        g,
        "__frot_css_supports",
        |a: String, b: Opt<String>| match b.0 {
            Some(value) => crate::css::supports::declaration(&a, &value),
            None => crate::css::supports::condition(&a),
        }
    );
    Ok(())
}
