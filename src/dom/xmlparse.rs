//! The XML parser, keeping namespace declarations (js.md §22). xml5ever's
//! tree builder consumes `xmlns` and `xmlns:p` attributes while it resolves
//! names, so the elements it makes carry none; Firefox keeps each as an
//! attribute in the xmlns namespace. A token sink in front of the builder
//! sees every start tag first and keeps its declarations; once the tree is
//! built, each element, in document order, gets its own back. They come
//! first, in the order written: xml5ever's tokenizer moves every
//! declaration to the front of its tag (reversed), so where one stood among
//! the other attributes is lost before any sink sees it (js.md §22.3).

use std::cell::RefCell;

use html5ever::tendril::StrTendril;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use xml5ever::buffer_queue::BufferQueue;
use xml5ever::tokenizer::{ProcessResult, TagKind, Token, TokenSink, XmlTokenizer};
use xml5ever::tree_builder::{TreeSink, XmlTreeBuilder};
use xml5ever::{ns, Attribute, QualName, TokenizerResult};

struct Keeper<S> {
    builder: S,
    tags: RefCell<Vec<Vec<Attribute>>>,
}

impl<S: TokenSink> TokenSink for Keeper<S> {
    type Handle = S::Handle;

    fn process_token(&self, token: Token) -> ProcessResult<S::Handle> {
        if let Token::Tag(tag) = &token {
            if matches!(tag.kind, TagKind::StartTag | TagKind::EmptyTag) {
                let kept = tag.attrs.iter().rev().filter(|a| {
                    a.name.prefix.as_deref() == Some("xmlns") || &*a.name.local == "xmlns"
                });
                let kept = kept.map(|a| Attribute {
                    name: QualName::new(a.name.prefix.clone(), ns!(xmlns), a.name.local.clone()),
                    value: a.value.clone(),
                });
                self.tags.borrow_mut().push(kept.collect());
            }
        }
        self.builder.process_token(token)
    }

    fn end(&self) {
        self.builder.end()
    }
}

/// Give each element under `h`, in document order, the next tag's
/// declarations back.
fn restore(h: &Handle, tags: &mut std::vec::IntoIter<Vec<Attribute>>) {
    for k in h.children.borrow().iter() {
        if let NodeData::Element { attrs, .. } = &k.data {
            attrs
                .borrow_mut()
                .splice(0..0, tags.next().into_iter().flatten());
        }
        restore(k, tags);
    }
}

/// Parse `xml` as xml5ever does, each element keeping the declarations
/// written on it.
pub(super) fn parse(xml: &str) -> RcDom {
    let builder = XmlTreeBuilder::new(RcDom::default(), Default::default());
    let keeper = Keeper {
        builder,
        tags: RefCell::default(),
    };
    let tok = XmlTokenizer::new(keeper, Default::default());
    let input = BufferQueue::default();
    input.push_back(StrTendril::from(xml));
    while let TokenizerResult::Script(_) = tok.feed(&input) {}
    tok.end();
    let Keeper { builder, tags } = tok.sink;
    let rc = builder.sink.finish();
    restore(&rc.document, &mut tags.into_inner().into_iter());
    rc
}
