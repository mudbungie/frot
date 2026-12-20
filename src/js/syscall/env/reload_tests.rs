//! A script's request to reload its own document (`challenge.md` §12): which
//! navigations are one, by the HTML "navigate" rule the `reloads` predicate
//! states, and that every one of them is still a counted denial.

use super::reloads;
use crate::dom::Document;
use crate::fetch::{FetchSession, Reissue};
use crate::js::{Env, Session, StyleSource};

const PAGE: &str = "https://example.com/p?q=1";

fn asked(page: &str, script: &str) -> (Option<Reissue>, u32) {
    let s = Session::new(
        Document::parse("<html><body></body></html>"),
        StyleSource::Bare,
        Env {
            url: page.into(),
            stands_for: None,
            user_agent: "frot-test/1".into(),
            accept_language: "en-US,en;q=0.5".into(),
            images: false,
            referrer: String::new(),
        },
        &FetchSession::new(Vec::new()),
    );
    s.eval(script).unwrap();
    (s.reload_asked(), s.denials())
}

#[test]
fn the_predicate_is_the_html_navigate_rule() {
    assert!(reloads(PAGE, None, ""));
    assert!(reloads(PAGE, None, PAGE));
    assert!(reloads(PAGE, None, "/p?q=1"));
    assert!(reloads("https://example.com", None, "https://example.com/"));
    // A document reached with a fragment reloads on `''` or its fragment-less
    // URL; the same URL *with* a fragment is a fragment navigation, not a load.
    assert!(reloads("https://example.com/#a", None, ""));
    assert!(!reloads(
        "https://example.com/#a",
        None,
        "https://example.com/#a"
    ));
    assert!(!reloads(PAGE, None, "#top"));
    assert!(!reloads(PAGE, None, "/p?q=2"));
    assert!(!reloads(PAGE, None, "https://other.example/p?q=1"));
    assert!(!reloads(PAGE, None, "http://[::1"));
    assert!(!reloads("not a url", None, ""));
}

#[test]
fn reload_replace_assign_and_href_of_the_own_url_ask_for_a_reload() {
    // Only `location.reload()` is a reload on the wire (bl-819a): the others
    // are the document navigating to its own URL.
    assert_eq!(asked(PAGE, "location.reload()"), (Some(Reissue::Reload), 1));
    for script in [
        "location.replace(location.href)",
        // Akamai's interstitial strips its own token parameter first.
        "window.location.replace(window.location.href.replace(/[&?]bm-verify=[^#]*/, ''))",
        "location.assign('/p?q=1')",
        "location.href = location.href",
        "location = String(location)",
        "document.location = location.href",
    ] {
        assert_eq!(
            asked(PAGE, script),
            (Some(Reissue::Navigate), 1),
            "{script}"
        );
    }
    // Asked once is asked: a later navigation elsewhere does not un-ask it,
    // and the first spelling is the one honoured.
    let twice = "location.reload(); location.assign('/elsewhere'); location.replace('')";
    assert_eq!(asked(PAGE, twice), (Some(Reissue::Reload), 3));
    let twice = "location.replace(''); location.reload()";
    assert_eq!(asked(PAGE, twice), (Some(Reissue::Navigate), 2));
}

#[test]
fn a_navigation_to_the_url_a_stand_in_stands_for_asks_for_the_page_again() {
    // A redirect declared the document a stand-in for `ITEM` (needs.md §3.1):
    // navigating there is asking for the page, with or without a fragment —
    // it is another document, so a fragment is no scroll.
    const GATE: &str = "https://example.com/gate?ru=https%3A%2F%2Fexample.com%2Fitm%2F1";
    const ITEM: &str = "https://example.com/itm/1";
    for to in [ITEM, "/itm/1", "/itm/1#reviews", "", GATE] {
        assert!(reloads(GATE, Some(ITEM), to), "{to}");
    }
    assert!(!reloads(GATE, Some(ITEM), "/itm/2"));
    assert!(!reloads(GATE, Some(ITEM), "#top"));
    assert!(!reloads(GATE, None, ITEM));
}

#[test]
fn any_other_navigation_is_only_a_denial() {
    for script in [
        "location.assign('/elsewhere')",
        "location.replace(location.href + '#frag')",
        "location.href = 'https://other.example/'",
        "location.search = '?q=1'",
        "location.hash = 'x'",
    ] {
        let (reload, denials) = asked(PAGE, script);
        assert_eq!((reload, denials), (None, 1), "{script}");
    }
}
