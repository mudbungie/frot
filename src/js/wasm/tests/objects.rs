//! Tables, globals, reference values, and how an import is matched to what a
//! page passes for it — on a module assembled here, byte by byte.

use super::*;

/// A module importing one of each kind, declared in the reverse of the order
/// `wasmi` lists them in: a mutable `i32` global `g`, a memory `m` of 1 to 2
/// pages, a `funcref` table `t` of at least 128 slots, an `externref` table
/// `u` of at most 2, and a function `f` taking and answering nothing.
fn wants_all() -> Vec<u8> {
    let imports: [&[u8]; 5] = [
        &[1, b'e', 1, b'g', 3, 0x7f, 1],
        &[1, b'e', 1, b'm', 2, 1, 1, 2],
        &[1, b'e', 1, b't', 1, 0x70, 0, 0x80, 1],
        &[1, b'e', 1, b'u', 1, 0x6f, 1, 0, 2],
        &[1, b'e', 1, b'f', 0, 0],
    ];
    let body = [&[5][..], &imports.concat()].concat();
    let mut wasm = b"\0asm\x01\0\0\0\x01\x04\x01\x60\0\0\x02".to_vec();
    wasm.push(body.len() as u8);
    wasm.extend(body);
    wasm
}

/// What fits each import of [`wants_all`], in declared order.
fn all(w: &mut Wasm) -> [f64; 5] {
    let g = w.global_new('i', true, n(5.0));
    let m = w.memory_new(1, Some(2)).unwrap();
    let t = w.table_new('F', 128, None, Num::Null).unwrap();
    let u = w.table_new('r', 0, Some(2), Num::Null).unwrap();
    [g.into(), m.into(), t.into(), u.into(), -1.0]
}

#[test]
fn imports_are_listed_and_taken_in_declared_order() {
    let (mut w, _) = store();
    let m = w.compile(&wants_all()).unwrap();
    let rows: Vec<String> = w.imports(m).iter().map(|row| row[1..].join(" ")).collect();
    assert_eq!(
        rows,
        [
            "g global i1",
            "m memory ",
            "t table ",
            "u table ",
            "f function :"
        ]
    );
    let given = all(&mut w);
    assert!(w.instantiate(m, &given).is_ok());
}

#[test]
fn a_misfit_import_is_refused_in_firefoxs_words() {
    let (mut w, _) = store();
    let m = w.compile(&wants_all()).unwrap();
    let fits = all(&mut w);
    let cases: [(usize, u32, &str); 7] = {
        let constant = w.global_new('i', false, n(5.0));
        let float = w.global_new('f', true, n(5.0));
        let unbounded = w.memory_new(1, None).unwrap();
        let roomy = w.memory_new(1, Some(3)).unwrap();
        let short = w.table_new('F', 1, None, Num::Null).unwrap();
        let open = w.table_new('r', 0, None, Num::Null).unwrap();
        let none = w.memory_new(0, Some(2)).unwrap();
        [
            (0, constant, "imported global mutability mismatch"),
            (0, float, "imported global type mismatch"),
            (
                1,
                unbounded,
                "imported Memory with incompatible maximum size",
            ),
            (1, roomy, "imported Memory with incompatible maximum size"),
            (1, none, "imported Memory with incompatible size"),
            (2, short, "imported Table with incompatible size"),
            (3, open, "imported Table with incompatible maximum size"),
        ]
    };
    for (at, with, why) in cases {
        let mut given = fits;
        given[at] = with.into();
        assert_eq!(
            w.instantiate(m, &given).err(),
            Some(Refusal::Link(why.into()))
        );
    }
    // Two misfits: the one declared first is the one named.
    let (mut both, float) = (fits, w.global_new('f', true, n(1.0)));
    (both[0], both[1]) = (float.into(), fits[2]);
    let first = w.instantiate(m, &both).err();
    assert_eq!(
        first,
        Some(Refusal::Link("imported global type mismatch".into()))
    );
    // A table of the other element type: not measured, so the interpreter's words.
    let mut wrong = fits;
    wrong[2] = w.table_new('r', 128, None, Num::Null).unwrap().into();
    assert!(matches!(w.instantiate(m, &wrong), Err(Refusal::Link(why)) if why.contains("table")));
}

#[test]
fn a_table_holds_references_and_grows_to_its_maximum() {
    let (mut w, l, _) = calc();
    let add = export(&l, "add");
    let t = w.table_new('F', 2, Some(3), Num::Null).unwrap();
    assert_eq!((w.table_type(t), w.table_size(t)), ('F', 2));
    assert_eq!(w.table_get(t, 0), Some(Num::Null));
    assert_eq!(w.table_get(t, 2), None);
    assert!(w.table_set(t, 0, n(add.into())));
    // The function read back is the one stored: one handle.
    assert_eq!(w.table_get(t, 0), Some(n(add.into())));
    assert!(!w.table_set(t, 2, Num::Null));
    assert_eq!(w.table_grow(t, 1, n(add.into())), Some(2));
    assert_eq!(w.table_get(t, 2), Some(n(add.into())));
    assert_eq!(w.table_grow(t, 1, Num::Null), None);
    // An external value crosses as the id the prelude gave it, each time.
    let r = w.table_new('r', 2, None, n(7.0)).unwrap();
    assert_eq!(w.table_type(r), 'r');
    assert!(w.table_set(r, 1, n(7.0)));
    assert_eq!(
        (w.table_get(r, 0), w.table_get(r, 1)),
        (Some(n(7.0)), Some(n(7.0)))
    );
    // A table is charged to the cap as a memory is.
    assert_eq!(w.table_new('F', 9_000_000, None, Num::Null), None);
}

#[test]
fn a_global_holds_a_value_of_its_type() {
    let (mut w, _) = store();
    let cases = [
        ('i', n(5.9), n(5.0), "i1"),
        ('I', Num::Big(9), Num::Big(9), "I1"),
        ('I', n(3.0), Num::Big(3), "I1"),
        ('f', n(1.5), n(1.5), "f1"),
        ('d', Num::Big(2), n(2.0), "d1"),
        ('d', Num::Null, n(0.0), "d1"),
        ('F', Num::Null, Num::Null, "F1"),
        ('r', Num::Null, Num::Null, "r1"),
        ('r', n(3.0), n(3.0), "r1"),
    ];
    for (kind, put, got, ty) in cases {
        let g = w.global_new(kind, true, put);
        assert_eq!(
            (w.global_get(g), w.global_type(g).as_str()),
            (got, ty),
            "{kind}"
        );
    }
    let g = w.global_new('i', true, n(1.0));
    w.global_set(g, n(2.0));
    assert_eq!(w.global_get(g), n(2.0));
    let fixed = w.global_new('i', false, n(1.0));
    assert_eq!(w.global_type(fixed), "i0");
}
