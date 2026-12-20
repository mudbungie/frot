//! `:is()` and `:where()` take a forgiving selector list (`bl-cc4e`):
//! `isforgive/probe.js` over `isforgive/page.html`, in a session that applies
//! author CSS as `--css` does, against Firefox 153.0esr's answers to the same
//! probe (`isforgive/firefox153.json`, the identity.md §3.19 rig, 2026-12-19).
//! An argument that does not parse (`div >`, `[x=]`) or carries a
//! pseudo-element is dropped, in a query and in a sheet; `:not()` stays
//! unforgiving.

use super::{eval_answers, misses};

use crate::dom::Document;
use crate::fetch::FetchSession;
use crate::js::{Session, StyleSource};

/// Keys frot answers differently, declared residuals, with what frot answers.
/// Whether an argument's own `:not()` arguments parse is not asked of it
/// (`supports::valid_names`), so `:not(div >)` stays an argument frot cannot
/// answer and the query throws where Firefox drops it.
const DECLARED: [(&str, &str); 1] = [(
    "isNestedNot",
    "THROW SyntaxError|Document.querySelectorAll: ':is(:not(div >), i)' is not a valid selector",
)];

#[test]
fn is_and_where_forgive_an_invalid_argument_as_firefox_153_does() {
    let s = Session::new(
        Document::parse(include_str!("isforgive/page.html")),
        StyleSource::Authored(Vec::new()),
        super::test_env(),
        &FetchSession::new(Vec::new()),
    );
    let got = eval_answers(&s, include_str!("isforgive/probe.js"));
    let wrong = misses(&got, include_str!("isforgive/firefox153.json"), &DECLARED);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
