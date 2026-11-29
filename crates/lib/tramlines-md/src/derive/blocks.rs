//! The blocks of a section in a skeleton: each block that the schema
//! demands and fixes a unit of, with its units.

use super::Deriver;
use crate::{grammar::Block, markdown::BlockKind};

impl Deriver<'_> {
    pub(super) fn blocks(&mut self, rules: Option<&[Block]>, out: &mut Vec<String>) {
        for rule in rules.unwrap_or(&[]) {
            // A block that the states exclude, or whose hard `max` of zero
            // bans each unit, is no part of a document at these states, so
            // the skeleton leaves nothing out in its place.
            if !rule.common.only.admits(self.states) || rule.hard_max() == Some(0) {
                continue;
            }
            // sokf-implements: MD-17_AC-5
            // sokf-implements: TLMD_306
            if rule.optional_at(self.states, &self.schema.core.lifecycle) {
                self.leave_out(None);
                continue;
            }
            // A later block of the kind of a required block that the
            // skeleton leaves out would stand where the check expects the
            // block left out, and be read as that one, so it is left out
            // too, and the check reports both as missing. The kinds last
            // for the whole heading, into and across a group's repetitions
            // and after the group.
            // sokf-implements: TLMD_311
            // sokf-implements: TLMD_323
            // sokf-implements: MD-17_AC-9
            let kind = rule.first_position(self.states).map(|b| b.kind);
            if kind.is_some_and(|k| self.container.left_out.contains(&k)) {
                self.leave_out(None);
                continue;
            }
            let before = out.len();
            self.one_block(rule, out);
            if out.len() == before {
                self.leave_out(kind);
            }
        }
    }

    /// Note that the skeleton leaves out a block, which is required where
    /// `kind`, the kind of its first position, is given: the block written
    /// last now has a gap after it, which a block of its kind would close
    /// (`TLMD_322`), and a later block of `kind` would stand in the place
    /// of the block left out (`TLMD_311`, `TLMD_323`).
    fn leave_out(&mut self, kind: Option<BlockKind>) {
        let c = &mut self.container;
        c.joins = c.kinds.last().copied();
        if let Some(k) = kind
            && !c.left_out.contains(&k)
        {
            c.left_out.push(k);
        }
    }

    /// The block `block`, which the states admit and whose hard `max`
    /// admits a unit, as `blocks` has found.
    fn one_block(&mut self, block: &Block, out: &mut Vec<String>) {
        if block.kind == BlockKind::Group {
            // A group's `rule-id` names the keys captured inside it, as the
            // check files them.
            let inner = block.rule_id.clone().or(self.group_rule.clone());
            let held = std::mem::replace(&mut self.group_rule, inner);
            for _ in 0..block.min.max(1) {
                self.blocks(block.blocks.as_deref(), out);
            }
            self.group_rule = held;
            return;
        }
        // A paragraph after a paragraph joins its prose block, and an item
        // after a list with the same marker, which every item of a skeleton
        // has, joins its list, so such a block written straight after a
        // gap would read as part of the block before the gap.
        // sokf-implements: TLMD_322
        // sokf-implements: MD-17_AC-9
        if self.container.joins == Some(block.kind)
            && matches!(
                block.kind,
                BlockKind::Prose | BlockKind::BulletList | BlockKind::NumberedList
            )
        {
            return;
        }
        let units = self.units_of(block);
        // A skeleton writes a block only where the schema fixes a unit of
        // it, or the block has no unit, as a thematic break has none. Only a
        // paragraph, an item, or a quote's paragraph fixes its text
        // (`TLMD_42`), so no block of another kind holds a unit here.
        // sokf-implements: MD-17_AC-5
        // sokf-implements: TLMD_308
        if units.is_empty() && block.kind != BlockKind::ThematicBreak {
            return;
        }
        match block.kind {
            BlockKind::BulletList => {
                for text in units {
                    out.push(format!("- {text}"));
                }
            }
            BlockKind::NumberedList => {
                for (i, text) in units.iter().enumerate() {
                    out.push(format!("{}. {text}", i + 1));
                }
            }
            BlockKind::Blockquote => {
                for (i, text) in units.iter().enumerate() {
                    if i > 0 {
                        out.push(">".to_string());
                    }
                    out.push(format!("> {text}"));
                }
            }
            BlockKind::ThematicBreak => out.push("---".to_string()),
            // Each paragraph stands apart from the next by a blank line.
            _ => {
                for text in units {
                    out.push(text);
                    out.push(String::new());
                }
                out.pop();
            }
        }
        out.push(String::new());
        // The kind of the block just written tells an item what its nested
        // blocks open with, and closes the gap before it.
        self.container.kinds.push(block.kind);
        self.container.joins = None;
    }
}
