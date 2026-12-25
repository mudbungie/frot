//! Option selectedness: HTML's, as Firefox 153.0esr runs it (measured,
//! `js/tests/select/state.js`).
//!
//! An option's selectedness is what a script or the select last gave it —
//! kept in the arena as [`Document::picked`] — else its `selected` attribute.
//! In a select without `multiple`, the select keeps at most one option
//! selected and, when its display size is 1 (no `size` above 1), at least one
//! that is not disabled: "the selectedness setting algorithm", run when the
//! list gains an option, a selected option is removed or deselected (by its
//! property or attribute), an option's `selected` attribute or property
//! selects it, or `multiple` comes or goes. HTML runs it at any removal or
//! deselection; Firefox does not, so a select emptied by `selectedIndex = -1`
//! stays empty through them. When it deselects an option
//! the option stays deselected until a script says otherwise: it no longer
//! follows its attribute (Firefox's dirtiness).
//!
//! A select no script has touched since it was parsed is answered without
//! storing anything: the last option with `selected`, else — display size 1
//! — the first that is not disabled; that is what the algorithm made of it
//! while the parser built it. The first event that could change it
//! *settles* the select: what that rule answers is stored, and from then on
//! the stored state is the answer — so making the picked option disabled,
//! or the select a list box, leaves it picked, as in Firefox.

use crate::dom::{Document, NodeId};

impl Document {
    /// An option's selectedness (module docs).
    pub fn selectedness(&self, option: NodeId) -> bool {
        match self
            .option_select(option)
            .filter(|&s| self.single(s) && !self.settled(s))
        {
            Some(s) => self.parsed_pick(s) == Some(option),
            None => self.own(option),
        }
    }

    /// `option.selected = on`: the option takes it (and keeps it, whatever
    /// its attribute does); its select deselects the rest, or — when this
    /// deselected it — runs the algorithm. Deselecting an option that was
    /// not selected runs nothing (measured).
    pub fn set_selectedness(&mut self, option: NodeId, on: bool) {
        let select = self.option_select(option);
        if let Some(s) = select {
            self.settle(s);
        }
        let was = self.own(option);
        self.set_picked(option, on);
        match select.filter(|&s| self.single(s)) {
            Some(s) if on => self.keep(s, Some(option)),
            Some(s) if was => self.reset(s, false),
            _ => {}
        }
    }

    /// `selectedIndex` and `value` set: `chosen` alone is selected, and
    /// nothing else runs — no option chosen leaves none selected.
    pub fn choose(&mut self, select: NodeId, chosen: Option<NodeId>) {
        self.settle(select);
        self.keep(select, chosen);
        if let Some(o) = chosen {
            self.set_picked(o, true);
        }
    }

    /// The selected options of `select`, in list order.
    pub fn selected_options(&self, select: NodeId) -> Vec<NodeId> {
        let options = self.options(select);
        options
            .into_iter()
            .filter(|&o| self.selectedness(o))
            .collect()
    }

    /// Before the attribute `name` of `id` changes: settle the select it
    /// bears on, and remember whether `id` had it ([`Document::attr_changed`]).
    pub(crate) fn attr_watch(&mut self, id: NodeId, name: &str) -> Option<(NodeId, bool)> {
        if !matches!(name, "selected" | "multiple" | "size" | "disabled") {
            return None;
        }
        let select = self.select_above(id)?;
        self.settle(select);
        Some((select, self.has(id, name)))
    }

    /// After the change [`Document::attr_watch`] saw coming: a listed option
    /// that follows its attribute and gained `selected` is picked, one that
    /// lost it asks for a reset; a select that lost `multiple` keeps its
    /// first selected option.
    pub(crate) fn attr_changed(&mut self, id: NodeId, name: &str, (select, had): (NodeId, bool)) {
        if had == self.has(id, name) {
            return;
        }
        let follows = self.option_select(id) == Some(select) && self.picked(id).is_none();
        if name == "selected" && follows {
            match had || !self.single(select) {
                true => self.reset(select, false),
                false => self.keep(select, Some(id)),
            }
        } else if name == "multiple" && id == select {
            self.reset(select, had);
        }
    }

    /// Before `node` moves from under `parent`, or after it moves there: the
    /// select whose list that changes, settled, and whether an option of
    /// `node` it lists is selected.
    pub(crate) fn list_touched(
        &mut self,
        node: NodeId,
        parent: Option<NodeId>,
    ) -> Option<(NodeId, bool)> {
        let top = self.select_above(parent?)?;
        self.settle(top);
        let (mut hit, mut on) = (false, false);
        self.walk(Some(node), &mut |ev, _| {
            if let crate::dom::WalkEvent::Enter(n) = ev {
                let listed = self.option_select(n) == Some(top);
                hit |= listed;
                on |= listed && self.own(n);
            }
        });
        hit.then_some((top, on))
    }

    /// Before a node is put under `parent`: settle the select it lands in.
    pub(crate) fn settle_under(&mut self, parent: NodeId) {
        if let Some(s) = self.select_above(parent) {
            self.settle(s);
        }
    }

    /// The selectedness setting algorithm: of several selected options the
    /// last (the first, as `multiple` goes) stays; of none, at display size
    /// 1, the first that is not disabled is picked.
    pub(crate) fn reset(&mut self, select: NodeId, first: bool) {
        self.settle(select);
        if !self.single(select) {
            return;
        }
        let options = self.options(select);
        let on: Vec<NodeId> = options.iter().copied().filter(|&o| self.own(o)).collect();
        let keep = match first {
            _ if on.is_empty() => self.default_pick(select, &options),
            true => on.first().copied(),
            false => on.last().copied(),
        };
        self.keep(select, keep);
    }

    /// Store, for each option of `select` whose selectedness that changes,
    /// whether it is `keep`.
    fn keep(&mut self, select: NodeId, keep: Option<NodeId>) {
        for o in self.options(select) {
            let on = Some(o) == keep;
            if on != self.own(o) {
                self.set_picked(o, on);
            }
        }
    }

    /// Store what a select no script has touched answers (module docs).
    fn settle(&mut self, select: NodeId) {
        if !self.settled(select) {
            if self.single(select) {
                self.keep(select, self.parsed_pick(select));
            }
            self.set_settled(select, true);
        }
    }

    fn parsed_pick(&self, select: NodeId) -> Option<NodeId> {
        let options = self.options(select);
        let marked = options.iter().rev().find(|&&o| self.own(o)).copied();
        marked.or_else(|| self.default_pick(select, &options))
    }

    fn default_pick(&self, select: NodeId, options: &[NodeId]) -> Option<NodeId> {
        let list_box = self.element(select).is_some_and(|e| e.list_box());
        let mut open = options
            .iter()
            .copied()
            .filter(|&o| !self.option_disabled(o));
        open.next().filter(|_| !list_box)
    }

    /// What a script or the select last gave `option`, else its attribute.
    fn own(&self, option: NodeId) -> bool {
        self.picked(option)
            .unwrap_or_else(|| self.has(option, "selected"))
    }

    fn has(&self, id: NodeId, name: &str) -> bool {
        self.element(id).is_some_and(|e| e.attr(name).is_some())
    }

    fn single(&self, select: NodeId) -> bool {
        !self.has(select, "multiple")
    }
}
