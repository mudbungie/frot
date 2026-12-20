//! The lookups that are not selectors (js.md §22 step 3, §23.1): each one
//! walk below a root, in tree order, testing an element's stored facts, so a
//! name, id or class no selector could spell (`a:k`, `x.y`, `a:b`) is found
//! and nothing a page passes is parsed. A root's descendants only — not a
//! shadow tree it hosts, nor a template's contents.

use super::{Document, Element, NodeId, Ns};

impl Document {
    /// `getElementsByTagName`: the elements whose qualified name is `qname` —
    /// lower-cased first for an HTML element — or all of them for `*`.
    pub fn by_qualified_name(&self, root: NodeId, qname: &str) -> Vec<NodeId> {
        let lower = qname.to_ascii_lowercase();
        self.below(root, &|el| {
            let q = if el.ns == Ns::Html { &lower } else { qname };
            let local = match &el.prefix {
                Some(p) => q.strip_prefix(&**p).and_then(|rest| rest.strip_prefix(':')),
                None => Some(q),
            };
            qname == "*" || local == Some(&el.name)
        })
    }

    /// `getElementsByTagNameNS`: the elements of namespace `ns` (`None` for
    /// none) and local name `local`, compared exactly; `*` is any.
    pub fn by_local_name(&self, root: NodeId, ns: Option<&str>, local: &str) -> Vec<NodeId> {
        self.below(root, &|el| {
            (ns == Some("*") || el.ns.uri() == ns) && (local == "*" || el.name == local)
        })
    }

    /// `getElementById`: the first element whose `id` is `id`, exactly. An
    /// empty `id` attribute is no ID (DOM §4.9), so `""` finds nothing.
    pub fn element_by_id(&self, root: NodeId, id: &str) -> Option<NodeId> {
        let found = self.below(root, &|el| !id.is_empty() && el.attr("id") == Some(id));
        found.first().copied()
    }

    /// `getElementsByClassName`: the elements whose classes include every
    /// whitespace-separated token of `names`; none for no token.
    pub fn by_class(&self, root: NodeId, names: &str) -> Vec<NodeId> {
        let want: Vec<&str> = names.split_ascii_whitespace().collect();
        self.below(root, &|el| {
            !want.is_empty() && want.iter().all(|w| el.classes().any(|c| c == *w))
        })
    }

    /// `getElementsByName`: the HTML elements whose `name` is `name`,
    /// exactly; `""` finds nothing (measured, Firefox 153.0esr).
    pub fn by_name(&self, root: NodeId, name: &str) -> Vec<NodeId> {
        self.below(root, &|el| {
            el.ns == Ns::Html && !name.is_empty() && el.attr("name") == Some(name)
        })
    }

    fn below(&self, root: NodeId, keep: &dyn Fn(&Element) -> bool) -> Vec<NodeId> {
        let mut out = Vec::new();
        for &c in &self.node(root).children {
            if self.element(c).is_some_and(keep) {
                out.push(c);
            }
            out.extend(self.below(c, keep));
        }
        out
    }
}

#[cfg(test)]
#[path = "lookup_tests.rs"]
mod tests;
