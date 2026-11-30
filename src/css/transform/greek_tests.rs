//! Greek and Lithuanian casing (`bl-ee1e`), row by row against Chrome 158
//! (`tests/fixtures/fidelity/casing.html`) and the ICU rules it follows.

use super::{greek, lithuanian};

#[test]
fn greek_uppercase_drops_accents_and_keeps_what_the_ear_hears() {
    for (from, to) in [
        ("άέήίόύώ ΐ", "ΑΕΗΪΟΫΩ Ϊ"),
        (
            "Αθηναΐοι ἀρχή ᾠδή ἡ ή καΐκι",
            "ΑΘΗΝΑΪΟΙ ΑΡΧΗ ΩΙΔΗ Η Ή ΚΑΪΚΙ",
        ),
        ("μάιος Ελλάδα", "ΜΑΪΟΣ ΕΛΛΑΔΑ"),
        ("ᾳ ᾼ ῥήτωρ", "ΑΙ ΑΙ ΡΗΤΩΡ"),
        // Combining marks after a letter: accent, breathing, dialytika on a
        // vowel with no precomposed capital, iota subscript.
        (
            "α\u{301}ι η\u{313}x ε\u{308} α\u{345} ι\u{344}",
            "ΑΪ ΗX Ε\u{308} ΑΙ Ϊ",
        ),
        // An accented ή is kept only standing alone: not after a letter (even
        // through an apostrophe), not before one, not with a subscript.
        ("xή ή' ή'x ῄ", "XΗ Ή' Η'X ΗΙ"),
        ("abc 1", "ABC 1"),
    ] {
        assert_eq!(greek::upper(from), to, "{from}");
    }
}

#[test]
fn lithuanian_keeps_the_dot_of_a_soft_dotted_letter() {
    assert_eq!(
        lithuanian::upper("i̇ j̇ į̇ i\u{323}\u{307} a\u{307}"),
        "I J Į I\u{323} A\u{307}"
    );
    assert_eq!(
        lithuanian::lower("ÌÍĨ Į̇ Ij J\u{301} I I\u{300}"),
        "i̇̀i̇́i̇̃ į̇̇ ij j\u{307}\u{301} i i\u{307}\u{300}"
    );
}
