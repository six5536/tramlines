//! The state of the derivation of one skeleton.

use std::collections::BTreeMap;

use super::{Refusal, text::ValueFault};
use crate::{
    check::Host,
    grammar::{KeyText, Schema, Shape, States, Text, Unit, Words},
    markdown::BlockKind,
};

/// What the skeleton has written so far of the blocks under one heading,
/// or of the blocks of one list item, which no other block meets.
#[derive(Default)]
pub(super) struct Container {
    /// The kind of each block written, in order.
    pub kinds: Vec<BlockKind>,
    /// The kind of the block written last, where the skeleton has left out
    /// a block after it: a prose block or a list of that kind, written
    /// next, would run on into it (`TLMD_322`).
    pub joins: Option<BlockKind>,
    /// The kinds of the required blocks left out, a later block of which
    /// would stand in the place of one of them (`TLMD_311`, `TLMD_323`).
    pub left_out: Vec<BlockKind>,
}

/// What one derivation carries: the schema, the states it stands for,
/// the keys its rules have captured so far, and what stopped it.
pub(crate) struct Deriver<'a> {
    pub(super) schema: &'a Schema,
    /// The host, which seeds and ends the frontmatter.
    pub(super) host: &'a dyn Host,
    pub(super) states: &'a States,
    /// The keys captured so far, by the `rule-id` that captured them.
    pub(super) keys: BTreeMap<String, Vec<KeyText>>,
    /// What the skeleton has written of the blocks of the heading or the
    /// item being written.
    pub(super) container: Container,
    /// The frontmatter as it was written, for a `text: { from: <key> }`.
    pub(super) values: BTreeMap<String, String>,
    /// The `rule-id` of the section being written, which names the keys
    /// captured inside it where the block declares none of its own.
    pub(super) section_rule: Option<String>,
    /// The `rule-id` of the group being written, nearest first, which
    /// names the keys captured inside it where the block declares none.
    pub(super) group_rule: Option<String>,
    pub(super) refusals: Vec<Refusal>,
    /// The reasons for which units bound to a value refuse it, in the order
    /// of the walk, which `bound_elsewhere` turns into refusals.
    pub(super) value_faults: Vec<ValueFault>,
    /// While a section with a `parent` is written, how many keys each rule
    /// had captured when that occurrence of the parent began: a pairing
    /// there reads the keys captured since.
    pub(super) scope: Option<BTreeMap<String, usize>>,
    /// The labels of the schema, in the words that the host gives.
    pub(super) labels: Words,
    /// The key of the label that the host names for the units of a
    /// skeleton, where it names one that the schema declares.
    pub(super) named_label: Option<String>,
    /// The values of the document's frontmatter that the host gives, which
    /// the derivation writes in place of the schema's.
    pub(super) given: &'a BTreeMap<String, String>,
}

impl Deriver<'_> {
    /// Whether the skeleton writes the units of `rule`: only a unit whose
    /// text the schema fixes with `text`, or binds to a frontmatter value
    /// that the skeleton writes.
    // sokf-implements: TLMD_303
    // sokf-implements: TLMD_307
    pub(super) fn keeps(&self, rule: Option<&Unit>) -> bool {
        match rule.and_then(|r| r.shape.as_ref()) {
            Some(Shape::Text(Text::Literal(_))) => true,
            Some(Shape::Text(Text::From(key))) => self.values.contains_key(key),
            _ => false,
        }
    }

    /// Refuse the skeleton under `criterion`, once for each rule and reason.
    pub(super) fn refuse_on(
        &mut self,
        line: usize,
        criterion: &'static str,
        what: impl Into<String>,
    ) {
        let what = what.into();
        if !self
            .refusals
            .iter()
            .any(|r| r.line == line && r.what == what)
        {
            self.refusals.push(Refusal {
                line,
                criterion,
                what,
            });
        }
    }
}
