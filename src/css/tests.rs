use super::*;
use crate::dom::Document;

#[test]
fn defaults_are_rendered_visible_and_contentless() {
    let cs = ComputedStyle::default();
    // Default display is Inline (never None): a default node reports rendered.
    assert_eq!(cs.display, Display::Inline);
    assert_eq!(Display::default(), Display::Inline);
    assert_eq!(cs.visibility, Visibility::Visible);
    assert_eq!(Visibility::default(), Visibility::Visible);
    assert_eq!(cs.before, None);
    assert_eq!(cs.after, None);
    // Flex defaults: no reorder, row main axis.
    assert_eq!(cs.order, 0);
    assert_eq!(cs.flex_direction, FlexDirection::Row);
    assert_eq!(FlexDirection::default(), FlexDirection::Row);
}

#[test]
fn flex_direction_parse_maps_keywords_and_coerces_the_rest() {
    assert_eq!(FlexDirection::parse("row"), FlexDirection::Row);
    assert_eq!(
        FlexDirection::parse("row-reverse"),
        FlexDirection::RowReverse
    );
    assert_eq!(FlexDirection::parse("column"), FlexDirection::Column);
    assert_eq!(
        FlexDirection::parse("column-reverse"),
        FlexDirection::ColumnReverse
    );
    // Case-insensitive and trimmed.
    assert_eq!(
        FlexDirection::parse("  COLUMN-Reverse "),
        FlexDirection::ColumnReverse
    );
    // Any unknown value coerces to Row.
    assert_eq!(FlexDirection::parse("wat"), FlexDirection::Row);
}

#[test]
fn accessors_expose_the_computed_table() {
    let doc = Document::parse(
        "<style>p{display:none}q{visibility:hidden}r::before{content:'x'}</style>\
         <p>1</p><q>2</q><r>3</r><s>4</s>",
    );
    let s = compute(&doc);
    let id = |t| *doc.find_by_tag(t).first().unwrap();
    assert!(s.display_none(id("p")));
    // display_none is the derived `display == None` query.
    assert_eq!(s.display(id("p")), Display::None);
    assert_eq!(s.visibility(id("q")), Visibility::Hidden);
    assert_eq!(s.before(id("r")), Some("x"));
    assert_eq!(s.after(id("r")), None);
    // an untouched element carries the default ComputedStyle.
    assert_eq!(s.get(id("s")), &ComputedStyle::default());
}

/// The table as `--out text` consumes it: a `display:none` subtree is gone and
/// `::before`/`::after` are inline text. Asserted through the view the caller
/// actually gets, since the cascade owns no traversal of its own.
#[test]
fn display_none_and_generated_content_reach_the_rendered_text() {
    let doc = Document::parse(
        "<style>p::before{content:'['}p::after{content:']'}q{display:none}</style>\
         <div><!--c--><p>hi</p><q>skip</q>tail</div>",
    );
    let s = compute(&doc);
    assert_eq!(crate::views::text::text(&doc, Some(&s)), "[hi]\ntail");
    // Without the table the suppressed element speaks and the pseudo-content
    // is absent — so the assertion above is the cascade's doing, not the view's.
    assert_eq!(crate::views::text::text(&doc, None), "hi\nskiptail");
}

/// Generated content lands in the table with its CSS escapes decoded — the
/// python.org icon-font case (`.icon-download:before{content:"\e609"}` is one
/// private-use glyph, not the literal text `e609`), one assertion per escape
/// class.
#[test]
fn generated_content_decodes_css_escapes() {
    let doc = Document::parse(
        r#"<style>
             .icon-download::before { content: "\e609" }
             .dash::before          { content: "\2014 " }
             .quote::before         { content: "\"q\"" }
             .cont::before          { content: "a\
b" }
             .nul::before           { content: "\0" }
           </style>
           <span class="icon-download">Download</span><span class="dash">D</span>
           <span class="quote">Q</span><span class="cont">C</span>
           <span class="nul">N</span>"#,
    );
    let s = compute(&doc);
    let before = |i| s.before(doc.find_by_tag("span")[i]).map(str::to_string);
    assert_eq!(before(0).as_deref(), Some("\u{e609}"));
    // The space after `\2014` terminates the escape and is consumed with it.
    assert_eq!(before(1).as_deref(), Some("—"));
    assert_eq!(before(2).as_deref(), Some("\"q\""));
    assert_eq!(before(3).as_deref(), Some("ab"));
    assert_eq!(before(4).as_deref(), Some("\u{fffd}"));
    // …and out through the view, where each glyph precedes its element's text.
    assert!(crate::views::text::text(&doc, Some(&s)).starts_with("\u{e609}Download—D"));
}

/// `Display::of`: the cascade's answer where there is one, the tag's own
/// block-or-inline where there is not.
#[test]
fn the_box_of_an_element_needs_no_cascade() {
    let doc = Document::parse("<div style='display:inline'>d</div><span>s</span>");
    let styles = compute(&doc);
    let div = doc.find_by_tag("div")[0];
    let span = doc.find_by_tag("span")[0];
    assert_eq!(Display::of(Some(&styles), div, "div"), Display::Inline);
    assert_eq!(Display::of(None, div, "div"), Display::Block);
    assert_eq!(Display::of(None, span, "span"), Display::Inline);
}

/// `bl-346e`, Chrome 158: a box out of flow computes a block-level display —
/// an element and a pseudo-element alike — and `display:none` still wins.
#[test]
fn an_out_of_flow_box_is_blockified() {
    let doc = Document::parse(
        "<style>i::after{content:'a';position:absolute} b::before{content:'b';display:flex}\
         u::before{content:'u';display:inline-flex;float:left} s{position:absolute!important}</style>\
         <span style='position:absolute'>1</span><span style='position:FIXED'>2</span>\
         <span style='float:left'>3</span><span style='float:inline-end;display:inline-flex'>4</span>\
         <span style='position:relative'>5</span><span style='float:none'>6</span>\
         <span style='position:absolute;display:none'>7</span><span style='display:inline-block;float:right'>8</span>\
         <i>i</i><b>b</b><u>u</u><s style='position:static'>s</s>",
    );
    let styles = compute(&doc);
    let spans = doc.find_by_tag("span");
    let got: Vec<(Display, bool)> = spans
        .iter()
        .map(|&s| (styles.display(s), styles.out_of_flow(s)))
        .collect();
    assert_eq!(
        got,
        [
            (Display::Block, true),
            (Display::Block, true),
            (Display::Block, true),
            (Display::Flex, true),
            (Display::Inline, false),
            (Display::Inline, false),
            (Display::None, true),
            (Display::Block, true),
        ]
    );
    let one = |tag: &str| doc.find_by_tag(tag)[0];
    assert_eq!(styles.after_display(one("i")), Display::Block);
    assert_eq!(styles.before_display(one("i")), Display::Inline);
    assert_eq!(styles.before_display(one("b")), Display::Flex);
    assert_eq!(styles.before_display(one("u")), Display::Flex);
    assert_eq!(styles.display(one("s")), Display::Block);
    assert!(Display::Flex.block_level() && !Display::InlineBlock.block_level());
    assert_eq!(Display::InlineTable.blockified(true), Display::Table);
    assert_eq!(Display::InlineTable.blockified(false), Display::InlineTable);
    let t = Document::parse("<table></table><p style='float:left;position:absolute'></p>");
    let styles = compute(&t);
    assert_eq!(styles.display(t.find_by_tag("table")[0]), Display::Table);
    assert!(styles.position(t.find_by_tag("p")[0]).absolute());
}

/// `bl-a111`: `position` is a computed keyword, not a lump. A value Firefox
/// 153 drops as invalid leaves the valid one it would have beaten, `inherit`
/// is the parent's — for the box's `display` too — and a pseudo-element's
/// parent is its element.
#[test]
fn position_is_computed_and_what_a_box_contains_is_derived() {
    let doc = Document::parse(
        "<style>i::before{content:'x';position:inherit}</style>\
         <div style='position:absolute'><span style='position:inherit'>1</span></div>\
         <i style='position:fixed;position:bogus'>2</i><b style='will-change:position'>3</b>\
         <u style='filter:blur(1px);position:sticky'>4</u><s style='transform:scale(2)'>5</s>",
    );
    let styles = compute(&doc);
    let one = |tag: &str| doc.find_by_tag(tag)[0];
    let got =
        ["span", "i", "b", "u", "s"].map(|t| (styles.position(one(t)), styles.containing(one(t))));
    assert_eq!(
        got,
        [
            (Position::Absolute, Containing::Absolute),
            (Position::Fixed, Containing::Absolute),
            (Position::Static, Containing::Absolute),
            (Position::Sticky, Containing::Fixed),
            (Position::Static, Containing::None),
        ]
    );
    assert_eq!(styles.display(one("span")), Display::Block);
    assert_eq!(styles.before_display(one("i")), Display::Block);
    assert!(styles.out_of_flow(one("span")) && !styles.out_of_flow(one("u")));
}
