use super::*;
use crate::dom::WalkEvent;

/// The first `tag` element under `root`, in tree order.
fn find(d: &Document, root: NodeId, tag: &str) -> NodeId {
    let mut out = None;
    d.walk(Some(root), &mut |ev, entry| {
        if let (WalkEvent::Enter(id), NodeKind::Element(e)) = (ev, &entry.kind) {
            if e.name == tag && out.is_none() {
                out = Some(id);
            }
        }
    });
    out.unwrap()
}

fn first_element(d: &Document, id: NodeId) -> NodeId {
    let kids = &d.node(id).children;
    *kids.iter().find(|&&k| d.element(k).is_some()).unwrap()
}

#[test]
fn a_second_document_is_its_own_and_owns_what_it_holds() {
    let mut d = Document::parse("<p>page</p>");
    let (doc, quirks) = d.parse_html_document("<p id=a>x<script>1</script></p>", false);
    assert!(quirks);
    assert_ne!(doc, Document::ROOT);
    assert_eq!(d.owner(doc), doc);
    let p = find(&d, doc, "p");
    assert_eq!(d.owner(p), doc);
    assert_eq!(d.tree_doc(p), Some(doc));
    assert!(!d.connected(p));
    // Its script is started: it never runs, wherever it goes.
    let script = d.scripts_in(doc)[0];
    assert!(d.started(script));
    // The views still see the page alone.
    assert_eq!(d.find_by_tag("html").len(), 1);
    assert_eq!(d.roots().len(), 1);
    let (_, standards) = d.parse_html_document("<!doctype html><p>", false);
    assert!(!standards);
}

#[test]
fn inserting_adopts_and_detaching_keeps_the_owner() {
    let mut d = Document::parse("<body></body>");
    let doc = d.create_document();
    let el = d.create_element(crate::dom::Ns::Html, None, "div");
    let text = d.create_text("t");
    d.insert_child(el, text, None).unwrap();
    assert_eq!(d.owner(el), Document::ROOT);
    d.insert_child(doc, el, None).unwrap();
    assert_eq!((d.owner(el), d.owner(text)), (doc, doc));
    assert_eq!(d.tree_doc(text), Some(doc));
    d.detach(el);
    assert_eq!(d.owner(text), doc);
    assert_eq!(d.tree_doc(text), None);
    let body = d.find_by_tag("body")[0];
    d.insert_child(body, el, None).unwrap();
    assert_eq!(d.owner(text), Document::ROOT);
    assert!(d.connected(text));
}

#[test]
fn template_contents_belong_to_an_inert_document_per_document() {
    let mut d = Document::parse("<template id=a><i>x</i></template><template id=b></template>");
    let [a, b] = [0, 1].map(|i| d.find_by_tag("template")[i]);
    let ca = d.node(a).content.unwrap();
    let t = d.owner(ca);
    assert_ne!(t, Document::ROOT);
    assert_eq!(d.owner(d.node(b).content.unwrap()), t);
    assert_eq!(d.owner(d.node(ca).children[0]), t);
    assert_eq!(d.template_doc(Document::ROOT), t);
    assert_eq!(d.template_doc(t), t);
    assert_eq!(d.template_source(t), Some(Document::ROOT));
    assert_eq!(d.template_source(Document::ROOT), None);
    // A created template's contents are the page's inert document's too, and
    // a second document's template has its own.
    let made = d.create_element(crate::dom::Ns::Html, None, "template");
    assert_eq!(d.owner(d.node(made).content.unwrap()), t);
    let doc = d.create_document();
    d.insert_child(doc, made, None).unwrap();
    let theirs = d.owner(d.node(made).content.unwrap());
    assert!(theirs != t && theirs != doc);
    assert_eq!(d.template_source(theirs), Some(doc));
}

#[test]
fn a_shadow_root_is_adopted_with_its_host() {
    let mut d = Document::default();
    let doc = d.create_document();
    let (host, _) = d.parse_html_document(
        "<div><template shadowrootmode=open>s</template></div>",
        true,
    );
    let html = first_element(&d, host);
    let div = find(&d, host, "div");
    let root = d.shadow_root(div).unwrap();
    assert_eq!(d.owner(root), host);
    assert_eq!(d.tree_doc(d.node(root).children[0]), Some(host));
    d.insert_child(doc, html, None).unwrap();
    assert_eq!(d.owner(root), doc);
}

#[test]
fn xml_parses_into_a_new_document_or_not_at_all() {
    let mut d = Document::default();
    let doc = d
        .parse_xml_document("<r a=\"1\"><k>t</k><script>1</script></r>")
        .unwrap();
    let r = first_element(&d, doc);
    assert_eq!(d.element(r).unwrap().attr("a"), Some("1"));
    assert_eq!(d.owner(r), doc);
    assert!(d.started(d.scripts_in(doc)[0]));
    assert_eq!(d.parse_xml_document("<r><k></r>"), None);
}

/// Each element keeps the namespace declarations written on it, as
/// attributes in the xmlns namespace, first and in the order written
/// (js.md §22, `bl-47e4`).
#[test]
fn xml_keeps_each_namespace_declaration_on_its_element() {
    let mut d = Document::default();
    let xml = "<r b=\"1\" xmlns:a=\"urn:a\" xmlns=\"urn:d\"><a:k xmlns:c=\"urn:c\"/>t</r>";
    let doc = d.parse_xml_document(xml).unwrap();
    let attrs = |id| -> Vec<(Option<String>, String, String)> {
        let attrs = &d.element(id).unwrap().attrs;
        attrs
            .iter()
            .map(|a| {
                (
                    a.ns.as_deref().map(String::from),
                    a.name.clone(),
                    a.value.clone(),
                )
            })
            .collect()
    };
    let xmlns = || Some("http://www.w3.org/2000/xmlns/".to_string());
    let r = first_element(&d, doc);
    let want = [
        (xmlns(), "xmlns:a".into(), "urn:a".into()),
        (xmlns(), "xmlns".into(), "urn:d".into()),
        (None, "b".into(), "1".into()),
    ];
    assert_eq!(attrs(r), want);
    let k = find(&d, doc, "k");
    assert_eq!(attrs(k), [(xmlns(), "xmlns:c".into(), "urn:c".into())]);
}

#[test]
fn a_created_doctype_is_detached() {
    let mut d = Document::default();
    let id = d.create_doctype(["html".into(), "p".into(), "s".into()]);
    assert_eq!(
        d.node(id).kind,
        NodeKind::Doctype(["html", "p", "s"].map(String::from))
    );
    assert_eq!((d.node(id).parent, d.owner(id)), (None, Document::ROOT));
}
