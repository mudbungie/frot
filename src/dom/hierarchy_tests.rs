//! Each refusal, with the words Firefox 153.0esr gives it (identity.md §3.21),
//! and the insertions next to it that are allowed.

use super::super::{Document, NodeId, NodeKind};
use super::Refusal;

/// A `HierarchyRequestError` with Firefox's words.
fn no(why: &str) -> Result<(), Refusal> {
    Err(("HierarchyRequestError", why.into()))
}

/// [`no`], as `refusal` answers it.
fn refused(why: &str) -> Option<Refusal> {
    no(why).err()
}

/// `<!DOCTYPE html><html>…`: the doctype, the root element, the body.
fn page() -> (Document, NodeId, NodeId, NodeId) {
    let doc = Document::parse("<!DOCTYPE html><html><body><p>t</p></body></html>");
    let doctype = doc.roots()[0];
    let html = doc.roots()[1];
    let body = doc.find_by_tag("body")[0];
    (doc, doctype, html, body)
}

const DOC: NodeId = Document::ROOT;

#[test]
fn only_a_document_or_an_element_takes_children() {
    let (mut doc, doctype, _, body) = page();
    let el = doc.create_element(crate::dom::Ns::Html, None, "b");
    let text = doc.create_text("t");
    let comment = doc.create_comment("c");
    for (parent, name) in [
        (text, "Text"),
        (comment, "Comment"),
        (doctype, "DocumentType"),
    ] {
        assert_eq!(
            doc.insert_child(parent, el, None),
            no(&format!("Cannot add children to a {name}"))
        );
    }
    assert_eq!(doc.insert_child(body, el, None), Ok(()));
    assert_eq!(doc.insert_child(el, text, None), Ok(()));
    assert_eq!(doc.insert_child(body, comment, None), Ok(()));
}

#[test]
fn a_node_never_goes_under_itself_or_its_descendant() {
    let (mut doc, _, html, body) = page();
    let ancestor = no("The new child is an ancestor of the parent");
    assert_eq!(doc.insert_child(body, body, None), ancestor);
    assert_eq!(doc.insert_child(body, html, None), ancestor);
    // The document is every connected node's ancestor, so that is the reason
    // it gets there; under a detached element it is refused for what it is.
    assert_eq!(doc.insert_child(body, DOC, None), ancestor);
    assert_eq!(doc.insert_child(DOC, DOC, None), ancestor);
    let loose = doc.create_element(crate::dom::Ns::Html, None, "div");
    assert_eq!(
        doc.insert_child(loose, DOC, None),
        no("May not add a Document as a child")
    );
    // Refused before anything moved: the tree is as it was.
    assert_eq!(doc.node(html).parent, Some(DOC));
    assert_eq!(doc.node(body).parent, Some(html));
    assert_eq!(doc.generation(), 1);
}

#[test]
fn a_doctype_and_text_have_their_places() {
    let (mut doc, doctype, _, body) = page();
    assert_eq!(
        doc.insert_child(body, doctype, None),
        no("Cannot insert a DocumentType as a child of an Element")
    );
    let text = doc.create_text("t");
    assert_eq!(
        doc.insert_child(DOC, text, None),
        no("Cannot insert a Text as a child of a Document")
    );
    // A comment may sit anywhere among a document's children.
    let comment = doc.create_comment("c");
    assert_eq!(doc.insert_child(DOC, comment, Some(doctype)), Ok(()));
    assert_eq!(doc.roots()[0], comment);
}

#[test]
fn a_document_holds_one_element_and_one_doctype_doctype_first() {
    let (mut doc, doctype, html, _) = page();
    let one_el = no("Cannot have more than one Element child of a Document");
    let one_dt = no("Cannot have more than one DocumentType child of a Document");
    let div = doc.create_element(crate::dom::Ns::Html, None, "div");
    assert_eq!(doc.insert_child(DOC, div, None), one_el);
    // A node already there counts against itself, as in the binary.
    assert_eq!(doc.insert_child(DOC, html, None), one_el);
    assert_eq!(doc.insert_child(DOC, html, Some(html)), one_el);
    assert_eq!(doc.insert_child(DOC, doctype, Some(html)), one_dt);

    doc.detach(html);
    assert_eq!(
        doc.insert_child(DOC, html, Some(doctype)),
        no("Cannot insert a root element before the doctype")
    );
    assert_eq!(doc.insert_child(DOC, html, None), Ok(()));
    doc.detach(doctype);
    assert_eq!(
        doc.insert_child(DOC, doctype, None),
        no("Cannot have a DocumentType node after the root element")
    );
    // A comment between them is neither.
    let comment = doc.create_comment("c");
    assert_eq!(doc.insert_child(DOC, comment, Some(html)), Ok(()));
    assert_eq!(doc.insert_child(DOC, doctype, Some(html)), Ok(()));
    assert_eq!(doc.roots(), [comment, doctype, html]);
}

/// `replaceChild`'s question: the node being replaced is set aside, and its
/// place is the insertion point.
#[test]
fn a_replacement_is_judged_without_the_node_it_replaces() {
    let (mut doc, doctype, html, body) = page();
    let other = doc.create_element(crate::dom::Ns::Html, None, "html");
    assert_eq!(doc.refusal(DOC, other, None, Some(html)), None);
    assert_eq!(
        doc.refusal(DOC, other, None, Some(doctype)),
        refused("Cannot have more than one Element child of a Document")
    );
    let text = doc.create_text("t");
    assert_eq!(
        doc.refusal(DOC, text, None, Some(html)),
        refused("Cannot insert a Text as a child of a Document")
    );
    assert_eq!(
        doc.refusal(body, html, None, Some(doc.node(body).children[0])),
        refused("The new child is an ancestor of the parent")
    );
    // An element replacing the root's only content: nothing to count.
    assert_eq!(
        doc.refusal(body, text, None, Some(doc.node(body).children[0])),
        None
    );
    assert!(matches!(doc.node(DOC).kind, NodeKind::Document));
}

/// A fragment takes children, and inserting one is judged by what it holds
/// (`bl-de06`): its children are what the parent would gain.
#[test]
fn a_fragment_is_judged_by_its_children() {
    let (mut doc, doctype, html, body) = page();
    let frag = doc.create_fragment();
    let (a, b) = (
        doc.create_element(crate::dom::Ns::Html, None, "a"),
        doc.create_element(crate::dom::Ns::Html, None, "b"),
    );
    assert_eq!(doc.insert_child(frag, a, None), Ok(()));
    assert_eq!(
        doc.insert_child(frag, doctype, None),
        no("Cannot insert a DocumentType as a child of a DocumentFragment")
    );
    assert_eq!(
        doc.insert_child(frag, DOC, None),
        no("May not add a Document as a child")
    );
    let ancestor = no("The new child is an ancestor of the parent");
    assert_eq!(doc.insert_child(frag, frag, None), ancestor);
    assert_eq!(doc.insert_child(a, frag, None), ancestor);
    // Into a document: one element at most, counted with what is there.
    let one_el = no("Cannot have more than one Element child of a Document");
    assert_eq!(doc.insert_child(DOC, frag, None), one_el);
    assert_eq!(doc.refusal(DOC, frag, None, Some(html)), None);
    doc.detach(html);
    assert_eq!(
        doc.insert_child(DOC, frag, Some(doctype)),
        no("Cannot insert a root element before the doctype")
    );
    doc.insert_child(frag, b, None).unwrap();
    assert_eq!(doc.insert_child(DOC, frag, None), one_el);
    doc.detach(b);
    let text = doc.create_text("t");
    doc.insert_child(frag, text, None).unwrap();
    assert_eq!(
        doc.insert_child(DOC, frag, None),
        no("Cannot insert a Text as a child of a Document")
    );
    // Under an element a fragment of anything goes, and so does an empty one
    // or one of comments under the document.
    assert_eq!(doc.insert_child(body, frag, None), Ok(()));
    let comment = doc.create_comment("c");
    doc.insert_child(frag, comment, None).unwrap();
    assert_eq!(doc.insert_child(DOC, frag, None), Ok(()));
    assert_eq!(doc.insert_child(DOC, frag, None), Ok(()));
    assert_eq!(doc.roots(), [doctype, comment]);
}

/// The node a mutation names in the parent — the sibling to insert before,
/// the child to replace — is a child of it (`bl-140d`): asked after the first
/// two rules and before the rest, as Firefox 153.0esr asks it.
#[test]
fn the_reference_is_a_child_of_the_parent() {
    let (mut doc, _, html, body) = page();
    let p = doc.node(body).children[0];
    let el = doc.create_element(crate::dom::Ns::Html, None, "b");
    let text = doc.create_text("t");
    let not_found = |what: &str| {
        (
            "NotFoundError",
            format!("{what} is not a child of this node"),
        )
    };
    let before = Err(not_found("Child to insert before"));
    assert_eq!(doc.insert_child(html, el, Some(p)), before);
    assert_eq!(doc.insert_child(DOC, text, Some(p)), before);
    assert_eq!(
        doc.refusal(html, el, None, Some(p)),
        Some(not_found("Child to be replaced"))
    );
    assert_eq!(
        doc.insert_child(text, el, Some(p)),
        no("Cannot add children to a Text")
    );
    assert_eq!(
        doc.insert_child(p, body, Some(html)),
        no("The new child is an ancestor of the parent")
    );
    assert_eq!(doc.not_child(body, p, "The node"), None);
    assert_eq!(
        doc.not_child(html, p, "The node"),
        Some(not_found("The node"))
    );
    assert_eq!(doc.node(p).parent, Some(body));
    assert_eq!(doc.node(el).parent, None);
}
