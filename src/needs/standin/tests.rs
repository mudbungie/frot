//! Which redirects declare a stand-in (`docs/design/needs.md` §3.1): one
//! fixture per reading the rule takes, and per shape it leaves alone.

use super::stood_for;
use crate::fetch::FetchResult;

const ITEM: &str = "https://shop.example/itm/1";

fn landed(final_url: &str, via: &[&str]) -> FetchResult {
    FetchResult {
        final_url: final_url.into(),
        via: via.iter().map(|u| u.to_string()).collect(),
        status: Some(200),
        headers: Vec::new(),
        bytes: Vec::new(),
        referrer: None,
    }
}

fn held(asked: &str, final_url: &str) -> Option<String> {
    stood_for(asked, &landed(final_url, &[asked]))
}

#[test]
fn the_measured_shape_an_encoded_absolute_url_among_other_parameters() {
    // eBay, 2026-12-18 (bl-c7ad): 307 to /splashui/challenge?…&ru=<url>&iid=….
    let gate = "https://shop.example/splashui/challenge?ap=1&appName=orch\
        &ru=https%3A%2F%2Fshop.example%2Fitm%2F1&iid=7";
    assert_eq!(held(ITEM, gate).as_deref(), Some(ITEM));
    // The stand-in may live on another host; an unencoded value reads the same.
    let sso = "https://signin.example/?continue=https://shop.example/itm/1";
    assert_eq!(held(ITEM, sso).as_deref(), Some(ITEM));
}

#[test]
fn a_value_starting_with_a_slash_resolves_against_the_stand_in() {
    for gate in [
        "https://shop.example/login?next=/itm/1",
        "https://shop.example/login?next=%2Fitm%2F1",
        "https://other.example/login?next=//shop.example/itm/1",
    ] {
        assert_eq!(held(ITEM, gate).as_deref(), Some(ITEM), "{gate}");
    }
    // The caller's own query survives one encoding, `&` included.
    let asked = "https://shop.example/itm/1?a=1&b=2";
    let gate = "https://shop.example/login?next=%2Fitm%2F1%3Fa%3D1%26b%3D2";
    assert_eq!(held(asked, gate).as_deref(), Some(asked));
    // The site root is a path too.
    let root = "https://shop.example/";
    assert_eq!(
        held(root, "https://shop.example/login?next=/"),
        Some(root.into())
    );
    // On another host the same path is another URL.
    assert_eq!(held(ITEM, "https://signin.example/?next=/itm/1"), None);
    assert_eq!(
        held(ITEM, "https://shop.example/login?next=//[/itm/1"),
        None
    );
}

#[test]
fn two_spellings_of_one_url_are_one_url_and_fragments_do_not_count() {
    let gate = "https://shop.example/gate?ru=https%3A%2F%2Fshop.example%2Fitm%2F1";
    for asked in [
        "HTTPS://Shop.Example/itm/1",
        "https://shop.example:443/itm/1",
        "https://shop.example/itm/1#reviews",
    ] {
        assert_eq!(held(asked, gate).as_deref(), Some(ITEM), "{asked}");
    }
    let frag = "https://shop.example/gate?ru=https%3A%2F%2Fshop.example%2Fitm%2F1%23top";
    assert_eq!(held(ITEM, frag).as_deref(), Some(ITEM));
    let root = "https://shop.example/gate?ru=HTTPS%3A%2F%2FSHOP.example";
    assert_eq!(
        held("https://shop.example", root),
        Some("https://shop.example/".into())
    );
}

#[test]
fn a_url_the_request_was_redirected_through_counts_as_asked() {
    // http → https → www, then the gate: the return address is the last
    // spelling, not the caller's.
    let via = [
        "http://shop.example/itm/1",
        "https://www.shop.example/itm/1",
    ];
    let gate = "https://www.shop.example/gate?ru=https%3A%2F%2Fwww.shop.example%2Fitm%2F1";
    assert_eq!(
        stood_for(via[0], &landed(gate, &via)).as_deref(),
        Some(via[1])
    );
    // A later load of the same navigation has only the caller's URL to go by.
    let back = "https://www.shop.example/gate?ru=http%3A%2F%2Fshop.example%2Fitm%2F1";
    assert_eq!(
        stood_for(via[0], &landed(back, &[])).as_deref(),
        Some(via[0])
    );
}

#[test]
fn what_the_rule_leaves_alone() {
    for other in [
        // No redirect, no query, or a query about something else.
        ITEM,
        "https://shop.example/itm/2?from=https%3A%2F%2Fshop.example%2Fitm%2F9",
        // Another URL: a trailing slash, a longer or shorter path, a changed query.
        "https://shop.example/gate?ru=https%3A%2F%2Fshop.example%2Fitm%2F1%2F",
        "https://shop.example/gate?ru=https%3A%2F%2Fshop.example%2Fitm%2F1%3Futm%3D1",
        // Encoded twice, or nested inside another parameter's URL.
        "https://shop.example/gate?ru=https%253A%252F%252Fshop.example%252Fitm%252F1",
        "https://shop.example/sso?to=%2Fgate%3Fru%3Dhttps%253A%252F%252Fshop.example%252Fitm%252F1",
        // A relative value with no leading slash is an ordinary value.
        "https://shop.example/itm/search?q=1",
        // Held in the path or the fragment, or as part of a value.
        "https://shop.example/gate/https%3A%2F%2Fshop.example%2Fitm%2F1",
        "https://shop.example/gate#ru=https%3A%2F%2Fshop.example%2Fitm%2F1",
        "https://shop.example/gate?state=x%7Chttps%3A%2F%2Fshop.example%2Fitm%2F1",
        "not a url",
    ] {
        assert_eq!(held(ITEM, other), None, "{other}");
    }
    // A caller's query the server did not encode is cut at its `&`.
    let asked = "https://shop.example/itm/1?a=1&b=2";
    let cut = "https://shop.example/gate?ru=https://shop.example/itm/1?a=1&b=2";
    assert_eq!(held(asked, cut), None);
}
