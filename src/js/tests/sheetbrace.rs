//! A stylesheet's rule boundaries (`bl-3d18`): `sheetbrace/probe.js` over
//! `sheetbrace/page.html`, in a session that applies author CSS as `--css`
//! does, against Firefox 153.0esr's answers to the same probe
//! (`sheetbrace/firefox153.json`, the identity.md §3.19 rig, 2026-12-19). A
//! `{` or `}` in a string or an escape is text, not a rule's edge
//! (`content:"}"`, `[x="{"]`, `.a\{`), and an unescaped newline ends a
//! string, so a stray quote costs only its line. A `/*` in a string or after
//! a `\` opens no comment (`content:"/*"`, `bl-db63`), in a sheet or an
//! inline `style=`.

use super::{eval_answers, misses};

use crate::dom::Document;
use crate::fetch::FetchSession;
use crate::js::{Session, StyleSource};

#[test]
fn braces_in_strings_and_escapes_are_text_as_in_firefox_153() {
    let s = Session::new(
        Document::parse(include_str!("sheetbrace/page.html")),
        StyleSource::Authored(Vec::new()),
        super::test_env(),
        &FetchSession::new(Vec::new()),
    );
    let got = eval_answers(&s, include_str!("sheetbrace/probe.js"));
    let wrong = misses(&got, include_str!("sheetbrace/firefox153.json"), &[]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
