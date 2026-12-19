//! A dialog's `show()`/`showModal()`/`close()` and a popover's `autofocus` move
//! focus as `focus()` does, firing `blur`/`focusout` then `focus`/`focusin`
//! (bl-5913). Each step's log is what Firefox 153.0esr's capture listeners
//! heard over the same page (identity.md §3.19 rig): `type:target>relatedTarget`.

use super::sess;

const PAGE: &str = "<body><input id=a><input id=b><dialog id=d><input id=i></dialog>\
    <dialog id=e><p>none</p></dialog><div id=p popover><input id=q autofocus></div>\
    <div id=r popover><input id=s></div></body>";

const LOG: &str = "var log = [], out = []; \
    function n(x) { return x ? (x.id || x.localName) : 'null'; } \
    ['blur', 'focusout', 'focus', 'focusin'].forEach(function (t) { \
      document.addEventListener(t, function (ev) { \
        log.push(t + ':' + n(ev.target) + '>' + n(ev.relatedTarget)); }, true); }); \
    function step(f) { log = []; f(); out.push(log.join(' ') + ' [' + n(document.activeElement) + ']'); } \
    var a = document.getElementById('a'), b = document.getElementById('b'), \
      d = document.getElementById('d'), e = document.getElementById('e'), \
      p = document.getElementById('p'), r = document.getElementById('r'), \
      q = document.getElementById('q'), s = document.getElementById('s');";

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
fn hiding_a_popover_gives_focus_back_to_where_it_was_before_it_showed() {
    // With or without `autofocus`: the return target is what was focused when
    // the popover showed, and only focus still inside the popover goes back.
    assert_eq!(
        steps(
            "step(function () { a.focus(); }); step(function () { p.showPopover(); }); \
             step(function () { p.hidePopover(); }); step(function () { r.showPopover(); }); \
             step(function () { s.focus(); }); step(function () { r.togglePopover(); }); \
             step(function () { p.showPopover(); }); step(function () { b.focus(); }); \
             step(function () { p.hidePopover(); })"
        ),
        "focus:a>null focusin:a>null [a]\n\
         blur:a>q focusout:a>q focus:q>a focusin:q>a [q]\n\
         blur:q>a focusout:q>a focus:a>q focusin:a>q [a]\n\
         \x20[a]\n\
         blur:a>s focusout:a>s focus:s>a focusin:s>a [s]\n\
         blur:s>a focusout:s>a focus:a>s focusin:a>s [a]\n\
         blur:a>q focusout:a>q focus:q>a focusin:q>a [q]\n\
         blur:q>b focusout:q>b focus:b>q focusin:b>q [b]\n\
         \x20[b]"
    );
}

#[test]
fn with_no_return_target_closing_or_hiding_leaves_focus_where_it_is() {
    // Opened with nothing focused, or with a return target that can no longer
    // take focus: Firefox moves nothing and fires nothing, even though the
    // focused element is now hidden — and hiding it again is a no-op.
    assert_eq!(
        steps(
            "step(function () { d.showModal(); }); step(function () { d.close(); }); \
             step(function () { a.focus(); }); step(function () { d.show(); }); \
             step(function () { a.disabled = true; d.close(); }); \
             step(function () { a.disabled = false; a.focus(); }); \
             step(function () { p.showPopover(); }); \
             step(function () { a.disabled = true; p.hidePopover(); }); \
             step(function () { a.disabled = false; p.hidePopover(); }); \
             step(function () { a.blur(); q.blur(); }); \
             step(function () { p.showPopover(); }); step(function () { p.hidePopover(); })"
        ),
        "focus:i>null focusin:i>null [i]\n\
         \x20[i]\n\
         blur:i>a focusout:i>a focus:a>i focusin:a>i [a]\n\
         blur:a>i focusout:a>i focus:i>a focusin:i>a [i]\n\
         \x20[i]\n\
         blur:i>a focusout:i>a focus:a>i focusin:a>i [a]\n\
         blur:a>q focusout:a>q focus:q>a focusin:q>a [q]\n\
         \x20[q]\n\
         \x20[q]\n\
         blur:q>null focusout:q>null [body]\n\
         focus:q>null focusin:q>null [q]\n\
         \x20[q]"
    );
}
