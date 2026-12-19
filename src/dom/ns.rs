//! An element's namespace (js.md §22): a fact stored on the element by
//! whatever made it. The three every page has are variants, so they cost no
//! allocation and compare as a tag; any other is its URI.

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
