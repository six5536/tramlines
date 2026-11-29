//! What a block rule admits: its absence at some states, the inner
//! blocks of a group, its bound, and its unit rules.

use super::{Block, LifecycleDimension, Limit, States, Unit, optional_at};
use crate::markdown::BlockKind;

impl Block {
    /// Whether the block can be absent from a document in `states`: where
    /// the condition of its `optional` admits them.
    pub fn optional_at(&self, states: &States, lifecycle: &[LifecycleDimension]) -> bool {
        optional_at(self.optional.as_ref(), states, lifecycle)
    }

    /// The inner blocks of a group that `states` admit, in order.
    pub(crate) fn admitted<'a>(
        &'a self,
        states: &'a States,
    ) -> impl DoubleEndedIterator<Item = &'a Block> + 'a {
        self.blocks
            .iter()
            .flatten()
            .filter(move |b| b.common.only.admits(states))
    }

    /// The position that the block opens with at `states`: a group's first
    /// admitted inner position, followed into a group that opens a group,
    /// else the block itself.
    pub(crate) fn first_position<'a>(&'a self, states: &'a States) -> Option<&'a Block> {
        if self.kind != BlockKind::Group {
            return Some(self);
        }
        self.admitted(states).next()?.first_position(states)
    }

    /// The most units the block may hold: the count of a hard `max`, and
    /// `None` for a soft `max` or no `max`, neither of which bounds
    /// anything.
    pub fn hard_max(&self) -> Option<usize> {
        self.max.as_ref().and_then(Limit::hard)
    }

    /// The block's unit rules: `each`, the positions of `sequence`, and
    /// `rules`. The rules under a unit's `lines` are the unit's own.
    pub fn units(&self) -> impl Iterator<Item = &Unit> {
        self.each
            .iter()
            .chain(self.sequence.iter().flatten())
            .chain(self.rules.iter().flatten())
    }
}
