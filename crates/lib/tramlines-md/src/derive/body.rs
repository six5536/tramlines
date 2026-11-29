//! The body of a skeleton: the preamble, the sections in order, and the
//! blocks of each, as far as the schema fixes them.

use std::collections::BTreeMap;

use super::{Deriver, deriver::Container, text::KeyReader};
use crate::{
    grammar::{Block, Section, Shape, Text},
    markdown,
};

/// How a section's heading reads its key, where it declares one: in its
/// reading, through its shape as read, as the check reads it (`TLMD_259`).
fn heading_reader(section: &Section) -> Option<KeyReader> {
    KeyReader::of(
        &section.heading.read,
        section.heading.key.as_deref()?,
        markdown::reading,
        false,
    )
}

impl Deriver<'_> {
    /// The body, heading by heading. It holds the schema's words alone, so
    /// that a schema in any language derives a skeleton wholly in that
    /// language.
    pub(super) fn body(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        let schema = self.schema;
        if let Some(p) = &schema.preamble
            && p.common.only.admits(self.states)
        {
            self.blocks(p.blocks.as_deref(), &mut out);
        }
        // A section with a `parent` is written inside each occurrence of
        // its parent, so the walk here leaves it to the parent.
        for section in schema.sections.iter().filter(|s| s.parent.is_none()) {
            self.section(section, &mut out);
        }
        out
    }

    /// A section that the states admit and that is not optional at them,
    /// which the skeleton writes where it can write its heading.
    // sokf-implements: MD-17_AC-4
    // sokf-implements: TLMD_305
    fn section(&mut self, section: &Section, out: &mut Vec<String>) {
        if !section.common.only.admits(self.states)
            || section.optional_at(self.states, &self.schema.core.lifecycle)
        {
            return;
        }
        self.skeleton_section(section, out);
    }

    /// The section in a skeleton: written once where its heading is the
    /// schema's text or the frontmatter value that the skeleton writes, and
    /// not at all where its heading comes from a template or a pattern, or
    /// pairs with the keys of another rule, because none of its parts can
    /// stand without its heading.
    // sokf-implements: MD-17_AC-4
    // sokf-implements: TLMD_305
    fn skeleton_section(&mut self, section: &Section, out: &mut Vec<String>) {
        if section.for_each_key_of.is_some() {
            return;
        }
        let heading = match &section.heading.shape {
            Shape::Text(Text::Literal(t)) => t.clone(),
            Shape::Text(Text::From(key)) => match self.values.get(key) {
                Some(v) => markdown::heading_text_of(v),
                None => return,
            },
            _ => return,
        };
        self.write_section(section, &heading, out);
    }

    fn write_section(&mut self, section: &Section, heading: &str, out: &mut Vec<String>) {
        // Where this occurrence begins, for the sections inside it.
        let span = self.key_counts();
        let held = std::mem::replace(&mut self.section_rule, section.rule_id.clone());
        // A section that reads its heading as a key records it, as the
        // checker does, so a section inside it that pairs with it has a
        // key to pair.
        if let Some(reader) = heading_reader(section)
            && let Some(key) = reader.key_text(heading)
        {
            self.record(section.rule_id.as_ref(), Some(key));
        }
        // sokf-implements: TLMD_274
        out.push(format!(
            "{} {}",
            "#".repeat(usize::from(section.level)),
            markdown::atx_written(heading)
        ));
        out.push(String::new());
        // The heading stands between its blocks and every block before it.
        self.container = Container::default();
        // An absent `blocks` means one prose block of one or more
        // paragraphs, which the schema gives no text for, so the skeleton
        // writes none; `[]` means an empty body.
        if let Some(blocks) = &section.blocks {
            self.blocks(Some(blocks), out);
        }
        self.section_rule = held;
        self.children(section, &span, out);
    }

    /// The sections that lie inside this occurrence of `section`, each
    /// reading the keys captured since the occurrence began. One that pairs
    /// is written only where it has keys to pair: the pairing demands it or
    /// bans it.
    // sokf-implements: TLMD_128
    // sokf-implements: TLMD_305
    fn children(
        &mut self,
        section: &Section,
        span: &BTreeMap<String, usize>,
        out: &mut Vec<String>,
    ) {
        let Some(id) = &section.rule_id else {
            return;
        };
        let schema = self.schema;
        for child in schema
            .sections
            .iter()
            .filter(|s| s.parent.as_ref() == Some(id))
        {
            let held = self.scope.replace(span.clone());
            match self.pairs(child) {
                Some(true) => {
                    if child.common.only.admits(self.states) {
                        self.skeleton_section(child, out);
                    }
                }
                Some(false) => {}
                None => self.section(child, out),
            }
            self.scope = held;
        }
    }

    /// Whether a section's pairings have keys to pair in the scope being
    /// written, or `None` where nothing in it pairs.
    fn pairs(&self, section: &Section) -> Option<bool> {
        let mut withs: Vec<Vec<String>> = section.for_each_key_of.iter().cloned().collect();
        let mut stack: Vec<&Block> = section.blocks.iter().flatten().collect();
        while let Some(b) = stack.pop() {
            stack.extend(b.blocks.iter().flatten());
            for u in b.units() {
                withs.extend(u.for_each_key_of.clone());
                withs.extend(
                    u.lines
                        .iter()
                        .flatten()
                        .filter_map(|l| l.for_each_key_of.clone()),
                );
                stack.extend(u.blocks.iter().flatten());
            }
        }
        if withs.is_empty() {
            return None;
        }
        Some(withs.iter().any(|w| !self.keys_in_scope(w).is_empty()))
    }
}
