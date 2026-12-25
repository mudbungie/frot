//! CSS application (`--css`): a small, dependency-free engine that parses
//! author CSS, matches a selector subset, cascades it, and exposes a
//! per-node [`Styles`] side table.
//!
//! Scope is deliberately narrow — only what visibility and generated content
//! need: `display:none`, `visibility:hidden|collapse` (inherited),
//! `::before`/`::after` `content`, and `text-transform` (inherited; the case
//! text is painted in, [`transform`]). `@media` preludes are evaluated against
//! the fixed 1280×720 viewport ([`media`] — the same evaluator JS
//! `matchMedia` delegates to). There is no layout and no
//! `cssparser`/`selectors` dependency; see `VISION.md`.

mod attrsel;
mod cascade;
mod checked;
mod computed;
mod content;
mod control;
mod display;
mod escape;
mod focus;
mod has;
mod import;
mod index;
mod lang;
mod list;
pub mod media;
mod nth;
mod paint;
mod parse;
mod position;
mod pseudo;
mod query;
mod quote;
mod selector;
mod selparse;
mod shadow;
mod state;
pub mod supports;
mod transform;
mod trees;
pub mod validity;

use crate::dom::NodeId;

use cascade::first_rendered;
pub use cascade::{compute, compute_bare, compute_with};
pub use checked::{pick, picked};
pub use control::{custom as custom_name, takes_placeholder};
pub use display::Display;
pub use focus::{
    active_in, blur_target, focus_target, focusable, focused_element, settle_autofocus,
};
pub use import::imports;
pub use lang::{foreign, language};
pub use paint::Paint;
pub use position::{Containing, Position};
pub use query::{matches_any, query_all, UnsupportedSelector};
pub use quote::Quotes;
pub(crate) use selparse::split_top;
pub use state::editable;
pub use transform::{Case, TextTransform};

// This module publishes a table, not a traversal. Every consumer that needs
// "the text of this subtree as rendered" walks the arena itself and asks
// `Styles` per node — `views::text` for `--out text`, `ax::name::contents` for
// the accname §2F recursion. There is deliberately no subtree-text helper
// here: two of them drifted once already (`bl-3d2e`).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Visibility {
    #[default]
    Visible,
    Hidden,
}

/// Computed `flex-direction` — the flex container's main axis. Only consumed by
/// flex layout (reading order and crude main-axis placement, `layout.md` §5/§6).
/// The default is [`FlexDirection::Row`]; every unrecognised value coerces to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexDirection {
    #[default]
    Row,
    RowReverse,
    Column,
    ColumnReverse,
}

impl FlexDirection {
    /// Parse an author/inline `flex-direction` value. Case-insensitive and
    /// trimmed; any unknown/absent value coerces to [`FlexDirection::Row`].
    pub fn parse(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "row" => FlexDirection::Row,
            "row-reverse" => FlexDirection::RowReverse,
            "column" => FlexDirection::Column,
            "column-reverse" => FlexDirection::ColumnReverse,
            _ => FlexDirection::Row,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComputedStyle {
    /// Computed `display` keyword — the winning author/inline rule, else the
    /// element's UA-implicit display by tag. `display:none` is the
    /// [`Display::None`] variant (queried via [`Styles::display_none`]).
    pub display: Display,
    /// Whether the children's boxes are flex or grid items: the box is a
    /// flex or grid container, or is `display: contents` inside one, which
    /// hands it its children (CSS Display §2.5; Chrome 158, `bl-da9d`).
    pub items: bool,
    /// Computed `order` (flex reorder key); default `0`. Only flex layout reads
    /// it (`layout.md` §5: sort in-flow children by `(order, source index)`).
    pub order: i32,
    /// Computed `flex-direction`; default [`FlexDirection::Row`]. Only flex
    /// layout reads it (main axis + `*-reverse` reading-order flip).
    pub flex_direction: FlexDirection,
    /// Computed (inherited) visibility.
    pub visibility: Visibility,
    /// `::before` generated content, if a generated box is produced.
    pub before: Option<String>,
    /// `::after` generated content, if a generated box is produced.
    pub after: Option<String>,
    /// Computed `display` of the `::before` box (`inline` unless a rule on
    /// the pseudo-element says otherwise or takes it out of flow).
    pub before_display: Display,
    /// Computed `display` of the `::after` box.
    pub after_display: Display,
    /// Computed `position`. Layout places nothing by it (`layout.md` §6).
    pub position: Position,
    /// What the properties other than `position` make the box the containing
    /// block of ([`Styles::containing`] is the whole answer).
    pub containing: Containing,
    /// Computed `float` is not `none`. A box out of flow — floated or
    /// absolutely positioned — is blockified ([`Display::blockified`]) and
    /// yet does not make its parent's other children block-level.
    pub floated: bool,
    /// Computed (inherited) `list-style-type` is `none`: a list-item box
    /// with no marker (`list.rs`).
    pub unmarked: bool,
    /// The same fact for the `::before` and the `::after` box, in that order.
    pub pseudo_out_of_flow: [bool; 2],
    /// Computed (inherited) `text-transform` ([`transform`]). `before` and
    /// `after` are already transformed by theirs, `pseudo_transform`.
    pub text_transform: TextTransform,
    pub pseudo_transform: [TextTransform; 2],
    /// What the data-table test reads of a cell or row ([`Paint`]).
    pub paint: Paint,
    /// Computed (inherited) `quotes` ([`Quotes`]).
    pub quotes: Quotes,
    /// Whether the `::before` and the `::after` box insert a quote mark
    /// (`quote.rs`).
    pub quoted: [bool; 2],
    /// A text node's characters as painted, when a transform changed them.
    pub text: Option<String>,
}

/// Per-node computed styles, indexed by [`NodeId`]. Non-element nodes and
/// elements no rule touched carry [`ComputedStyle::default`] (rendered,
/// visible, no generated content).
#[derive(Debug, Clone)]
pub struct Styles {
    nodes: Vec<ComputedStyle>,
}

impl Styles {
    fn from_nodes(nodes: Vec<ComputedStyle>) -> Self {
        Self { nodes }
    }

    pub fn get(&self, id: NodeId) -> &ComputedStyle {
        &self.nodes[id as usize]
    }

    /// Whether `id`'s subtree is removed from rendered output — the derived
    /// query `display == Display::None` (true iff author `display:none`).
    pub fn display_none(&self, id: NodeId) -> bool {
        self.get(id).display == Display::None
    }

    /// Whether `id`, a `<script>` or `<style>` (`name`), is one an author
    /// displayed: its UA `display: none` lost to an author rule, so its source
    /// text is painted and read like any other (`bl-8f60`, Chrome 158).
    /// Never without a cascade.
    pub fn source_shown(styles: Option<&Self>, id: NodeId, name: &str) -> bool {
        matches!(name, "script" | "style") && styles.is_some_and(|s| !s.display_none(id))
    }

    /// Computed `display` keyword for `id` (see [`ComputedStyle::display`]).
    pub fn display(&self, id: NodeId) -> Display {
        self.get(id).display
    }

    /// Computed `order` for `id` (flex reorder key; see
    /// [`ComputedStyle::order`]).
    pub fn order(&self, id: NodeId) -> i32 {
        self.get(id).order
    }

    /// Computed `flex-direction` for `id` (see
    /// [`ComputedStyle::flex_direction`]).
    pub fn flex_direction(&self, id: NodeId) -> FlexDirection {
        self.get(id).flex_direction
    }

    pub fn visibility(&self, id: NodeId) -> Visibility {
        self.get(id).visibility
    }

    pub fn before(&self, id: NodeId) -> Option<&str> {
        self.get(id).before.as_deref()
    }

    pub fn after(&self, id: NodeId) -> Option<&str> {
        self.get(id).after.as_deref()
    }

    /// Computed `display` of `id`'s `::before` box.
    pub fn before_display(&self, id: NodeId) -> Display {
        self.get(id).before_display
    }

    /// Computed `display` of `id`'s `::after` box.
    pub fn after_display(&self, id: NodeId) -> Display {
        self.get(id).after_display
    }

    /// The boxes `id` generates, `::before` then `::after`, each as its
    /// computed `display` and whether it is in flow.
    pub fn generated_boxes(&self, id: NodeId) -> impl Iterator<Item = (Display, bool)> {
        let cs = self.get(id);
        let [before, after] = cs.pseudo_out_of_flow;
        let before = cs.before.as_ref().map(|_| (cs.before_display, !before));
        let after = cs.after.as_ref().map(|_| (cs.after_display, !after));
        before.into_iter().chain(after)
    }

    /// Text node `id`'s characters as painted: `raw` unless a
    /// `text-transform` changed them.
    pub fn text<'a>(&'a self, id: NodeId, raw: &'a str) -> &'a str {
        self.get(id).text.as_deref().unwrap_or(raw)
    }

    /// Border sides, background and `empty-cells` of `id` ([`Paint`]).
    pub fn paint(&self, id: NodeId) -> &Paint {
        &self.get(id).paint
    }

    /// Computed `quotes` of `id`.
    pub fn quotes(&self, id: NodeId) -> &Quotes {
        &self.get(id).quotes
    }

    /// Whether `id`'s `::before` and `::after` insert a quote mark.
    pub fn quoted(&self, id: NodeId) -> [bool; 2] {
        self.get(id).quoted
    }

    /// Whether `id`'s box is out of flow: floated or absolutely positioned.
    pub fn out_of_flow(&self, id: NodeId) -> bool {
        self.get(id).floated || self.position(id).absolute()
    }

    /// Computed `position` of `id`.
    pub fn position(&self, id: NodeId) -> Position {
        self.get(id).position
    }

    /// Which absolutely positioned descendants `id`'s box would be the
    /// containing block of: any positioned box holds `absolute` ones, and
    /// [`ComputedStyle::containing`] says what else it holds.
    pub fn containing(&self, id: NodeId) -> Containing {
        let by_position = match self.position(id) {
            Position::Static => Containing::None,
            _ => Containing::Absolute,
        };
        self.get(id).containing.max(by_position)
    }

    /// Whether `id`'s box, as a list item, has a marker
    /// ([`ComputedStyle::unmarked`]).
    pub fn marked(&self, id: NodeId) -> bool {
        !self.get(id).unmarked
    }
}

#[cfg(test)]
mod tests;
