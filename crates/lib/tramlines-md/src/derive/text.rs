//! Where the text of a unit of a skeleton comes from, the keys that it
//! captures, and the texts that no unit of their kind can hold.

use std::{collections::BTreeMap, ops::Range};

use regex::Regex;

use super::Deriver;
use crate::{
    check,
    grammar::{Block, KeyText, Section, Shape, Squashed, Text, Unit, squash},
    markdown::{self, BlockKind, Reading},
};

/// One reason for which a unit bound to a frontmatter value refuses the
/// value that the skeleton writes for it (`TLMD_324`).
pub(super) struct ValueFault {
    /// The frontmatter key.
    key: String,
    /// The line of the unit's rule in the schema.
    line: usize,
    /// What the refusal says.
    what: String,
    /// Whether the check reports the reason as an error.
    error: bool,
}

/// How a key is read out of a text as the check reads it: the reading of
/// the text, the regex of the shape as read, and the name of its group.
#[derive(Debug, Clone)]
pub(super) struct KeyReader {
    /// The regex of the shape as read that holds the key.
    pub regex: Regex,
    /// The group's name.
    pub name: String,
    /// How the rule reads a text (`TLMD_259`).
    pub read: fn(&str) -> Reading,
    /// Whether the rule reads its text as written, as a line of a fence.
    pub verbatim: bool,
}

impl KeyReader {
    /// The key of `shape`, a shape as read, named `name`, in a text that
    /// `read` reads, as written where `verbatim`, where the shape has a
    /// regex.
    pub(super) fn of(
        shape: &Shape,
        name: &str,
        read: fn(&str) -> Reading,
        verbatim: bool,
    ) -> Option<KeyReader> {
        Some(KeyReader {
            regex: shape.regex()?.clone(),
            name: name.to_string(),
            read,
            verbatim,
        })
    }

    /// The key that the reader captures from `text`, as written, in the
    /// reading of `text` squashed, as the check captures it (`TL_23`), with
    /// the bytes of `text` that the key stands for. A line of a fence is
    /// read without its indent (`TLMD_6`); no other unit's text starts with
    /// one.
    fn find(&self, text: &str) -> Option<(String, Range<usize>)> {
        let body = text.trim_start();
        let indent = text.len() - body.len();
        let reading = (self.read)(body);
        let squashed = Squashed::mapped(&reading.text, &reading.map);
        let at = self.regex.captures(&squashed.text)?.name(&self.name)?;
        let start = squashed.original(at.start());
        let span = reading.span_of(body, start, squashed.original(at.end()));
        Some((
            at.as_str().to_string(),
            indent + span.start..indent + span.end,
        ))
    }

    /// The key that the reader captures from `text`, with the bytes of
    /// `text` that it stands for, as the comparison of two keys reads it
    /// (`TLMD_287`).
    pub(super) fn key_text(&self, text: &str) -> Option<KeyText> {
        let (key, at) = self.find(text)?;
        Some(KeyText::new(&key, &text[at], self.verbatim))
    }
}

impl Deriver<'_> {
    /// The text of a unit of `block` that `rule` fixes: its `text`, or the
    /// frontmatter value that it binds, which `keeps` has found written.
    pub(super) fn unit_text(&mut self, block: &Block, rule: Option<&Unit>) -> String {
        let line = rule.map_or(block.common.line, |r| r.common.line);
        match rule.and_then(|r| r.shape.as_ref()) {
            Some(Shape::Text(Text::Literal(t))) => {
                self.bound_text(block, line, t, "the `text` of a unit rule")
            }
            Some(Shape::Text(Text::From(key))) => {
                let value = self.values.get(key).cloned().unwrap_or_default();
                let subject =
                    format!("the value that the skeleton writes for the frontmatter `{key}`");
                self.bound_text(block, line, &value, &subject)
            }
            _ => String::new(),
        }
    }

    /// `text`, the text that a rule of `block` fixes, as the skeleton writes
    /// it: squashed, as the check reads it, and written to read as a unit of
    /// its kind (`TLMD_275`), or refused where no unit of its kind holds it
    /// (`TLMD_277`). `subject` names the text.
    // sokf-implements: TLMD_275
    // sokf-implements: TLMD_277
    fn bound_text(&mut self, block: &Block, line: usize, text: &str, subject: &str) -> String {
        match unwritable(block.kind, text, subject) {
            Ok(written) => written,
            Err(why) => {
                self.refuse_on(line, "TLMD_277", why);
                squash(text)
            }
        }
    }

    /// Refuse each text that the schema fixes, and each value that the
    /// skeleton writes for a frontmatter key, where a paragraph or an item
    /// bound to it in a part that the states admit can't hold it, whether or
    /// not the skeleton writes that part: no document at these states holds
    /// the value, so none can start from it.
    // sokf-implements: TLMD_277
    // sokf-implements: MD-17_AC-8
    pub(super) fn bound_elsewhere(&mut self) {
        let schema = self.schema;
        if let Some(p) = &schema.preamble
            && p.common.only.admits(self.states)
        {
            self.bound_in(p.blocks.as_deref());
        }
        // A section with a `parent` stands only inside its parent, so it is
        // read through the parent, as the skeleton writes it.
        for section in schema.sections.iter().filter(|s| s.parent.is_none()) {
            self.bound_under(section);
        }
        self.refuse_values();
    }

    /// Refuse each value that a unit bound to it refuses with an error, once
    /// for each key, at the first unit that refuses it, with that unit's
    /// first reason, as the check of a document reports one finding on the
    /// value with the first reason of its units (`TLMD_312`, `TLMD_324`).
    // sokf-implements: TLMD_324
    // sokf-implements: MD-17_AC-10
    fn refuse_values(&mut self) {
        let faults = std::mem::take(&mut self.value_faults);
        let mut keys: Vec<&str> = Vec::new();
        for f in &faults {
            if !keys.contains(&f.key.as_str()) {
                keys.push(&f.key);
            }
        }
        for key in keys {
            let mut of_key = faults.iter().filter(|f| f.key == key);
            let first = of_key.clone().next();
            if let Some(first) = first
                && of_key.any(|f| f.error)
            {
                self.refuse_on(first.line, "TLMD_324", first.what.clone());
            }
        }
    }

    /// `bound_elsewhere` for `section`, where the states admit it, and each
    /// section whose `parent` it is.
    fn bound_under(&mut self, section: &Section) {
        if !section.common.only.admits(self.states) {
            return;
        }
        self.bound_in(section.blocks.as_deref());
        let Some(id) = &section.rule_id else {
            return;
        };
        let schema = self.schema;
        for child in schema
            .sections
            .iter()
            .filter(|s| s.parent.as_ref() == Some(id))
        {
            self.bound_under(child);
        }
    }

    /// `bound_elsewhere` for the blocks `blocks` and every block inside, but
    /// a block or a rule that the states exclude, or whose hard `max` of
    /// zero bans each unit, which no document holds.
    fn bound_in(&mut self, blocks: Option<&[Block]>) {
        for block in blocks.unwrap_or(&[]) {
            if !block.common.only.admits(self.states) || block.hard_max() == Some(0) {
                continue;
            }
            self.bound_in(block.blocks.as_deref());
            // The check reports a ban as it reads each unit, before the
            // blocks that the unit holds, and the inline HTML of a block
            // after all its units, so the faults follow in that order.
            let mut html = Vec::new();
            for rule in block.units() {
                if !rule.common.only.admits(self.states) || rule.hard_max() == Some(0) {
                    continue;
                }
                if self.keeps(Some(rule)) {
                    self.unit_text(block, Some(rule));
                    let (ban, of_html) = self.value_refused(block, rule);
                    self.value_faults.extend(ban);
                    html.extend(of_html);
                }
                self.bound_in(rule.blocks.as_deref());
            }
            self.value_faults.extend(html);
        }
    }

    /// The faults for which the paragraph or the item that `rule` binds to
    /// a value that the skeleton writes refuses the value: a ban of the
    /// rule, and inline HTML that `block` doesn't accept, as the check of a
    /// document reports them on the value. A value that no unit of the kind
    /// can hold is `TLMD_277`'s.
    fn value_refused(
        &self,
        block: &Block,
        rule: &Unit,
    ) -> (Option<ValueFault>, Option<ValueFault>) {
        let Some(Shape::Text(Text::From(key))) = &rule.shape else {
            return (None, None);
        };
        let (Some(marker), Some(value)) = (marker_of(block.kind), self.values.get(key)) else {
            return (None, None);
        };
        let subject = format!("the value that the skeleton writes for the frontmatter `{key}`");
        let Ok(written) = unwritable(block.kind, value, &subject) else {
            return (None, None);
        };
        let example = self
            .schema
            .taken
            .units
            .at(&rule.index, self.states)
            .filter(|e| !e.is_empty());
        let line = format!("{marker}{written}\n");
        let refused = check::refused_value(block, rule, &line, &self.host.dialect(), example);
        let shown = crate::text::code(&squash(value));
        let noun = check::unit_of(block.kind);
        let fault = |(why, error): (String, bool)| ValueFault {
            key: key.clone(),
            line: rule.common.line,
            what: format!(
                "{subject} holds {shown}, which the {noun} bound to it can't hold: {why}"
            ),
            error,
        };
        (refused.ban.map(fault), refused.html.map(fault))
    }

    /// How `rule` reads a key out of `text` as the check reads it: in the
    /// reading of the rule, through its own shape as read and `key`, or the
    /// shape of its format as read that the reading takes and the format's
    /// key (`TLMD_259`).
    // sokf-implements: TLMD_259
    fn key_reader(&self, rule: &Unit, text: &str) -> Option<KeyReader> {
        if let Some(shape) = rule.matcher() {
            return KeyReader::of(
                shape,
                rule.key.as_deref()?,
                rule.reader(),
                !rule.reads_prose,
            );
        }
        let format = self.schema.formats_of(rule).get(rule.format.as_ref()?)?;
        let name = rule.key.as_ref().or(format.key.as_ref())?;
        let (shape, _) = format.shape_for(&squash(&rule.read_text(text.trim_start())))?;
        KeyReader::of(shape, name, rule.reader(), !rule.reads_prose)
    }

    /// Record the key `rule` captures from `text` under the name that the
    /// check files it under: the rule's `key-of`, else the `rule-id` of
    /// its block, its group, or its section.
    pub(super) fn record_capture(&mut self, block: &Block, rule: &Unit, text: &str) {
        let key = self
            .key_reader(rule, text)
            .and_then(|reader| reader.key_text(text));
        let id = rule
            .files_under(&[block.rule_id.as_deref(), self.group_rule.as_deref()])
            .map(str::to_string);
        self.record(id.as_ref(), key);
    }

    /// Record `key` against the block's `rule-id`, else the enclosing
    /// section's, which is how the checker attributes a capture.
    pub(super) fn record(&mut self, rule_id: Option<&String>, key: Option<KeyText>) {
        let id = rule_id.or(self.section_rule.as_ref());
        if let (Some(id), Some(key)) = (id, key) {
            self.keys.entry(id.clone()).or_default().push(key);
        }
    }

    /// The keys a pairing reads: those that its rules captured inside the
    /// occurrence of the parent being written, or every key outside one,
    /// each distinct key once, rule by rule (`TLMD_197`), a key of another
    /// reading with its plain text the same key (`TLMD_287`).
    pub(super) fn keys_in_scope(&self, rule_ids: &[String]) -> Vec<KeyText> {
        let mut out: Vec<KeyText> = Vec::new();
        for rule_id in rule_ids {
            let from = self
                .scope
                .as_ref()
                .and_then(|s| s.get(rule_id).copied())
                .unwrap_or(0);
            for key in self.keys.get(rule_id).into_iter().flatten().skip(from) {
                if !out.iter().any(|k| k.same(key)) {
                    out.push(key.clone());
                }
            }
        }
        out
    }

    /// How many keys each rule has captured so far: where a scope begins.
    pub(super) fn key_counts(&self) -> BTreeMap<String, usize> {
        self.keys
            .iter()
            .map(|(k, v)| (k.clone(), v.len()))
            .collect()
    }
}

/// `text`, a text that a rule of a block of `kind` fixes, as a unit of that
/// kind writes it: squashed, as the check reads it, and written to read as
/// a unit of its kind (`TLMD_275`), or, where no unit of its kind holds it,
/// why, with `subject` naming the text (`TLMD_277`). A line of a fence or of
/// an HTML block, a row, and any unit other than a paragraph, an item or a
/// quote's paragraph reads as written.
pub(crate) fn unwritable(
    kind: BlockKind,
    text: &str,
    subject: &str,
) -> std::result::Result<String, String> {
    let Some(marker) = marker_of(kind) else {
        return Ok(text.to_string());
    };
    let text = squash(text);
    match markdown::unit_written(marker, &text) {
        Ok(written) => Ok(written.into_owned()),
        Err(why) => Err(why.said(subject, &text, check::unit_of(kind))),
    }
}

/// The marker that a unit of a block of `kind` writes before its text,
/// where the unit is a paragraph, an item, or a quote's paragraph.
fn marker_of(kind: BlockKind) -> Option<&'static str> {
    match kind {
        BlockKind::BulletList => Some("- "),
        BlockKind::NumberedList => Some("1. "),
        BlockKind::Blockquote => Some("> "),
        BlockKind::Prose => Some(""),
        _ => None,
    }
}
