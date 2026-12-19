//! A dialog's `show()`/`showModal()`/`close()` and a popover's `autofocus` move
//! focus as `focus()` does, firing `blur`/`focusout` then `focus`/`focusin`
//! (bl-5913). Each step's log is what Firefox 153.0esr's capture listeners
//! heard over the same page (identity.md §3.19 rig): `type:target>relatedTarget`.

use super::sess;

const PAGE: &str = "<body><input id=a><dialog id=d><input id=i></dialog>\
    <dialog id=e><p>none</p></dialog><div id=p popover><input id=q autofocus></div></body>";

const LOG: &str = "var log = [], out = []; \
    function n(x) { return x ? (x.id || x.localName) : 'null'; } \
    ['blur', 'focusout', 'focus', 'focusin'].forEach(function (t) { \
      document.addEventListener(t, function (ev) { \
        log.push(t + ':' + n(ev.target) + '>' + n(ev.relatedTarget)); }, true); }); \
    function step(f) { log = []; f(); out.push(log.join(' ') + ' [' + n(document.activeElement) + ']'); } \
    var a = document.getElementById('a'), d = document.getElementById('d'), \
      e = document.getElementById('e'), p = document.getElementById('p');";

fn steps(script: &str) -> String {
    sess(PAGE)
        .eval(&format!("{LOG} {script}; out.join('\\n')"))
        .unwrap()
}

#[test]
fn a_dialog_moves_focus_in_and_back_with_the_events_firefox_fires() {
    assert_eq!(
        steps(
            "step(function () { a.focus(); }); step(function () { d.showModal(); }); \
             step(function () { d.close(); }); step(function () { d.show(); }); \
             step(function () { d.close(); }); step(function () { a.blur(); }); \
             step(function () { d.showModal(); })"
        ),
        "focus:a>null focusin:a>null [a]\n\
         blur:a>i focusout:a>i focus:i>a focusin:i>a [i]\n\
         blur:i>a focusout:i>a focus:a>i focusin:a>i [a]\n\
         blur:a>i focusout:a>i focus:i>a focusin:i>a [i]\n\
         blur:i>a focusout:i>a focus:a>i focusin:a>i [a]\n\
         blur:a>null focusout:a>null [body]\n\
         focus:i>null focusin:i>null [i]"
    );
}

#[test]
fn a_dialog_with_nothing_focusable_and_a_popover_take_focus_with_events() {
    assert_eq!(
        steps(
            "step(function () { a.focus(); }); step(function () { e.showModal(); }); \
             step(function () { e.close(); }); step(function () { p.showPopover(); })"
        ),
        "focus:a>null focusin:a>null [a]\n\
         blur:a>e focusout:a>e focus:e>a focusin:e>a [e]\n\
         blur:e>a focusout:e>a focus:a>e focusin:a>e [a]\n\
         blur:a>q focusout:a>q focus:q>a focusin:q>a [q]"
    );
}

#[test]
fn closing_a_dialog_whose_return_target_cannot_take_focus_blurs_with_events() {
    // frot's rule (Firefox keeps focus where it is: bl-e5fa): the focused
    // element loses focus to nothing, and hears it.
    assert_eq!(
        steps(
            "step(function () { a.focus(); }); step(function () { d.show(); }); \
             step(function () { a.disabled = true; d.close(); })"
        ),
        "focus:a>null focusin:a>null [a]\n\
         blur:a>i focusout:a>i focus:i>a focusin:i>a [i]\n\
         blur:i>null focusout:i>null [body]"
    );
}
