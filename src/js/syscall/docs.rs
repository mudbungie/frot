//! Second documents (js.md §17): making one, the node document of a node, and
//! adoption — the arena's half of `DOMParser`, `parseHTMLUnsafe`,
//! `DOMImplementation` and `new Document()` (`prelude/docs.js`).

use rquickjs::{Ctx, Function};

use super::Host;

pub(super) fn install<'js>(
    ctx: &Ctx<'js>,
    g: &rquickjs::Object<'js>,
    h: &Host,
) -> rquickjs::Result<()> {
    let doc = &h.doc;
    bind!(ctx, g, "__frot_create_document", {
        let d = doc.clone();
        move || d.borrow_mut().create_document()
    });
    // `[document, quirks]` for `html` parsed into a new document.
    bind!(ctx, g, "__frot_parse_html", {
        let d = doc.clone();
        move |html: String, dsd: bool| {
            let (id, quirks) = d.borrow_mut().parse_html_document(&html, dsd);
            vec![id, u32::from(quirks)]
        }
    });
    // A well-formed `xml`'s new document, `null` when it is not.
    bind!(ctx, g, "__frot_parse_xml", {
        let d = doc.clone();
        move |xml: String| d.borrow_mut().parse_xml_document(&xml)
    });
    bind!(ctx, g, "__frot_create_doctype", {
        let d = doc.clone();
        move |name: String, public: String, system: String| {
            d.borrow_mut().create_doctype([name, public, system])
        }
    });
    bind!(ctx, g, "__frot_owner", {
        let d = doc.clone();
        move |id: u32| d.borrow().owner(id)
    });
    bind!(ctx, g, "__frot_tree_doc", {
        let d = doc.clone();
        move |id: u32| d.borrow().tree_doc(id)
    });
    bind!(ctx, g, "__frot_adopt_node", {
        let d = doc.clone();
        move |id: u32, into: u32| d.borrow_mut().adopt(id, into)
    });
    // The document base URL (`base::base_url`: the first `<base href>`, else
    // the document URL) of a page now at `url`; `url` itself when it is no URL.
    bind!(ctx, g, "__frot_base_url", {
        let d = doc.clone();
        move |url: String| crate::base::base_url(&d.borrow(), &url).map_or(url, String::from)
    });
    // A detached element of this namespace URI, prefix and local name.
    bind!(ctx, g, "__frot_create_element", {
        let d = doc.clone();
        move |ns: Option<String>, prefix: Option<String>, name: String| {
            let ns = crate::dom::Ns::of(ns.as_deref().unwrap_or_default());
            d.borrow_mut().create_element(ns, prefix.as_deref(), &name)
        }
    });
    // An element's [namespace URI, prefix], each `null` when it has none
    // (js.md §22); its local name is `__frot_tag`.
    bind!(ctx, g, "__frot_ns", {
        let d = doc.clone();
        move |id: u32| {
            let doc = d.borrow();
            let el = doc.element(id);
            let ns = el.and_then(|e| e.ns.uri()).map(String::from);
            vec![ns, el.and_then(|e| e.prefix.as_deref()).map(String::from)]
        }
    });
    // getElementsByTagName, getElementsByTagNameNS, getElementById,
    // getElementsByClassName and getElementsByName (`dom/lookup.rs`).
    bind!(ctx, g, "__frot_by_tag", {
        let d = doc.clone();
        move |id: u32, qname: String| d.borrow().by_qualified_name(id, &qname)
    });
    bind!(ctx, g, "__frot_by_tag_ns", {
        let d = doc.clone();
        move |id: u32, ns: Option<String>, local: String| {
            d.borrow().by_local_name(id, ns.as_deref(), &local)
        }
    });
    bind!(ctx, g, "__frot_by_id", {
        let d = doc.clone();
        move |id: u32, key: String| d.borrow().element_by_id(id, &key)
    });
    // A host's named property (js.md §25): the elements `name` names.
    bind!(ctx, g, "__frot_named", {
        let d = doc.clone();
        move |host: u32, name: String, window: bool| d.borrow().named(host, &name, window)
    });
    bind!(ctx, g, "__frot_by_class", {
        let d = doc.clone();
        move |id: u32, names: String| d.borrow().by_class(id, &names)
    });
    bind!(ctx, g, "__frot_by_name", {
        let d = doc.clone();
        move |id: u32, name: String| d.borrow().by_name(id, &name)
    });
    bind!(ctx, g, "__frot_template_source", {
        let d = doc.clone();
        move |id: u32| d.borrow().template_source(id)
    });
    Ok(())
}
