//! What `ElementInternals` reads of the tree and writes into the arena (js.md
//! §15.6): a form-associated element's form owner and labels, and the facts
//! the cascade and `ax` read back — form association, custom states,
//! validity and ARIA defaults ([`crate::dom::live::internals`]).

use rquickjs::{Ctx, Function};

use super::Host;
use crate::css::validity;

pub(super) fn install<'js>(
    ctx: &Ctx<'js>,
    g: &rquickjs::Object<'js>,
    h: &Host,
) -> rquickjs::Result<()> {
    let doc = &h.doc;
    bind!(ctx, g, "__frot_form_owner", {
        let d = doc.clone();
        move |id: u32| d.borrow().form_owner(id)
    });
    bind!(ctx, g, "__frot_labels", {
        let d = doc.clone();
        move |id: u32| d.borrow().labels(id)
    });
    bind!(ctx, g, "__frot_set_face", {
        let d = doc.clone();
        move |id: u32| d.borrow_mut().set_internals(id, |i| i.face = true)
    });
    bind!(ctx, g, "__frot_states", {
        let d = doc.clone();
        move |id: u32| {
            d.borrow()
                .internals(id)
                .map(|i| i.states.clone())
                .unwrap_or_default()
        }
    });
    bind!(ctx, g, "__frot_set_states", {
        let d = doc.clone();
        move |id: u32, states: Vec<String>| d.borrow_mut().set_internals(id, |i| i.states = states)
    });
    // Constraint validation (js.md §29): what a script sets, and the one
    // answer `css::validity` gives the cascade and the script surface alike.
    bind!(ctx, g, "__frot_set_validity", {
        let d = doc.clone();
        move |id: u32, flags: u16, message: String| {
            d.borrow_mut()
                .set_internals(id, |i| (i.flags, i.message) = (flags, message))
        }
    });
    bind!(ctx, g, "__frot_validity", {
        let d = doc.clone();
        move |id: u32| validity::flags(&d.borrow(), id)
    });
    bind!(ctx, g, "__frot_will_validate", {
        let d = doc.clone();
        move |id: u32| validity::will_validate(&d.borrow(), id)
    });
    bind!(ctx, g, "__frot_validation_message", {
        let d = doc.clone();
        move |id: u32| validity::validation_message(&d.borrow(), id)
    });
    // The ARIA default `name` (an attribute name) the internals of `id` set.
    bind!(ctx, g, "__frot_aria_default", {
        let d = doc.clone();
        move |id: u32, name: String| d.borrow().aria_default(id, &name).map(str::to_owned)
    });
    bind!(ctx, g, "__frot_set_aria_default", {
        let d = doc.clone();
        move |id: u32, name: String, value: Option<String>| {
            d.borrow_mut().set_internals(id, |i| {
                i.aria.retain(|(k, _)| *k != name);
                i.aria.extend(value.map(|v| (name, v)));
            })
        }
    });
    Ok(())
}
