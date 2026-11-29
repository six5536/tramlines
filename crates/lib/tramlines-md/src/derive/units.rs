//! The units of a block in a skeleton: the text that each rule fixes for a
//! unit, and the keys that those texts capture.

use super::Deriver;
use crate::{
    grammar::{Block, Unit},
    markdown::BlockKind,
};

impl Deriver<'_> {
    /// The text of every unit of a block that the skeleton writes, with the
    /// keys that they capture: the units that the `min` of each rule, or of
    /// the block, demands, where the rule fixes their text.
    pub(super) fn units_of(&mut self, block: &Block) -> Vec<String> {
        let cap = block.hard_max().unwrap_or(usize::MAX);
        let mut out: Vec<String> = Vec::new();
        if let Some(sequence) = &block.sequence {
            for rule in sequence {
                if rule.optional {
                    continue;
                }
                // A position after one that the skeleton leaves out would be
                // read in its place, so the skeleton writes no later one.
                // sokf-implements: TLMD_311
                if !self.keeps(Some(rule)) {
                    break;
                }
                let text = self.unit_of(block, Some(rule));
                out.push(text);
            }
        } else if let Some(rules) = &block.rules {
            for rule in rules.iter().filter(|r| !r.is_counter()) {
                // A skeleton writes no unit of a pairing, whose text pairs
                // with a key that the writer has still to write.
                // sokf-implements: TLMD_307
                if rule.for_each_key_of.is_some() {
                    continue;
                }
                // A guarded rule governs the units of earlier rules that its
                // guard selects: it reads its keys out of them, as the check
                // does, and they count toward the units that it demands.
                let selected: Vec<String> = match &rule.select {
                    Some(guard) => out
                        .iter()
                        .map(|u| self.read_as(block, rule, u))
                        .filter(|u| guard.is_match(u))
                        .collect(),
                    None => Vec::new(),
                };
                for text in &selected {
                    self.record_capture(block, rule, text);
                }
                if !self.keeps(Some(rule)) {
                    continue;
                }
                let n = wanted(rule).saturating_sub(selected.len());
                for i in 0..n {
                    if i >= rule.min && out.len() >= cap {
                        break;
                    }
                    let text = self.unit_of(block, Some(rule));
                    out.push(text);
                }
            }
            // A block whose rules demand nothing still holds the units that
            // the block itself demands; the first rule writes them.
            while out.len() < block.min && self.keeps(rules.first()) {
                let text = self.unit_of(block, rules.first());
                out.push(text);
            }
        } else if self.keeps(block.each.as_ref()) {
            let n = block.min.max(1).min(cap);
            for _ in 0..n {
                let text = self.unit_of(block, block.each.as_ref());
                out.push(text);
            }
        }
        out
    }

    /// The text of a unit that `rule` fixes, with its key recorded and its
    /// nested blocks written where the kind carries them.
    fn unit_of(&mut self, block: &Block, rule: Option<&Unit>) -> String {
        // The rule reads the text without its label, which the skeleton
        // writes again in the words of the host.
        let text = self.unit_text(block, rule);
        let (mut text, carried) = self.unlabel(block, rule, text);
        if let Some(r) = rule {
            self.record_capture(block, r, &text);
        }
        text = self.relabel(block, rule, text, &carried);
        // A list item carries its nested blocks beyond its own text,
        // indented to the column of that text.
        // sokf-implements: TLMD_131
        let indent = match block.kind {
            BlockKind::BulletList => Some(2),
            BlockKind::NumberedList => Some(3),
            _ => None,
        };
        if let (Some(indent), Some(inner)) = (indent, rule.and_then(|r| r.blocks.as_deref())) {
            // The nested blocks are written apart, and the kind of the
            // first of them says how the item's text ends.
            let mut nested = Vec::new();
            let around = std::mem::take(&mut self.container);
            self.blocks(Some(inner), &mut nested);
            let first = self.container.kinds.first().copied();
            self.container = around;
            while nested.last().is_some_and(String::is_empty) {
                nested.pop();
            }
            // A blank line ends the paragraph of the item, which a nested
            // paragraph would otherwise continue. A nested list starts on
            // the next line, as a sublist is written, and keeps the list
            // tight.
            // sokf-implements: TLMD_150
            let list = matches!(first, Some(BlockKind::BulletList | BlockKind::NumberedList));
            if !nested.is_empty() && !list {
                text.push('\n');
            }
            for line in nested {
                text.push('\n');
                if !line.is_empty() {
                    text.push_str(&" ".repeat(indent));
                    text.push_str(&line);
                }
            }
        }
        text
    }
}

/// How many units `rule` demands: its `min`, up to its hard `max`.
fn wanted(rule: &Unit) -> usize {
    rule.min.min(rule.hard_max().unwrap_or(usize::MAX))
}
