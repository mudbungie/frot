//! `selector()`: one complex selector — no list, no dangling combinator —
//! that frot's selector parser reads, a pseudo-element only in its last
//! compound, every `#id`/`.class` a real identifier, and every pseudo-class
//! and pseudo-element one Firefox accepts (the table's `@selector` line, at
//! any depth: `:is(:bogus)` is refused). Arguments of a functional pseudo are
//! checked only by frot's parser and for emptiness — `:nth-child(bogus)`
//! passes (js.md §21).

use super::decl::{is_ident, listed};
use crate::css::escape::Quoting;
use crate::css::selparse::{ident, parse_selector, split_top};

pub(super) fn check(text: &str) -> bool {
    let t = text.trim();
    let b: Vec<char> = t.chars().collect();
    let dangling = |c: Option<&char>| c.is_some_and(|c| ">+~".contains(*c));
    let last_only = |s: crate::css::selector::Selector| {
        s.parts
            .iter()
            .rev()
            .skip(1)
            .all(|(_, c)| c.pseudo.is_none())
    };
    split_top(t, ',').len() == 1
        && !dangling(b.first())
        && !dangling(b.last())
        && parse_selector(t).is_some_and(last_only)
        && names(&b)
}

/// Every pseudo name and every `#`/`.` name in `b` (strings skipped).
fn names(b: &[char]) -> bool {
    let mut quoting = Quoting::default();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            c if quoting.feed(c) => i += 1,
            ':' => {
                let double = b.get(i + 1) == Some(&':');
                let (name, n) = ident(b, i + 1 + usize::from(double));
                let func = b.get(n) == Some(&'(');
                let key = format!(
                    "{}{name}{}",
                    &"::"[..1 + usize::from(double)],
                    &"("[..usize::from(func)]
                );
                let empty = func && b[n + 1..].iter().find(|c| !c.is_whitespace()) == Some(&')');
                if empty || !listed("@selector", &key) {
                    return false;
                }
                i = n;
            }
            '#' | '.' => {
                let (name, n) = ident(b, i + 1);
                if !is_ident(&name) {
                    return false;
                }
                i = n;
            }
            _ => i += 1,
        }
    }
    true
}
