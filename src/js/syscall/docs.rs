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
    // An element's name as the DOM spells it in SVG/MathML content (camelCase
    // `foreignObject`, never upper-cased), `null` for an HTML element.
    bind!(ctx, g, "__frot_foreign_name", {
        let d = doc.clone();
        move |id: u32| {
            let doc = d.borrow();
            doc.element(id)
                .and_then(|el| crate::css::foreign_name(&doc, id, el))
                .map(str::to_string)
        }
    });
    bind!(ctx, g, "__frot_template_source", {
        let d = doc.clone();
        move |id: u32| d.borrow().template_source(id)
    });
    Ok(())
}
