//! `selector()`: one complex selector — no list — that frot's selector
//! parser reads (which refuses a dangling combinator), a pseudo-element only in its last
//! compound, and every pseudo-class
//! and pseudo-element one Firefox accepts (the table's `@selector` line, at
//! any depth: `:is(:bogus)` is refused). Each argument of `:is()`, `:where()`
//! and `:not()` must be a selector with no pseudo-element — `selector()`
//! reads even the forgiving lists unforgivingly, so `:is(div >)` is refused
//! (measured, Firefox 153.0esr, `bl-cc4e`). Other functional pseudos'
//! arguments are checked only by frot's parser and for emptiness —
//! `:nth-child(bogus)` passes (js.md §21).

use super::decl::listed;
use crate::css::escape::{ident, Quoting};
use crate::css::pseudo::{argument, closing};
use crate::css::selparse::{parse_selector, split_top};

pub(super) fn check(text: &str) -> bool {
    let t = text.trim();
    let b: Vec<char> = t.chars().collect();
    let last_only = |s: crate::css::selector::Selector| {
        s.parts
            .iter()
            .rev()
            .skip(1)
            .all(|(_, c)| c.pseudo.is_none())
    };
    let one = split_top(t, ',').len() == 1;
    one && parse_selector(t).is_some_and(last_only) && names(&b, true)
}

/// Whether every pseudo `text` names is one Firefox accepts — what an
/// argument of a forgiving list needs, besides parsing, for Firefox to keep
/// it. Whether its own logical arguments parse is not asked — that would
/// re-parse every nesting level — so `:is(:not(div >), i)` keeps its first
/// argument where Firefox drops it (a declared residual, `js/tests/isforgive`).
pub(in crate::css) fn valid_names(text: &str) -> bool {
    names(&text.chars().collect::<Vec<_>>(), false)
}

/// Every pseudo name in `b` (strings and escapes skipped) — and, when
/// `strict`, every argument of an `:is()`, `:where()` or `:not()`.
fn names(b: &[char], strict: bool) -> bool {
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
                if empty || !listed("@selector", &key) || strict && func && !arguments(b, n, &name)
                {
                    return false;
                }
                i = n;
            }
            _ => i += 1,
        }
    }
    true
}

/// Whether the arguments of the functional pseudo `name`, whose `(` is at
/// `open`, are each a selector with no pseudo-element — asked only of the
/// logical pseudo-classes.
fn arguments(b: &[char], open: usize, name: &str) -> bool {
    if !["is", "where", "not"].contains(&&*name.to_ascii_lowercase()) {
        return true;
    }
    // An unclosed list runs to the end of the text (CSS Syntax §5.4.7).
    let close = closing(b, open).unwrap_or(b.len());
    let args: String = b[open + 1..close].iter().collect();
    split_top(&args, ',').iter().all(|a| argument(a).is_some())
}
