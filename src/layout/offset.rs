//! `offsetParent` (`layout.md` §6.1, `bl-a111`): the ancestor an element's
//! `offsetTop`/`offsetLeft` are measured from. A query over the three tables —
//! the document, the computed styles and the boxes — and stored in none.

use super::Layout;
use crate::css::{Containing, Position, Styles};
use crate::dom::{Document, NodeId, NodeKind, Ns};

/// The offset parent of `id` as Firefox 153 answers it, `None` where it
/// answers `null`: for a node with no box, for `<body>`, and when no ancestor
/// qualifies.
///
/// The ancestors are the shadow-including ones — a slotted element climbs to
/// its host, never into the shadow tree it is slotted in — and the nearest
/// with a box wins if it would be the containing block of `id` were `id`
/// absolutely positioned (of a `fixed` one, when `id` is `fixed`), or is
/// `<body>` and `id` is not `fixed`, or is a `<td>`, `<th>` or `<table>` and
/// `id` is itself no containing block.
pub fn offset_parent(
    doc: &Document,
    styles: &Styles,
    layout: &Layout,
    id: NodeId,
) -> Option<NodeId> {
    layout.rect(id)?;
    let html = |n: NodeId, names: &[&str]| {
        let named = |el: &crate::dom::Element| el.ns == Ns::Html && names.contains(&&*el.name);
        doc.element(n).is_some_and(named)
    };
    if html(id, &["body"]) {
        return None;
    }
    let fixed = styles.position(id) == Position::Fixed;
    let need = if fixed {
        Containing::Fixed
    } else {
        Containing::Absolute
    };
    let plain = styles.containing(id) == Containing::None;
    let up = |n: &NodeId| match doc.node(*n).kind {
        NodeKind::Shadow(shadow) => Some(shadow.host),
        _ => doc.node(*n).parent,
    };
    std::iter::successors(up(&id), up).find(|&p| {
        let stops = styles.containing(p) >= need
            || (!fixed && html(p, &["body"]))
            || (plain && html(p, &["td", "th", "table"]));
        stops && layout.rect(p).is_some()
    })
}
