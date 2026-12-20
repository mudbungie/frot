//! A shown popover whose `popover` attribute changes state is hidden
//! (`bl-3cd1`), `HTMLElement.popover` reflects it (`bl-52e4`), and only an
//! auto or hint popover gives focus back (`bl-7f29`): `popattr/probe.js` run over `popattr/page.html` in frot,
//! against Firefox 153.0esr's answers to the same probe
//! (`popattr/firefox153.json`, the identity.md §3.19 rig, 2026-12-18).

use super::firefox_misses;

/// Keys frot answers differently, declared residuals, with what frot
/// answers: a focused element a hidden popover takes out of view loses focus
/// on a later task in Firefox (`blur:q>- focusout:q>-`, the focus fixup);
/// frot never blurs it (`bl-0567`).
const DECLARED: [(&str, &str); 3] = [
    (
        "manualHide",
        "beforetoggle:p:open>closed | active=q open=false attr=manual | later: toggle:p:open>closed",
    ),
    (
        "manualToHint",
        "beforetoggle:p:open>closed | active=q open=false attr=hint | later: toggle:p:open>closed",
    ),
    (
        "manualThenAuto",
        "beforetoggle:p:open>closed beforetoggle:p:closed>open! beforetoggle:p:open>closed \
         | active=q open=false attr=auto | later: toggle:p:open>closed",
    ),
];

#[test]
fn a_popover_attribute_change_hides_and_gives_focus_back_as_firefox_153_does() {
    let wrong = firefox_misses(
        include_str!("popattr/page.html"),
        include_str!("popattr/probe.js"),
        include_str!("popattr/firefox153.json"),
        &DECLARED,
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
