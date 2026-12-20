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
