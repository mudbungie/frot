//! A select's list of options, and an option's text, value and label — the
//! one home of each, read by `select.options`, the selectedness rules
//! ([`super::pick`]), `:checked`, validity and `--out forms`.
//!
//! The list is Firefox 153.0esr's (measured, `js/tests/select/`), which is
//! HTML's current one: every HTML `<option>` descendant of the select, save
//! one inside another select, a `<datalist>`, an `<hr>` or another option,
//! or below two `<optgroup>`s. An option in a `<div>` in the select is
//! listed; so is one in a `<div>` in an `<optgroup>`.

use crate::dom::{Document, Element, NodeId, NodeKind, Ns, WalkEvent};

impl Document {
    /// The HTML element `id`, if it is one named `name`.
    pub(super) fn html(&self, id: NodeId, name: &str) -> Option<&Element> {
        self.element(id)
            .filter(|e| e.ns == Ns::Html && e.name == name)
    }

    /// The select whose list of options holds `option` (module docs).
    pub fn option_select(&self, option: NodeId) -> Option<NodeId> {
        self.html(option, "option")?;
        let mut groups = 0;
        let mut at = self.node(option).parent;
        while let Some(n) = at {
            match self
                .element(n)
                .filter(|e| e.ns == Ns::Html)
                .map(|e| e.name.as_str())
            {
                Some("select") => return (groups < 2).then_some(n),
                Some("option" | "datalist" | "hr") => return None,
                Some("optgroup") => groups += 1,
                _ => {}
            }
            at = self.node(n).parent;
        }
        None
    }

    /// The nearest HTML select at or above `id`: where an option put under
    /// `id` would be listed, if anywhere.
    pub(super) fn select_above(&self, id: NodeId) -> Option<NodeId> {
        std::iter::successors(Some(id), |&n| self.node(n).parent)
            .find(|&n| self.html(n, "select").is_some())
    }

    /// The select's list of options, in tree order.
    pub fn options(&self, select: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        self.walk(Some(select), &mut |ev, _| {
            if let WalkEvent::Enter(n) = ev {
                if self.option_select(n) == Some(select) {
                    out.push(n);
                }
            }
        });
        out
    }

    /// An option's text: its descendant text, less any HTML or SVG
    /// `<script>`'s, with ASCII whitespace stripped and collapsed.
    pub fn option_text(&self, option: NodeId) -> String {
        let (mut raw, mut scripts) = (String::new(), 0);
        self.walk(Some(option), &mut |ev, entry| match (ev, &entry.kind) {
            (WalkEvent::Enter(_), NodeKind::Element(e)) => scripts += script(e) as u32,
            (WalkEvent::Exit(_), NodeKind::Element(e)) => scripts -= script(e) as u32,
            (WalkEvent::Enter(_), NodeKind::Text(t)) if scripts == 0 => raw.push_str(t),
            _ => {}
        });
        raw.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// An option's value: its `value` attribute, else its text.
    pub fn option_value(&self, option: NodeId) -> String {
        self.option_attr(option, "value")
    }

    /// An option's label: its `label` attribute — empty too — else its text.
    pub fn option_label(&self, option: NodeId) -> String {
        self.option_attr(option, "label")
    }

    fn option_attr(&self, option: NodeId, name: &str) -> String {
        let own = self.element(option).and_then(|e| e.attr(name));
        own.map_or_else(|| self.option_text(option), str::to_owned)
    }

    /// An option that cannot be picked by default: its own `disabled`, or a
    /// disabled optgroup between it and its select.
    pub fn option_disabled(&self, option: NodeId) -> bool {
        std::iter::successors(Some(option), |&n| self.node(n).parent)
            .take_while(|&n| self.html(n, "select").is_none())
            .filter_map(|n| self.element(n))
            .any(|e| (e.name == "option" || e.name == "optgroup") && e.attr("disabled").is_some())
    }
}

fn script(e: &Element) -> bool {
    e.name == "script" && matches!(e.ns, Ns::Html | Ns::Svg)
}
