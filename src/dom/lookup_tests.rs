//! The lookups match stored facts, not selector syntax (`bl-6daa`).

use super::super::Document;

#[test]
fn an_id_or_a_class_is_matched_as_written() {
    let doc = Document::parse(
        "<div id='x.y' class='a:b c'><p id='dup' class='c d'></p><i id='' class='C'></i></div>\
         <b id='dup' class='c'></b>",
    );
    let root = Document::ROOT;
    let (div, p) = (doc.find_by_tag("div")[0], doc.find_by_tag("p")[0]);
    assert_eq!(doc.element_by_id(root, "x.y"), Some(div));
    assert_eq!(doc.element_by_id(root, "dup"), Some(p));
    assert_eq!(doc.element_by_id(root, "X.Y"), None);
    assert_eq!(doc.element_by_id(root, ""), None);
    assert_eq!(doc.element_by_id(div, "x.y"), None);
    assert_eq!(doc.by_class(root, "a:b"), [div]);
    assert_eq!(doc.by_class(root, " c\n a:b "), [div]);
    assert_eq!(doc.by_class(root, "c").len(), 3);
    assert_eq!(doc.by_class(div, "c"), [p]);
    assert_eq!(doc.by_class(root, "C").len(), 1);
    assert!(doc.by_class(root, " \t").is_empty());
}

#[test]
fn a_name_is_matched_as_written_among_html_elements() {
    let doc = Document::parse(
        "<input name='a\"b'><p name='x\\y'></p><i name=''></i><b name='N'></b>\
         <svg><circle name='N'></circle></svg>",
    );
    let root = Document::ROOT;
    assert_eq!(doc.by_name(root, "a\"b"), doc.find_by_tag("input"));
    assert_eq!(doc.by_name(root, "x\\y"), doc.find_by_tag("p"));
    assert_eq!(doc.by_name(root, "N"), doc.find_by_tag("b"));
    assert!(doc.by_name(root, "n").is_empty());
    assert!(doc.by_name(root, "").is_empty());
}

/// The ids (`id` attributes, or tag names) of what `name` names on `host`.
fn named(doc: &Document, host: u32, name: &str, window: bool) -> Vec<String> {
    let label = |n: u32| {
        let el = doc.element(n).unwrap();
        el.attr("id").unwrap_or(&el.name).to_string()
    };
    doc.named(host, name, window)
        .into_iter()
        .map(label)
        .collect()
}

#[test]
fn a_document_names_forms_embeds_frames_objects_and_named_images() {
    let doc = Document::parse(
        "<form name=a id=f></form><embed name=a id=e><iframe name=a id=i></iframe>\
         <img name=a id=g><img id=a name=other><img id=a><object id=a></object>\
         <input name=a><p id=a></p><a name=a></a><svg><image name=a></image></svg>\
         <img name='' id=''><template><img name=a id=t></template>",
    );
    let root = Document::ROOT;
    assert_eq!(
        named(&doc, root, "a", false),
        ["f", "e", "i", "g", "a", "a"]
    );
    assert_eq!(named(&doc, root, "other", false), ["a"]);
    assert_eq!(named(&doc, root, "f", false), [] as [&str; 0]);
    assert_eq!(named(&doc, root, "", false), [] as [&str; 0]);
    assert_eq!(named(&doc, root, "A", false), [] as [&str; 0]);
}

#[test]
fn a_window_answers_a_frame_then_an_id_then_its_document() {
    let doc = Document::parse(
        "<img name=x><p id=x class=first></p><i id=x></i><iframe name=fr id=x></iframe>\
         <img name=two id=i1><img name=two id=i2><b id=fr></b><svg id=s></svg>",
    );
    let root = Document::ROOT;
    // A frame by name beats an element with that id; an id beats a name; the
    // first of several ids is the one.
    assert_eq!(named(&doc, root, "fr", true), ["x"]);
    assert_eq!(doc.named(root, "x", true), doc.find_by_tag("p"));
    assert_eq!(named(&doc, root, "two", true), ["i1", "i2"]);
    assert_eq!(named(&doc, root, "s", true), ["s"]);
    assert_eq!(named(&doc, root, "nope", true), [] as [&str; 0]);
    assert_eq!(named(&doc, root, "", true), [] as [&str; 0]);
}

#[test]
fn a_form_names_its_listed_controls_then_its_images() {
    let doc = Document::parse(
        "<form id=f><input id=a><input name=a id=second><input type=IMAGE name=im>\
         <img name=pic id=p1><img id=a><label id=lb></label><select name=7 id=sel></select>\
         <fieldset name=fs id=fset></fieldset></form><input form=f name=out id=o>\
         <form id=g><input name=a id=other></form>",
    );
    let f = doc.element_by_id(Document::ROOT, "f").unwrap();
    assert_eq!(named(&doc, f, "a", false), ["a", "second"]);
    assert_eq!(named(&doc, f, "pic", false), ["p1"]);
    assert_eq!(named(&doc, f, "out", false), ["o"]);
    assert_eq!(named(&doc, f, "fs", false), ["fset"]);
    for none in ["im", "lb", "other", "", "7", "01", "+1"] {
        assert_eq!(named(&doc, f, none, false), [] as [&str; 0], "{none}");
    }
    // An index is a position among the controls, never a name.
    assert_eq!(named(&doc, f, "0", false), ["a"]);
    assert_eq!(named(&doc, f, "2", false), ["sel"]);
    assert_eq!(named(&doc, f, "4", false), ["o"]);
    // A detached form answers from its own subtree.
    let mut doc = doc;
    doc.detach(f);
    assert_eq!(named(&doc, f, "a", false), ["a", "second"]);
    assert_eq!(named(&doc, f, "out", false), [] as [&str; 0]);
}
