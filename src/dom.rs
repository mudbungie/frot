//! Thin DOM facade over `html5ever` + `markup5ever_rcdom`.
//!
//! The rest of the crate consumes this module's [`Document`] without ever
//! touching `markup5ever`/`rcdom` types directly. That lets us swap the
//! parser/storage later (e.g. arena-allocated nodes for `--css` side tables)
//! without rewriting every view.

pub type NodeId = u32;

pub use ns::Ns;

/// An attribute: its qualified name exactly as whatever made it gave it —
/// the name it is found by — and its namespace, `None` for none (js.md §22).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Attr {
    pub ns: Option<Box<str>>,
    pub name: String,
    pub value: String,
}

/// An element: its namespace, prefix and local name exactly as whatever made
/// it gave them (js.md §22) — nothing here lower-cases — and its attributes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Element {
    pub ns: Ns,
    pub prefix: Option<Box<str>>,
    pub name: String,
    pub attrs: Vec<Attr>,
}

impl Element {
    /// The value of the attribute of this qualified name that has a
    /// namespace: `xlink:href`, `xml:lang`. An HTML element's attribute of
    /// that spelling has none, and is not it.
    pub fn attr_ns(&self, name: &str) -> Option<&str> {
        let found = self.attrs.iter().find(|a| a.name == name && a.ns.is_some());
        found.map(|a| a.value.as_str())
    }

    /// The link target: `href`, else SVG's older `xlink:href`.
    pub fn href(&self) -> Option<&str> {
        self.attr("href").or_else(|| self.attr_ns("xlink:href"))
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|a| a.name == name)
            .map(|a| a.value.as_str())
    }

    /// The `class` attribute's tokens, split on ASCII whitespace only (a
    /// no-break space is part of a class; Firefox 153.0esr, `bl-e039`): what a
    /// class selector and `getElementsByClassName` match.
    pub fn classes(&self) -> std::str::SplitAsciiWhitespace<'_> {
        self.attr("class")
            .unwrap_or_default()
            .split_ascii_whitespace()
    }

    /// The HTML `hidden` attribute — the single home of the UA rule
    /// `[hidden]:not([hidden=until-found i]) { display: none }` (HTML
    /// §15.3.1), on an HTML element only. *Presence* is the fact (`hidden=""`
    /// and `hidden="false"` are not rendered), save for `until-found`, in any
    /// case, which keeps the box ([`Element::until_found`]). Three consumers
    /// keep it honest and cannot drift: the CSS cascade's UA-implicit
    /// `display` step (`css::computed`), which routes it on to `--css` text,
    /// the AX tree and geometry, focusability (`css::focus`), and the needs
    /// detector's non-content skip (`needs::not_rendered`), which has no
    /// cascade to consult without `--css`. [`Document::concealed`] is the
    /// structural half of the same question — hidden for what the *parent* is.
    pub fn hidden(&self) -> bool {
        self.hidden_attr().is_some() && !self.until_found()
    }

    /// `hidden=until-found`: the UA rule `[hidden=until-found i] {
    /// content-visibility: hidden }` — the element keeps its box and its
    /// contents are skipped, which [`Document::concealed`] answers (Firefox
    /// 153.0esr, `bl-e2a5`).
    pub fn until_found(&self) -> bool {
        self.hidden_attr()
            .is_some_and(|v| v.eq_ignore_ascii_case("until-found"))
    }

    fn hidden_attr(&self) -> Option<&str> {
        self.attr("hidden").filter(|_| self.ns == Ns::Html)
    }

    /// `<input type=hidden>` — the other half of the same UA "hidden elements"
    /// block (HTML §15.3.1), and the one declaration in it marked
    /// `!important`, so unlike [`Element::hidden`] no author rule can render
    /// it. Kept a distinct predicate for exactly that reason: same rule, two
    /// origins. The AX side is separate and stays separate — the HTML-AAM gives
    /// `type=hidden` *no role* (`ax::role`), which is what removes it from
    /// `--out ax` when no styles are computed at all.
    pub fn hidden_input(&self) -> bool {
        self.name == "input"
            && self
                .attr("type")
                .is_some_and(|t| t.eq_ignore_ascii_case("hidden"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    /// A document: a node with no parent whose children are its top-level
    /// nodes. [`Document::ROOT`] is the page's; any other is a second document
    /// a script made (js.md §17) — inert, and never reached by the views.
    Document,
    /// A document fragment: a parentless holder of nodes. It is never a child
    /// — inserting one moves its children instead ([`Document::insert_child`]).
    Fragment,
    Element(Element),
    Text(String),
    Comment(String),
    /// `<!DOCTYPE name PUBLIC "public" "system">`: what `DocumentType`'s
    /// `name`, `publicId` and `systemId` read (each '' when absent).
    Doctype([String; 3]),
    /// A shadow root: a fragment its host owns (js.md §15, [`shadow`]).
    Shadow(shadow::Shadow),
}

#[derive(Debug, Clone)]
pub struct NodeEntry {
    pub kind: NodeKind,
    pub children: Vec<NodeId>,
    pub parent: Option<NodeId>,
    /// The one fragment an element owns outside its child list: a
    /// `<template>`'s contents or a host's shadow root (js.md §15) — never
    /// both, since no template can host one. It is not a child — `walk`,
    /// selectors and `textContent` never enter it — and its own top-level
    /// nodes have it as their parent.
    pub content: Option<NodeId>,
    /// The node's document (DOM "node document", js.md §17): the page's
    /// unless a script made or moved it into another; a document is its own.
    pub owner: NodeId,
}

#[derive(Debug, Clone, Copy)]
pub enum WalkEvent {
    Enter(NodeId),
    Exit(NodeId),
}

/// The arena. Node [`Document::ROOT`] is the document node; every other entry
/// is reachable from it or detached (parentless). The document's top-level
/// nodes are that node's children — one list, so "the roots" and "the
/// document's children" cannot drift (`bl-196a`).
#[derive(Debug, Clone)]
pub struct Document {
    nodes: Vec<NodeEntry>,
    /// Bumped by every §2 mutation op (see [`mutate`]). Per-generation
    /// `Styles`/`Layout` caches downstream invalidate when it changes; a freshly
    /// parsed document sits at generation 0.
    generation: u64,
    /// The fragment of the document's URL, as written (still
    /// percent-encoded): what [`Document::target`] resolves. `None` for a URL
    /// with no `#`.
    fragment: Option<String>,
    /// What scripts did to the page that leaves no mark in the tree: focus,
    /// the top layer ([`live::Live`]).
    live: live::Live,
    /// Each document's template contents owner document, made on first need
    /// (js.md §17), and each of those its own: `(document, owner)` pairs.
    inert: Vec<(NodeId, NodeId)>,
}

/// The empty document: the document node alone.
impl Default for Document {
    fn default() -> Self {
        Document {
            nodes: vec![NodeEntry {
                kind: NodeKind::Document,
                children: Vec::new(),
                parent: None,
                content: None,
                owner: Self::ROOT,
            }],
            generation: 0,
            fragment: None,
            live: live::Live::default(),
            inert: Vec::new(),
        }
    }
}

impl Document {
    /// The document node's id. It is entry 0 of every arena, so a view that
    /// walks [`Document::roots`] never meets it and a parent chain ends on it.
    pub const ROOT: NodeId = 0;

    /// The document's top-level nodes: the document node's children.
    pub fn roots(&self) -> &[NodeId] {
        &self.nodes[Self::ROOT as usize].children
    }

    pub fn node(&self, id: NodeId) -> &NodeEntry {
        &self.nodes[id as usize]
    }

    /// The arena's size, the document node included — the length every
    /// `NodeId`-keyed side table is built to.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn walk(&self, start: Option<NodeId>, f: &mut dyn FnMut(WalkEvent, &NodeEntry)) {
        let starts: Vec<NodeId> = match start {
            Some(id) => vec![id],
            None => self.roots().to_vec(),
        };
        for id in starts {
            self.walk_node(id, f);
        }
    }

    fn walk_node(&self, id: NodeId, f: &mut dyn FnMut(WalkEvent, &NodeEntry)) {
        let entry = &self.nodes[id as usize];
        f(WalkEvent::Enter(id), entry);
        let kids = entry.children.clone();
        for c in kids {
            self.walk_node(c, f);
        }
        f(WalkEvent::Exit(id), &self.nodes[id as usize]);
    }

    pub fn find_by_tag(&self, name: &str) -> Vec<NodeId> {
        let mut out = Vec::new();
        self.walk(None, &mut |ev, entry| {
            if let WalkEvent::Enter(id) = ev {
                if let NodeKind::Element(e) = &entry.kind {
                    if e.name == name {
                        out.push(id);
                    }
                }
            }
        });
        out
    }

    /// The DOM's `textContent` (DOM §4.4): for a **comment** its own data, for
    /// anything else the concatenated text of its Text descendants — comments
    /// among them contributing nothing, which is why a comment asked about
    /// itself needs the first arm. Without it a comment reads as `''` through
    /// every JS door onto it (`textContent`, `nodeValue`, `data`) and the
    /// markup serializer emits `<!---->`, deleting the one thing the node is.
    pub fn text_content(&self, id: NodeId) -> String {
        if let NodeKind::Comment(c) = &self.node(id).kind {
            return c.clone();
        }
        let mut s = String::new();
        self.walk(Some(id), &mut |ev, entry| {
            if let WalkEvent::Enter(_) = ev {
                if let NodeKind::Text(t) = &entry.kind {
                    s.push_str(t);
                }
            }
        });
        s
    }

    /// Append a node with no children to the arena and return its id.
    fn push(&mut self, kind: NodeKind, parent: Option<NodeId>) -> NodeId {
        let id = self.nodes.len() as NodeId;
        self.nodes.push(NodeEntry {
            kind,
            children: Vec::new(),
            parent,
            content: None,
            owner: Self::ROOT,
        });
        id
    }
}

mod conceal;
mod custom;
mod flat;
mod form;
mod hierarchy;
pub mod live;
mod lookup;
mod mutate;
mod ns;
mod owner;
mod parse;
mod pseudo;
mod select;
pub mod shadow;
mod target;
mod xmlparse;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod concealed_tests;
