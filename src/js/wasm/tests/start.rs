//! The start function as an ordinary export (`start.rs`).

use super::super::start::{export, NAME};
use super::*;

#[test]
fn a_start_function_is_returned_not_run() {
    let (mut w, _) = store();
    let m = w.compile(&fixture("start")).unwrap();
    // The page sees the module as written.
    assert_eq!(w.exports(m), [["seen", "function"]]);
    let linked = w.instantiate(m, &[-1.0]).ok().unwrap();
    assert_eq!(linked.exports.len(), 1);
    let seen = linked.exports[0].2;
    assert_eq!(w.call(seen, &[]), Step::Done(vec![n(0.0)]));
    // Called like any export, it stops at its page function.
    let start = linked.start.unwrap();
    assert!(matches!(w.call(start, &[]), Step::Asked { slot: 0, .. }));
    assert_eq!(w.resume(0, &[n(9.0)]), Step::Done(vec![]));
    assert_eq!(w.call(seen, &[]), Step::Done(vec![n(9.0)]));
}

#[test]
fn a_module_with_no_export_section_gains_one() {
    let (mut w, _) = store();
    for (name, exports) in [("startonly", 0), ("longstart", 1)] {
        let m = w.compile(&fixture(name)).unwrap();
        assert_eq!(w.exports(m).len(), exports);
        let linked = w.instantiate(m, &[]).ok().unwrap();
        assert_eq!(w.call(linked.start.unwrap(), &[]), Step::Done(vec![]));
    }
}

#[test]
fn the_private_name_is_only_private_in_a_rewritten_module() {
    let (mut w, _) = store();
    // No start function: the name is the page's own export.
    let m = w.compile(&fixture("named0")).unwrap();
    assert_eq!(w.exports(m), [[NAME, "function"]]);
    let linked = w.instantiate(m, &[]).ok().unwrap();
    assert_eq!((linked.exports.len(), linked.start), (1, None));
    // Both: refused as a duplicate export (the declared difference).
    assert!(w.compile(&fixture("clash")).is_err());
}

#[test]
fn malformed_binaries_are_left_to_the_validator() {
    let head = b"\0asm\x01\0\0\0";
    let with = |tail: &[u8]| [head.as_slice(), tail].concat();
    // No sections; a section id with no size; a size past the end.
    assert_eq!(export(head), None);
    assert_eq!(export(&with(&[8])), None);
    assert_eq!(export(&with(&[8, 5, 0])), None);
    // A size that never ends.
    assert_eq!(export(&with(&[8, 0x80, 0x80, 0x80, 0x80, 0x80, 0])), None);
    // An export section whose count never ends, before a start section.
    let count = [7, 5, 0x80, 0x80, 0x80, 0x80, 0x80, 8, 1, 0];
    assert_eq!(export(&with(&count)), None);
    // Not even a header.
    assert_eq!(export(b""), None);
}
