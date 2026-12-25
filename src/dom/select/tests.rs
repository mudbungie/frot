//! The arena side of a select (`list.rs`, `pick.rs`) on the paths the
//! Firefox probes (`js/tests/select/`) do not take.

use crate::dom::Document;

fn by_id(doc: &Document, id: &str) -> u32 {
    doc.element_by_id(Document::ROOT, id).unwrap()
}

/// The ids of the selected options of the select `s`.
fn picked(doc: &Document, s: &str) -> Vec<String> {
    let on = doc.selected_options(by_id(doc, s));
    on.iter()
        .map(|&o| doc.element(o).unwrap().attr("id").unwrap().to_owned())
        .collect()
}

#[test]
fn a_multiple_select_lets_each_option_follow_its_attribute() {
    let mut doc =
        Document::parse("<select id=s multiple><option id=a selected><option id=b></select>");
    let b = by_id(&doc, "b");
    doc.set_attr(b, None, "selected", "");
    assert_eq!(picked(&doc, "s"), ["a", "b"]);
    doc.remove_attr(by_id(&doc, "a"), "selected");
    assert_eq!(picked(&doc, "s"), ["b"]);
}

#[test]
fn what_the_list_does_not_hold_leaves_the_select_alone() {
    let html = "<select id=s><option id=a>a<option id=b>b</select><p id=p>";
    let mut doc = Document::parse(html);
    let (s, a, p) = (by_id(&doc, "s"), by_id(&doc, "a"), by_id(&doc, "p"));
    // An option in a datalist in the select is in no list; an element other
    // than the select with `multiple` is nothing to it.
    let list = doc.create_element(crate::dom::Ns::Html, None, "datalist");
    let lone = doc.create_element(crate::dom::Ns::Html, None, "option");
    doc.insert_child(list, lone, None).unwrap();
    doc.insert_child(s, list, None).unwrap();
    doc.set_attr(lone, None, "selected", "");
    doc.set_attr(a, None, "multiple", "");
    assert_eq!(picked(&doc, "s"), ["a"]);
    assert!(doc.selectedness(lone));
    // A text node takes no attribute, and a paragraph's `disabled` touches no select.
    let text = doc.create_text("t");
    doc.insert_child(s, text, None).unwrap();
    doc.set_attr(text, None, "selected", "");
    doc.set_attr(p, None, "disabled", "");
    assert_eq!(picked(&doc, "s"), ["a"]);
}

#[test]
fn an_options_text_value_and_label() {
    let doc = Document::parse("<select><option id=o label=L value=v> x <b>y</b></select>");
    let o = by_id(&doc, "o");
    assert_eq!(
        (doc.option_text(o), doc.option_value(o), doc.option_label(o)),
        ("x y".into(), "v".into(), "L".into())
    );
    // Only an HTML or SVG `<script>` keeps its text out; a MathML one is text.
    let mut doc = doc;
    let math = doc.create_element(crate::dom::Ns::MathMl, None, "script");
    let text = doc.create_text("z");
    doc.insert_child(math, text, None).unwrap();
    doc.insert_child(o, math, None).unwrap();
    assert_eq!(doc.option_text(o), "x yz");
}
