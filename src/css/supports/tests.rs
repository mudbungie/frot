//! Every answer below was read off Firefox 153.0esr (the identity.md §3.19
//! rig) unless marked as a declared residual (js.md §21); the full probe is
//! `js/tests/cssns/`.

use super::{condition, declaration};

fn all(f: fn(&str) -> bool, cases: &[&str], want: bool) {
    for c in cases {
        assert_eq!(f(c), want, "{c:?}");
    }
}

#[test]
fn declarations_answer_from_the_measured_table() {
    let yes = [
        ("display", "grid"),
        ("DISPLAY", "GRID"),
        ("display", " grid "),
        ("display", "block flow"),
        ("color", "RebeccaPurple"),
        ("color", "canvastext"),
        ("color", "revert-rule"),
        ("font-family", "Arial"),
        ("anchor-name", "--a"),
        ("width", "calc(1px + 2%)"),
        ("width", "1px/*c*/"),
        ("--foo", ""),
        ("--x", "anything {} [ ] ( )"),
    ];
    for (p, v) in yes {
        assert!(declaration(p, v), "{p}: {v}");
    }
    let no = [
        (" display", "grid"),
        ("display", "bogus"),
        ("display", "--a"),
        ("display", ""),
        ("display", "/**/"),
        ("position", "-webkit-sticky"),
        ("font-family", "default"),
        ("text-wrap", "pretty"),
        ("bogus", "1"),
        ("@color", "red"),
        ("width", "1px !important"),
        ("width", "1px;"),
        ("width", "(1px"),
        ("width", "1px)"),
        ("width", "(1px]"),
        ("width", "{1px}"),
        ("--", "1"),
        ("-", "1"),
        ("--x", "a;b"),
        ("--x", ")"),
    ];
    for (p, v) in no {
        assert!(!declaration(p, v), "{p}: {v}");
    }
    assert!(declaration("--x", "{"));
    // Declared residual: a non-keyword value is only checked for form, so
    // these are true where Firefox answers false.
    for (p, v) in [
        ("display", "5"),
        ("width", "a[b]"),
        ("width", "f(a;b!)"),
        ("width", "'a;!'"),
    ] {
        assert!(declaration(p, v), "{p}: {v}");
    }
}

#[test]
fn conditions_follow_the_grammar() {
    all(
        condition,
        &[
            "(display: grid)",
            "display: grid",
            "(display:grid)and (gap: 1px)",
            "(display: grid) or (bogus: 1)",
            "(bogus) or (display: grid)",
            "not (bogus: 1)",
            "NOT (bogus)",
            "not func(x)",
            "((display: grid) or (x: y)) and (gap: 1px)",
            "((display: grid)",
            "(--x:)",
            "(--x: 1 !important)",
            "(width: 1px ! IMPORTANT)",
            "(display: grid) /* ) */",
            "(display: grid) /* unclosed",
            "(content: ')')",
            "(width: calc((1px)))",
            "font-tech(color-COLRv1)",
            "font-format( woff2 )",
            "selector(:has(> img))",
        ][..],
        true,
    );
    all(
        condition,
        &[
            "",
            "/* unclosed",
            "bogus",
            "(bogus)",
            "not(display: grid)",
            "not not (display: grid)",
            "(display: grid) and (bogus: 1)",
            "(display: grid) and not (bogus: 1)",
            "(a: b) or (c: d) and (e: f)",
            "(display: grid) and",
            "(display: grid) (gap: 1px)",
            "(display:grid)or(gap:1px)",
            "(display: grid;)",
            "(display: grid))",
            "(x important)",
            "(--x)",
            "(: grid)",
            "func(x)",
            "font-format(\"woff2\")",
            "font-tech()",
            "selector (a)",
        ][..],
        false,
    );
}

#[test]
fn selector_takes_one_selector_of_known_pseudos() {
    let yes = [
        "a b > c",
        "a ~ b + c",
        ".a.b#c",
        "#-a",
        "[data-x=\"a.b:c\"]",
        ":HOVER",
        "::before",
        ":before",
        "a::before",
        "::part(x)",
        "::-webkit-scrollbar",
        ":is(:not(.a), b)",
        ":state(x)",
    ];
    let no = [
        "",
        "a, b",
        "> a",
        "a >",
        "::before a",
        ":bogus",
        "::bogus",
        ":is(:bogus)",
        ":is( )",
        ":nth-col(1)",
        "#1a",
        ".1a",
        "a|b",
    ];
    for s in yes {
        assert!(condition(&format!("selector({s})")), "{s}");
    }
    for s in no {
        assert!(!condition(&format!("selector({s})")), "{s}");
    }
    // Declared residuals: a functional pseudo's argument is frot's parser's
    // to judge, and it reads no namespace prefix.
    assert!(condition("selector(:nth-child(bogus))"));
    assert!(condition("(width: 1px important)"));
    assert!(!condition("selector(*|a)"));
}
