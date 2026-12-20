//! Every syscall closure is driven here through raw `__frot_*` calls, so the
//! Rust binding layer reaches 100% coverage without leaning on the JS prelude
//! (which `llvm-cov` cannot see — that is the golden suite's job, js.md §3).

use crate::dom::Document;
use crate::fetch::FetchSession;
use crate::js::{Env, Log, Session, StyleSource};

fn sess(html: &str) -> Session {
    let env = Env {
        url: "https://example.com/".into(),
        stands_for: None,
        user_agent: "frot-test/1".into(),
        accept_language: "en-US,en;q=0.5".into(),
        images: false,
        referrer: String::new(),
    };
    Session::new(
        Document::parse(html),
        StyleSource::Bare,
        env,
        &FetchSession::new(Vec::new()),
    )
}

#[test]
fn reads_expose_kind_tag_attr_text_and_links() {
    let s = sess("<!DOCTYPE html><html><body><p id='x' class='a b'>hi</p><!--c--></body></html>");
    // roots are the doctype then <html>; kind labels every node variant.
    assert_eq!(
        s.eval("__frot_kind(__frot_children(__frot_document)[0])")
            .unwrap(),
        "doctype"
    );
    // A root's parent is the document node, which has none (`bl-196a`).
    assert_eq!(
        s.eval(
            "[__frot_parent(__frot_children(__frot_document)[0])===__frot_document,\
             __frot_kind(__frot_document),String(__frot_parent(__frot_document)),\
             String(__frot_tag(__frot_document)),__frot_text(__frot_document)].join()"
        )
        .unwrap(),
        "true,document,undefined,undefined,hi"
    );
    s.eval("globalThis.p = __frot_query(__frot_document, 'p')[0]")
        .unwrap();
    assert_eq!(s.eval("__frot_kind(p)").unwrap(), "element");
    assert_eq!(s.eval("__frot_tag(p)").unwrap(), "p");
    assert_eq!(s.eval("__frot_attr(p, 'id')").unwrap(), "x");
    assert_eq!(
        s.eval("String(__frot_attr(p, 'missing'))").unwrap(),
        "undefined"
    );
    // attrs enumerates an element's [name, value, namespace] entries (the faithful-clone
    // primitive); on a non-element it is the empty list, not an error.
    assert_eq!(
        s.eval("JSON.stringify(__frot_attrs(p))").unwrap(),
        "[[\"id\",\"x\",null],[\"class\",\"a b\",null]]"
    );
    assert_eq!(s.eval("__frot_text(p)").unwrap(), "hi");
    assert_eq!(s.eval("__frot_tag(__frot_parent(p))").unwrap(), "body");
    // p's only child is a text node (the `text` kind arm).
    assert_eq!(
        s.eval("__frot_kind(__frot_children(p)[0])").unwrap(),
        "text"
    );
    // body's children are the element then the comment (the `comment` arm).
    s.eval("globalThis.body = __frot_query(__frot_document, 'body')[0]")
        .unwrap();
    assert_eq!(
        s.eval("JSON.stringify(__frot_children(body).map(__frot_kind))")
            .unwrap(),
        "[\"element\",\"comment\"]"
    );
    // tag / attr / attrs on a non-element node fall to the empty arms.
    assert_eq!(
        s.eval("String(__frot_tag(__frot_children(body)[1]))")
            .unwrap(),
        "undefined"
    );
    assert_eq!(
        s.eval("String(__frot_attr(__frot_children(body)[1], 'x'))")
            .unwrap(),
        "undefined"
    );
    assert_eq!(
        s.eval("__frot_attrs(__frot_children(body)[1]).length")
            .unwrap(),
        "0"
    );
}

#[test]
fn mutations_build_relink_and_detach_nodes() {
    let s = sess("<html><body></body></html>");
    s.eval("globalThis.body = __frot_query(__frot_document, 'body')[0]")
        .unwrap();
    // create_element stores its name; set_attr + insert_child splice it in.
    s.eval("globalThis.d = __frot_create_element('urn:x', 'p', 'Div')")
        .unwrap();
    assert_eq!(s.eval("__frot_ns(d).join()").unwrap(), "urn:x,p");
    assert_eq!(s.eval("__frot_ns(__frot_document).join()").unwrap(), ",");
    s.eval("__frot_set_attr(d, 'x:ID', 'main', 'urn:a')")
        .unwrap();
    s.eval("__frot_insert_child(body, d, null)").unwrap();
    assert_eq!(s.eval("__frot_tag(d)").unwrap(), "Div");
    assert_eq!(s.eval("__frot_attrs(d).join()").unwrap(), "x:ID,main,urn:a");
    // create_text + set_text, then splice under d.
    s.eval("globalThis.t = __frot_create_text('old')").unwrap();
    s.eval("__frot_set_text(t, 'new')").unwrap();
    s.eval("__frot_insert_child(d, t, null)").unwrap();
    assert_eq!(s.eval("__frot_text(d)").unwrap(), "new");
    // remove_attr, then detach unlinks the text (subtree unreachable).
    s.eval("__frot_remove_attr(d, 'x:ID')").unwrap();
    assert_eq!(
        s.eval("String(__frot_attr(d, 'x:ID'))").unwrap(),
        "undefined"
    );
    s.eval("__frot_detach(t)").unwrap();
    assert_eq!(s.eval("__frot_text(d)").unwrap(), "");
    // Fragment parsing returns one fragment node holding the parsed nodes;
    // inserting it moves them and leaves it (and a created one) empty.
    s.eval("globalThis.f = __frot_fragment('<span>a</span><span>b</span>', null)")
        .unwrap();
    assert_eq!(
        s.eval("[__frot_kind(f),__frot_children(f).length,__frot_text(f)].join()")
            .unwrap(),
        "document-fragment,2,ab"
    );
    s.eval("__frot_insert_child(d, f, null)").unwrap();
    assert_eq!(
        s.eval(
            "[__frot_children(f).length,__frot_children(__frot_create_fragment()).length,\
             __frot_insert_child(__frot_document, f, null)].join()"
        )
        .unwrap(),
        "0,0,"
    );
    assert_eq!(s.eval("__frot_text(d)").unwrap(), "ab");
    // A refused insertion answers its reason, [name, message], and moves
    // nothing; so do the questions `replaceChild` and `removeChild` ask first.
    assert_eq!(
        s.eval(
            "[String(__frot_insert_child(d, body, null)),__frot_insert_child(t, d, null),\
                String(__frot_parent(body)===__frot_parent(d)),\
                __frot_replace_refusal(__frot_document, t, __frot_parent(body)),\
                String(__frot_replace_refusal(body, t, d)),\
                __frot_removal_refusal(d, body), String(__frot_removal_refusal(body, d))].join('|')"
        )
        .unwrap(),
        "HierarchyRequestError,The new child is an ancestor of the parent|\
         HierarchyRequestError,Cannot add children to a Text|false|\
         HierarchyRequestError,Cannot insert a Text as a child of a Document|undefined|\
         NotFoundError,The node to be removed is not a child of this node|undefined"
    );
    // Mutations are visible on the one shared document.
    assert_eq!(s.document().find_by_tag("span").len(), 2);
}

#[test]
fn query_scopes_document_and_element_and_rejects_unsupported() {
    let s = sess("<html><body><div id='r'><p>a</p></div><p>b</p></body></html>");
    assert_eq!(
        s.eval("__frot_query(__frot_document, 'p').length").unwrap(),
        "2"
    );
    s.eval("globalThis.r = __frot_query(__frot_document, '#r')[0]")
        .unwrap();
    assert_eq!(s.eval("__frot_query(r, 'p').length").unwrap(), "1");
    // The logical pseudo-classes come through the one selector authority.
    assert_eq!(
        s.eval("__frot_query(__frot_document, 'p:not(#r p), :is(div, i)').length")
            .unwrap(),
        "2"
    );
    // Both selector entrypoints answer undefined for a selector they cannot
    // parse; the prelude throws it as the member's SyntaxError.
    assert_eq!(
        s.eval("[__frot_query(r, 'p:unknown'), __frot_matches(r, ':bogus')].join()")
            .unwrap(),
        ","
    );
}

#[test]
fn console_syscall_appends_level_and_text() {
    let s = sess("<html></html>");
    s.eval("__frot_console('warn', 'hi there')").unwrap();
    let logs = s.console();
    assert_eq!(logs.len(), 1);
    assert_eq!(
        logs[0],
        Log {
            level: "warn".into(),
            text: "hi there".into()
        }
    );
}
