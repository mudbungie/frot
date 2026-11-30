//! Second documents (js.md §17): a document a script makes — `DOMParser`,
//! `parseHTMLUnsafe`, `createHTMLDocument`, `new Document()` — is one more
//! parentless node of the arena, as a fragment or a template's contents is.
//! The views walk from [`Document::ROOT`] and never reach one, nothing in one
//! runs or fetches, and every node records the document it belongs to.

use html5ever::tendril::TendrilSink;
use html5ever::tree_builder::QuirksMode;
use html5ever::ParseOpts;
use markup5ever_rcdom::RcDom;

use super::{Document, NodeId, NodeKind};

impl Document {
    /// A new, empty document: parentless, and its own node document. Nothing
    /// a view reads changes, so the generation does not move.
    pub fn create_document(&mut self) -> NodeId {
        let id = self.push(NodeKind::Document, None);
        self.nodes[id as usize].owner = id;
        id
    }

    /// A detached doctype (`createDocumentType`): its name, public and system
    /// ids.
    pub fn create_doctype(&mut self, ids: [String; 3]) -> NodeId {
        self.generation += 1;
        self.push(NodeKind::Doctype(ids), None)
    }

    /// The node document of `id` — a document's is itself.
    pub fn owner(&self, id: NodeId) -> NodeId {
        self.node(id).owner
    }

    /// The document at the top of `id`'s shadow-including tree, if it is in
    /// one: DOM's "connected", to any document. [`Document::connected`] is
    /// whether that document is the page.
    pub fn tree_doc(&self, id: NodeId) -> Option<NodeId> {
        let mut n = self.tree_root(id);
        while let NodeKind::Shadow(s) = self.node(n).kind {
            n = self.tree_root(s.host);
        }
        matches!(self.node(n).kind, NodeKind::Document).then_some(n)
    }

    /// DOM "adopt": `doc` becomes the node document of `id` and of its
    /// shadow-including descendants; a template's contents go to `doc`'s
    /// template contents owner document instead.
    pub fn adopt(&mut self, id: NodeId, doc: NodeId) {
        self.nodes[id as usize].owner = doc;
        if let Some(c) = self.node(id).content {
            let to = if self.shadow(c).is_some() {
                doc
            } else {
                self.template_doc(doc)
            };
            self.adopt(c, to);
        }
        for k in self.node(id).children.clone() {
            self.adopt(k, doc);
        }
    }

    /// `doc`'s template contents owner document (HTML "appropriate template
    /// contents owner document"): an inert document made the first time one
    /// of `doc`'s templates needs it, whose own is itself.
    pub fn template_doc(&mut self, doc: NodeId) -> NodeId {
        if let Some(&(_, t)) = self.inert.iter().find(|p| p.0 == doc) {
            return t;
        }
        let t = self.create_document();
        self.inert.extend([(doc, t), (t, t)]);
        t
    }

    /// The document whose template contents `doc` owns, if it is such a
    /// document: what it takes its URL and type from.
    pub fn template_source(&self, doc: NodeId) -> Option<NodeId> {
        let found = self.inert.iter().find(|p| p.1 == doc && p.0 != doc);
        found.map(|p| p.0)
    }

    /// Parse `html` into a new document (`DOMParser`, `parseHTMLUnsafe`):
    /// scripting off, so `<noscript>` is markup and no script it holds may
    /// ever run, wherever it is moved; `dsd` admits declarative shadow roots.
    /// Answers the document and whether the parser put it in quirks mode.
    pub fn parse_html_document(&mut self, html: &str, dsd: bool) -> (NodeId, bool) {
        let mut opts = ParseOpts::default();
        opts.tree_builder.scripting_enabled = false;
        let rc = html5ever::parse_document(RcDom::default(), opts).one(html);
        let doc = self.create_document();
        self.absorb_children(&rc.document, doc, dsd);
        self.adopt(doc, doc);
        for id in self.scripts_in(doc) {
            self.start(id);
        }
        (doc, rc.quirks_mode.get() == QuirksMode::Quirks)
    }

    /// Parse `xml` into a new document (`DOMParser`'s XML types). Answers
    /// the document, or `None` when the parser reported the markup not
    /// well-formed — the caller makes Firefox's error document instead.
    pub fn parse_xml_document(&mut self, xml: &str) -> Option<NodeId> {
        let rc = xml5ever::driver::parse_document(RcDom::default(), Default::default()).one(xml);
        if !rc.errors.borrow().is_empty() {
            return None;
        }
        let doc = self.create_document();
        self.absorb_children(&rc.document, doc, false);
        self.adopt(doc, doc);
        for id in self.scripts_in(doc) {
            self.start(id);
        }
        Some(doc)
    }
}

#[cfg(test)]
mod tests;
