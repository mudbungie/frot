use crate::dom::*;

fn el_name(doc: &Document, id: NodeId) -> String {
    match &doc.node(id).kind {
        NodeKind::Element(e) => e.name.clone(),
        other => panic!("expected element, got {other:?}"),
    }
}

fn attrs(doc: &Document, id: NodeId) -> Vec<Attr> {
    match &doc.node(id).kind {
        NodeKind::Element(e) => e.attrs.clone(),
        other => panic!("expected element, got {other:?}"),
    }
}

#[test]
fn parsed_document_starts_at_generation_zero() {
    let doc = Document::parse("<p>x</p>");
    assert_eq!(doc.generation(), 0);
}

#[test]
fn create_element_appends_a_detached_node_named_as_given() {
    let mut doc = Document::parse("<body></body>");
    let before = doc.len();
    let id = doc.create_element(crate::dom::Ns::Html, None, "DIV");
    assert_eq!(
        id as usize, before,
        "new node lands at the end of the arena"
    );
    assert_eq!(el_name(&doc, id), "DIV");
    assert_eq!(doc.node(id).parent, None);
    assert!(!doc.roots().contains(&id), "detached: not a root");
    assert_eq!(doc.generation(), 1);
}

#[test]
fn create_text_appends_a_text_node() {
    let mut doc = Document::default();
    let id = doc.create_text("hello");
    assert_eq!(doc.node(id).kind, NodeKind::Text("hello".into()));
    assert_eq!(doc.generation(), 1);
}

#[test]
fn create_comment_appends_a_real_comment_node() {
    // Comments are anchors frameworks navigate from (bl-79db): the node must
    // be a genuine arena entry so insert_child/parent reads work on it.
    let mut doc = Document::default();
    let id = doc.create_comment("v-if");
    assert_eq!(doc.node(id).kind, NodeKind::Comment("v-if".into()));
    assert_eq!(doc.node(id).parent, None);
    assert_eq!(doc.generation(), 1);
}

#[test]
fn set_attr_adds_then_overwrites() {
    let mut doc = Document::default();
    let id = doc.create_element(crate::dom::Ns::Html, None, "a");
    doc.set_attr(id, Some("urn:x"), "x:HREF", "one"); // None arm: new attribute, named as given
    assert_eq!(
        attrs(&doc, id),
        vec![Attr {
            ns: Some("urn:x".into()),
            name: "x:HREF".into(),
            value: "one".into()
        }]
    );
    doc.set_attr(id, None, "x:HREF", "two"); // Some arm: overwrite in place
    assert_eq!(attrs(&doc, id).len(), 1);
    assert_eq!(attrs(&doc, id)[0].value, "two");
}

#[test]
fn remove_attr_drops_the_named_attribute() {
    let mut doc = Document::default();
    let id = doc.create_element(crate::dom::Ns::Html, None, "a");
    doc.set_attr(id, None, "href", "x");
    doc.set_attr(id, None, "rel", "y");
    doc.remove_attr(id, "href");
    doc.remove_attr(id, "absent"); // retain no-op still bumps generation
    assert_eq!(
        attrs(&doc, id),
        vec![Attr {
            name: "rel".into(),
            value: "y".into(),
            ..Attr::default()
        }]
    );
}

#[test]
fn set_text_replaces_character_data() {
    let mut doc = Document::default();
    let id = doc.create_text("old");
    doc.set_text(id, "new");
    assert_eq!(doc.node(id).kind, NodeKind::Text("new".into()));
    let c = doc.create_comment("old");
    doc.set_text(c, "new");
    assert_eq!(doc.node(c).kind, NodeKind::Comment("new".into()));
}

#[test]
fn attr_and_text_ops_are_total_no_ops_on_the_wrong_kind() {
    let mut doc = Document::default();
    let text = doc.create_text("t");
    let elem = doc.create_element(crate::dom::Ns::Html, None, "p");
    // Attribute ops on a text node change nothing but still bump generation.
    let g = doc.generation();
    doc.set_attr(text, None, "id", "x");
    doc.remove_attr(text, "id");
    // set_text on an element node is likewise a no-op.
    doc.set_text(elem, "y");
    assert_eq!(doc.node(text).kind, NodeKind::Text("t".into()));
    assert_eq!(attrs(&doc, elem), vec![]);
    assert_eq!(
        doc.generation(),
        g + 3,
        "no-op ops still count as mutations"
    );
}

#[test]
fn insert_child_links_a_fresh_node_before_its_reference_sibling() {
    let mut doc = Document::default();
    let parent = doc.create_element(crate::dom::Ns::Html, None, "ul");
    let a = doc.create_element(crate::dom::Ns::Html, None, "li");
    let b = doc.create_element(crate::dom::Ns::Html, None, "li");
    let c = doc.create_element(crate::dom::Ns::Html, None, "li");
    doc.insert_child(parent, a, None).unwrap();
    doc.insert_child(parent, b, None).unwrap(); // append at end
    doc.insert_child(parent, c, Some(b)).unwrap(); // splice into the middle
    assert_eq!(doc.node(parent).children, vec![a, c, b]);
    assert_eq!(doc.node(a).parent, Some(parent));
}

/// The move class the reference sibling dissolves (bl-ae88): every destination
/// below overlaps the node's current home, so an *index* computed before the
/// move would address a slot the unlink has already shifted or removed — the
/// panic the live Astro Docs page hit on `appendChild` of an existing last
/// child. Orders are Chrome's (`tests/fixtures/js/dom-move.html`).
#[test]
fn insert_child_moves_within_one_parent_by_reference_sibling() {
    let mut doc = Document::default();
    let p = doc.create_element(crate::dom::Ns::Html, None, "div");
    let (a, b, c) = (
        doc.create_element(crate::dom::Ns::Html, None, "i"),
        doc.create_element(crate::dom::Ns::Html, None, "i"),
        doc.create_element(crate::dom::Ns::Html, None, "i"),
    );
    for k in [a, b, c] {
        doc.insert_child(p, k, None).unwrap();
    }
    doc.insert_child(p, c, None).unwrap(); // append the node already last: a no-op
    assert_eq!(doc.node(p).children, vec![a, b, c]);
    doc.insert_child(p, a, None).unwrap(); // move to the end
    assert_eq!(doc.node(p).children, vec![b, c, a]);
    doc.insert_child(p, a, Some(b)).unwrap(); // and back to the front
    assert_eq!(doc.node(p).children, vec![a, b, c]);
    doc.insert_child(p, b, Some(b)).unwrap(); // before itself: its next sibling, so a no-op
    assert_eq!(doc.node(p).children, vec![a, b, c]);
    doc.insert_child(p, c, Some(c)).unwrap(); // before itself with no next sibling: append
    assert_eq!(doc.node(p).children, vec![a, b, c]);
}

/// A reference that is not a child of `parent` is refused and moves nothing
/// (`bl-140d`; it appended until then) — including `child` itself once it is
/// no longer a child, whose next-sibling rule has nothing to read.
#[test]
fn insert_child_refuses_a_reference_that_is_not_a_child() {
    let mut doc = Document::default();
    let p = doc.create_element(crate::dom::Ns::Html, None, "div");
    let a = doc.create_element(crate::dom::Ns::Html, None, "i");
    let b = doc.create_element(crate::dom::Ns::Html, None, "i");
    let stale = doc.create_element(crate::dom::Ns::Html, None, "i");
    doc.insert_child(p, a, None).unwrap();
    let not_found = Err((
        "NotFoundError",
        "Child to insert before is not a child of this node".to_string(),
    ));
    assert_eq!(doc.insert_child(p, b, Some(stale)), not_found);
    doc.detach(a);
    assert_eq!(doc.insert_child(p, a, Some(a)), not_found);
    assert!(doc.node(p).children.is_empty());
}

#[test]
fn insert_child_moves_a_node_that_already_has_a_parent() {
    let mut doc = Document::default();
    let p1 = doc.create_element(crate::dom::Ns::Html, None, "div");
    let p2 = doc.create_element(crate::dom::Ns::Html, None, "div");
    let kid = doc.create_element(crate::dom::Ns::Html, None, "span");
    doc.insert_child(p1, kid, None).unwrap();
    doc.insert_child(p2, kid, None).unwrap(); // unlink from p1, relink under p2
    assert!(doc.node(p1).children.is_empty());
    assert_eq!(doc.node(p2).children, vec![kid]);
    assert_eq!(doc.node(kid).parent, Some(p2));
}

#[test]
fn detach_unlinks_a_child_but_keeps_the_arena_entry() {
    let mut doc = Document::default();
    let parent = doc.create_element(crate::dom::Ns::Html, None, "div");
    let kid = doc.create_element(crate::dom::Ns::Html, None, "span");
    doc.insert_child(parent, kid, None).unwrap();
    let len_before = doc.len();
    doc.detach(kid);
    assert!(doc.node(parent).children.is_empty());
    assert_eq!(doc.node(kid).parent, None);
    assert_eq!(doc.len(), len_before, "entry stays in the arena");
    assert_eq!(el_name(&doc, kid), "span", "NodeId still valid");
}

#[test]
fn detach_removes_a_root_from_the_root_list() {
    let mut doc = Document::parse("<p>x</p>");
    let root = doc.roots()[0];
    let roots_before = doc.roots().len();
    doc.detach(root);
    assert_eq!(doc.roots().len(), roots_before - 1);
    assert!(!doc.roots().contains(&root));
}

#[test]
fn detach_of_a_parentless_orphan_is_a_no_op_relink() {
    let mut doc = Document::default();
    let orphan = doc.create_element(crate::dom::Ns::Html, None, "div");
    doc.detach(orphan); // parent None, not a root: retain touches nothing
    assert_eq!(doc.node(orphan).parent, None);
    assert!(!doc.roots().contains(&orphan));
}

#[test]
fn parse_fragment_returns_a_fragment_holding_the_parsed_nodes() {
    let mut doc = Document::parse("<body></body>");
    let frag = doc.parse_fragment("<p>hi</p><span>yo</span>", None, false, false);
    assert_eq!(doc.node(frag).kind, NodeKind::Fragment);
    assert_eq!(doc.node(frag).parent, None);
    let ids = doc.node(frag).children.clone();
    assert_eq!(ids.len(), 2);
    assert_eq!(doc.node(ids[0]).parent, Some(frag));
    assert_eq!(el_name(&doc, ids[0]), "p");
    assert_eq!(el_name(&doc, ids[1]), "span");
    assert!(doc.find_by_tag("p").is_empty(), "in no document yet");
    let whole = doc.parse_document("<!DOCTYPE html><title>t</title>"); // doctype + <html>
    assert_eq!(doc.node(whole).children.len(), 2);
}

/// DOM "insert": a fragment is never linked. Its children move, in order, to
/// where it was aimed, and it is left empty (`bl-de06`).
#[test]
fn inserting_a_fragment_moves_its_children_in_its_place() {
    let mut doc = Document::parse("<body><u></u></body>");
    let body = doc.find_by_tag("body")[0];
    let u = doc.find_by_tag("u")[0];
    let frag = doc.parse_fragment("<p>deep <b>text</b></p>x<i></i>", None, false, false);
    let ids = doc.node(frag).children.clone();
    doc.insert_child(body, frag, Some(u)).unwrap();
    assert_eq!(doc.node(body).children, [ids[0], ids[1], ids[2], u]);
    assert!(ids.iter().all(|&id| doc.node(id).parent == Some(body)));
    assert!(doc.node(frag).children.is_empty());
    assert_eq!(doc.node(frag).parent, None);
    assert_eq!(doc.text_content(body), "deep textx");
    // An empty fragment inserts nothing; a fragment takes another's children.
    doc.insert_child(body, frag, None).unwrap();
    assert_eq!(doc.node(body).children.len(), 4);
    let other = doc.create_fragment();
    doc.insert_child(frag, ids[2], None).unwrap();
    doc.insert_child(other, frag, None).unwrap();
    assert_eq!(doc.node(other).children, [ids[2]]);
    assert_eq!(doc.text_content(other), "");
}

#[test]
fn every_mutation_bumps_the_generation_counter() {
    let mut doc = Document::default();
    let mut expect = 0;
    let mut step = |g: u64| {
        expect += 1;
        assert_eq!(g, expect);
    };
    let a = doc.create_element(crate::dom::Ns::Html, None, "a");
    step(doc.generation());
    let t = doc.create_text("x");
    step(doc.generation());
    doc.set_attr(a, None, "id", "k");
    step(doc.generation());
    doc.remove_attr(a, "id");
    step(doc.generation());
    doc.set_text(t, "y");
    step(doc.generation());
    doc.insert_child(a, t, None).unwrap();
    step(doc.generation());
    doc.detach(t);
    step(doc.generation());
    doc.parse_fragment("<p>p</p>", None, false, false);
    step(doc.generation());
}
