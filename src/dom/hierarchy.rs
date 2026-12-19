//! Which insertions the tree refuses (`bl-196a`): the DOM's "ensure
//! pre-insertion validity", restricted to the node kinds the arena has.
//!
//! One pure question, [`Document::refusal`], with one caller in the arena —
//! [`Document::insert_child`], which asks it before it relinks anything — and
//! one in the syscall table, for `replaceChild`, whose validity is judged with
//! the node being replaced set aside. The answer is a [`Refusal`]: the
//! DOMException's name and the words Firefox 153.0esr puts after
//! `Node.appendChild: ` (measured, identity.md §3.21), so the prelude adds the
//! method name and nothing else.
//!
//! The rules, in the order the binary applies them:
//!
//! 1. Only a document, an element or a fragment takes children.
//! 2. A node is never inserted under itself or its own descendant — the rule
//!    that keeps the arena a tree, so every walk terminates.
//! 3. The reference — the sibling to insert before, the child to replace — is
//!    a child of the parent ([`Document::not_child`], `NotFoundError`; the
//!    one precondition `removeChild` has too, `bl-140d`).
//! 4. A document is nobody's child; a doctype is a child of a document only;
//!    text is not a child of a document.
//! 5. A document holds at most one element and at most one doctype, the
//!    doctype first. A node already there counts: re-appending the document
//!    element is refused, as it is in the binary.
//!
//! Inserting a fragment inserts its children (`bl-de06`), so rules 3 and 4 are
//! asked of them: a fragment holding text, or two elements, is refused by a
//! document as that text or that second element would be.

use super::{Document, NodeId, NodeKind};

/// A refused tree mutation: the DOMException's name, and Firefox's words after
/// `Node.<method>: `.
pub type Refusal = (&'static str, String);

fn hierarchy(why: impl Into<String>) -> Option<Refusal> {
    Some(("HierarchyRequestError", why.into()))
}

impl Document {
    /// Why `child` may not become a child of `parent` before `before` (`None`
    /// appends), or `None` when it may. `replacing` names a child of `parent`
    /// that the insertion takes the place of: it is not counted, and its
    /// position is the insertion point.
    pub fn refusal(
        &self,
        parent: NodeId,
        child: NodeId,
        before: Option<NodeId>,
        replacing: Option<NodeId>,
    ) -> Option<Refusal> {
        let into = &self.node(parent).kind;
        let in_document = matches!(into, NodeKind::Document);
        if !in_document
            && !matches!(
                into,
                NodeKind::Element(_) | NodeKind::Fragment | NodeKind::Shadow(_)
            )
        {
            return hierarchy(format!("Cannot add children to a {}", interface(into)));
        }
        // Host-including: a host is never put inside its own shadow tree.
        let up = |&a: &NodeId| match self.node(a).kind {
            NodeKind::Shadow(s) => Some(s.host),
            _ => self.node(a).parent,
        };
        if std::iter::successors(Some(parent), up).any(|a| a == child) {
            return hierarchy("The new child is an ancestor of the parent");
        }
        let reference = match replacing {
            Some(r) => Some((r, "Child to be replaced")),
            None => before.map(|r| (r, "Child to insert before")),
        };
        if let Some(no) = reference.and_then(|(r, what)| self.not_child(parent, r, what)) {
            return Some(no);
        }
        let kind = &self.node(child).kind;
        match kind {
            NodeKind::Document => return hierarchy("May not add a Document as a child"),
            NodeKind::Doctype(_) if !in_document => return hierarchy(misplaced(kind, into)),
            _ if !in_document => return None,
            _ => {}
        }
        // What the insertion adds to the document: the node, or a fragment's
        // children in its place.
        let single = [child];
        let moved: &[NodeId] = match kind {
            NodeKind::Fragment | NodeKind::Shadow(_) => &self.node(child).children,
            _ => &single,
        };
        let is = |k: NodeId, element: bool| match self.node(k).kind {
            NodeKind::Element(_) => element,
            NodeKind::Doctype(_) => !element,
            _ => false,
        };
        if let Some(&text) = moved
            .iter()
            .find(|&&m| matches!(self.node(m).kind, NodeKind::Text(_)))
        {
            return hierarchy(misplaced(&self.node(text).kind, into));
        }
        let kids = &self.node(parent).children;
        let at = reference
            .and_then(|(r, _)| kids.iter().position(|&k| k == r))
            .unwrap_or(kids.len());
        // Whether `range` already holds an element (`element`) or a doctype.
        let has = |range: &[NodeId], element: bool| {
            range
                .iter()
                .any(|&k| Some(k) != replacing && is(k, element))
        };
        let elements = moved.iter().filter(|&&m| is(m, true)).count();
        let doctype = moved.iter().any(|&m| is(m, false));
        if elements > 1 || (elements == 1 && has(kids, true)) {
            hierarchy("Cannot have more than one Element child of a Document")
        } else if elements == 1 && has(&kids[at..], false) {
            hierarchy("Cannot insert a root element before the doctype")
        } else if doctype && has(kids, false) {
            hierarchy("Cannot have more than one DocumentType child of a Document")
        } else if doctype && has(&kids[..at], true) {
            hierarchy("Cannot have a DocumentType node after the root element")
        } else {
            None
        }
    }

    /// The DOM's one precondition on a node a mutation names in `parent`: it
    /// is a child of `parent`, else `NotFoundError` — "`what` is not a child of
    /// this node". `insertBefore`'s reference, `replaceChild`'s old child
    /// (both through [`Document::refusal`]) and `removeChild`'s argument.
    pub fn not_child(&self, parent: NodeId, node: NodeId, what: &str) -> Option<Refusal> {
        (self.node(node).parent != Some(parent)).then(|| {
            (
                "NotFoundError",
                format!("{what} is not a child of this node"),
            )
        })
    }
}

fn misplaced(child: &NodeKind, parent: &NodeKind) -> String {
    let (child, parent) = (interface(child), interface(parent));
    format!(
        "Cannot insert a {child} as a child of a{} {parent}",
        article(parent)
    )
}

/// `a Document`, `an Element`.
fn article(name: &str) -> &'static str {
    if name.starts_with('E') {
        "n"
    } else {
        ""
    }
}

/// The interface name the binary's messages use for a node kind.
fn interface(kind: &NodeKind) -> &'static str {
    match kind {
        NodeKind::Document => "Document",
        NodeKind::Fragment | NodeKind::Shadow(_) => "DocumentFragment",
        NodeKind::Element(_) => "Element",
        NodeKind::Text(_) => "Text",
        NodeKind::Comment(_) => "Comment",
        NodeKind::Doctype(_) => "DocumentType",
    }
}

#[cfg(test)]
#[path = "hierarchy_tests.rs"]
mod tests;
