//! The read-back of a paragraph or an item that a repair or a skeleton
//! writes for a text: the unit's line is written, read with the parser that
//! checks documents, and the unit on it read as the check of a document
//! reads it, so that only a text that reads back is written (`TLMD_275`).

use std::collections::HashSet;

use super::{Checker, label::read_unit};
use crate::{
    grammar::{Block as Rule, Schema, Unit as UnitRule, Words},
    markdown::{self, Back, BlockKind, Dialect},
};

/// What the read-back of a unit of one rule reads with: the schema, its
/// labels in the host's words, the links of the document, which are no
/// labels, the unit's block and rule, and the host's dialect.
pub(crate) struct Probe<'a> {
    pub schema: &'a Schema,
    pub labels: &'a Words,
    pub links: &'a HashSet<String>,
    pub block: &'a Rule,
    pub rule: &'a UnitRule,
    pub dialect: &'a Dialect,
}

impl Probe<'_> {
    /// Whether the unit that `prefix`, from its last marker, and `text`
    /// write on a line of their own reads back as `expected`, the text in
    /// the rule's reading, squashed, as the check reads the unit, label and
    /// all, or else what it reads back as. The indent of a nested unit
    /// alone would make the line a code block, and the markers of the items
    /// and the quotes around the unit's own, as in `- - `, a block of their
    /// kind. A prefix of an indent alone,
    /// before the text of an item that starts below its marker, leaves the
    /// line a paragraph.
    pub(crate) fn back(&self, prefix: &str, text: &str, expected: &str) -> Result<(), Back> {
        let prefix = innermost(prefix);
        let kind = if prefix.trim().is_empty() {
            BlockKind::Prose
        } else {
            self.block.kind
        };
        let line = format!("{prefix}{text}\n");
        let segments = markdown::segments(&line, 1, self.dialect);
        let body = markdown::parse(&line, 1, &segments, self.dialect);
        let Some(block) = body.blocks.first() else {
            // A heading of the top level is no block of the body.
            return Err(match body.headings.first() {
                Some(_) => Back::Block(BlockKind::Heading),
                None => Back::Nothing,
            });
        };
        let Some(unit) = block.units.first().filter(|_| block.kind == kind) else {
            // A quote that holds no paragraph holds what the text reads as
            // alone, such as an HTML block.
            if block.kind == kind {
                return Err(alone(text, self.dialect));
            }
            return Err(Back::Block(block.kind));
        };
        // A block that takes the whole text of an item stands in its place,
        // and so does an HTML block that opens the item, which the parser
        // gives the item as its text with no pieces of inline text: it would
        // run on into the lines below the item.
        if unit.text.is_empty()
            && let Some(nested) = unit.nested.first()
        {
            return Err(Back::Block(nested.kind));
        }
        if unit.pieces.is_empty() && !unit.text.is_empty() {
            return Err(Back::Block(BlockKind::Html));
        }
        let read = read_unit(
            self.schema,
            self.labels,
            self.links,
            unit,
            self.block,
            Some(self.rule),
        );
        if read.squashed.text == expected {
            Ok(())
        } else {
            Err(Back::Text(read.squashed.text))
        }
    }

    /// `full`, or the first of `markdown::escapes` of it, that reads back
    /// after `prefix` as `expected`, or else what `full` reads back as
    /// (`TLMD_275`, `TLMD_276`, `TLMD_277`).
    // sokf-implements: TLMD_275
    pub(crate) fn written(&self, prefix: &str, full: &str, expected: &str) -> Result<String, Back> {
        let Err(back) = self.back(prefix, full, expected) else {
            return Ok(full.to_string());
        };
        markdown::escapes(full)
            .find(|e| self.back(prefix, e, expected).is_ok())
            .ok_or(back)
    }
}

/// What `text` reads back as on a line of its own: the kind of its first
/// block, a heading, or nothing.
fn alone(text: &str, dialect: &Dialect) -> Back {
    let line = format!("{text}\n");
    let body = markdown::parse(&line, 1, &markdown::segments(&line, 1, dialect), dialect);
    match (body.blocks.first(), body.headings.first()) {
        (Some(b), _) => Back::Block(b.kind),
        (None, Some(_)) => Back::Block(BlockKind::Heading),
        (None, None) => Back::Nothing,
    }
}

/// `prefix`, the text before a unit's text on its line, from its last
/// marker of an item or a quote, which is the unit's own, without the
/// markers and the indents of the containers around it; an indent alone
/// gives nothing.
fn innermost(prefix: &str) -> &str {
    let marker = |t: &str| {
        let digits = t.trim_start_matches(|c: char| c.is_ascii_digit());
        matches!(t, "-" | "*" | "+" | ">")
            || (digits.len() < t.len() && matches!(digits, "." | ")"))
    };
    let mut start = None;
    let mut at = 0;
    for token in prefix.split_inclusive(char::is_whitespace) {
        if marker(token.trim_end()) {
            start = Some(at);
        }
        at += token.len();
    }
    start.map_or("", |i| &prefix[i..])
}

impl Checker<'_> {
    /// The read-back of a unit of `block` that `rule` governs in the
    /// document being checked, parsed in `dialect`.
    pub(super) fn probe<'p>(
        &'p self,
        block: &'p Rule,
        rule: &'p UnitRule,
        dialect: &'p Dialect,
    ) -> Probe<'p> {
        Probe {
            schema: self.schema,
            labels: &self.labels,
            links: &self.links,
            block,
            rule,
            dialect,
        }
    }
}

/// Whether a unit of a block of `kind` is read back before it is written:
/// a paragraph, an item, or a paragraph of a quote. A row, and a line of a
/// fence or of an HTML block, is written as it stands.
pub(crate) fn reads_back(kind: BlockKind) -> bool {
    matches!(
        kind,
        BlockKind::Prose | BlockKind::BulletList | BlockKind::NumberedList | BlockKind::Blockquote
    )
}
