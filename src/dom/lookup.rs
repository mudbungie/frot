//! The lookups that are not selectors (js.md §22 step 3, §23.1): each one
//! walk below a root, in tree order, testing an element's stored facts, so a
//! name, id or class no selector could spell (`a:k`, `x.y`, `a:b`) is found
//! and nothing a page passes is parsed. A root's descendants only — not a
//! shadow tree it hosts, nor a template's contents. Named properties
//! (js.md §25) are the same kind of question, so [`Document::named`] is here.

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

    /// A host's named property (js.md §25.1, each rule measured on Firefox
    /// 153): the elements the name `name` names on `host` — a form, or else a
    /// document — in tree order; `window` asks as that document's window.
    /// Several mean a collection, none that there is no such property.
    pub fn named(&self, host: NodeId, name: &str, window: bool) -> Vec<NodeId> {
        let has = |el: &Element, attr: &str| !name.is_empty() && el.attr(attr) == Some(name);
        let either = |el: &Element| has(el, "id") || has(el, "name");
        if self.element(host).is_some_and(|el| el.name == "form") {
            // A form: an index is the listed control at that position and
            // never a name; else the controls with that id or name; else,
            // none having it, the form's images.
            let owned = |keep: &dyn Fn(&Element) -> bool| {
                let mut all = self.below(self.tree_root(host), &|el| listed(el) && keep(el));
                all.retain(|&c| self.form_owner(c) == Some(host));
                all
            };
            if let Some(i) = name.parse::<usize>().ok().filter(|i| i.to_string() == name) {
                return owned(&|_| true).get(i).copied().into_iter().collect();
            }
            let controls = owned(&either);
            if controls.is_empty() {
                return self.below(host, &|el| html(el, "img") && either(el));
            }
            return controls;
        }
        // A document: a form, embed or iframe by name; an image by name, or
        // by id if it has a name too; an object by either.
        let by_name = |el: &Element| match el.name.as_str() {
            "form" | "embed" | "iframe" => has(el, "name"),
            "img" => {
                has(el, "name") || (has(el, "id") && el.attr("name").is_some_and(|n| !n.is_empty()))
            }
            "object" => either(el),
            _ => false,
        };
        let of_document = |el: &Element| el.ns == Ns::Html && by_name(el);
        let frame = |el: &Element| html(el, "iframe") && has(el, "name");
        // Its window: first a frame by name, then the first element of any
        // kind with that id, then the document's own answer.
        // (`either` first: on a miss, the common case, no tag is looked at.)
        let wanted = |el: &Element| of_document(el) || (window && has(el, "id"));
        let all = self.below(host, &|el| either(el) && wanted(el));
        let first = |keep: &dyn Fn(&Element) -> bool| {
            let hit = |&&n: &&NodeId| self.element(n).is_some_and(keep);
            all.iter().find(hit).copied().filter(|_| window)
        };
        match first(&frame).or_else(|| first(&|el| has(el, "id"))) {
            Some(one) => vec![one],
            None => all,
        }
    }

    fn below(&self, root: NodeId, keep: &dyn Fn(&Element) -> bool) -> Vec<NodeId> {
        let mut out = Vec::new();
        self.collect(root, keep, &mut out);
        out
    }

    fn collect(&self, root: NodeId, keep: &dyn Fn(&Element) -> bool, out: &mut Vec<NodeId>) {
        for &c in &self.node(root).children {
            if self.element(c).is_some_and(keep) {
                out.push(c);
            }
            self.collect(c, keep, out);
        }
    }
}

/// An HTML element named `tag`.
fn html(el: &Element, tag: &str) -> bool {
    el.ns == Ns::Html && el.name == tag
}

/// HTML's listed elements, as a form's `elements` has them: an image button
/// is not one.
fn listed(el: &Element) -> bool {
    let image = || {
        el.attr("type")
            .is_some_and(|t| t.eq_ignore_ascii_case("image"))
    };
    let tags = [
        "button", "fieldset", "object", "output", "select", "textarea",
    ];
    el.ns == Ns::Html && (tags.contains(&el.name.as_str()) || (el.name == "input" && !image()))
}

#[cfg(test)]
#[path = "lookup_tests.rs"]
mod tests;
