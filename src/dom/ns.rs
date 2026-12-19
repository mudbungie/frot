//! An element's namespace (js.md §22): a fact stored on the element by
//! whatever made it. The three every page has are variants, so they cost no
//! allocation and compare as a tag; any other is its URI.

use super::{Document, Element, NodeId};

const XHTML: &str = "http://www.w3.org/1999/xhtml";
const SVG: &str = "http://www.w3.org/2000/svg";
const MATHML: &str = "http://www.w3.org/1998/Math/MathML";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Ns {
    #[default]
    Html,
    Svg,
    MathMl,
    /// No namespace: an element of a plain XML document, `createElementNS(null, …)`.
    Null,
    Other(Box<str>),
}

impl Ns {
    /// The namespace `uri` names; the empty string is none.
    pub fn of(uri: &str) -> Ns {
        match uri {
            XHTML => Ns::Html,
            SVG => Ns::Svg,
            MATHML => Ns::MathMl,
            "" => Ns::Null,
            other => Ns::Other(other.into()),
        }
    }

    /// Its URI, `None` for no namespace.
    pub fn uri(&self) -> Option<&str> {
        match self {
            Ns::Html => Some(XHTML),
            Ns::Svg => Some(SVG),
            Ns::MathMl => Some(MATHML),
            Ns::Null => None,
            Ns::Other(uri) => Some(uri),
        }
    }
}

impl Document {
    /// `getElementsByTagName`: the elements below `root`, in tree order, whose
    /// qualified name is `qname` — lower-cased first for an HTML element — or
    /// all of them for `*`.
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

    /// `getElementsByTagNameNS`: the elements below `root` of namespace `ns`
    /// (`None` for none) and local name `local`, compared exactly; `*` is any.
    pub fn by_local_name(&self, root: NodeId, ns: Option<&str>, local: &str) -> Vec<NodeId> {
        self.below(root, &|el| {
            (ns == Some("*") || el.ns.uri() == ns) && (local == "*" || el.name == local)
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
mod tests {
    use super::Ns;

    #[test]
    fn a_namespace_round_trips_through_its_uri() {
        for uri in [super::XHTML, super::SVG, super::MATHML, "urn:x"] {
            assert_eq!(Ns::of(uri).uri(), Some(uri));
        }
        assert_eq!(Ns::of(""), Ns::Null);
        assert_eq!(Ns::Null.uri(), None);
        assert_eq!(Ns::of(super::SVG), Ns::Svg);
        assert_eq!(Ns::default(), Ns::Html);
    }
}
