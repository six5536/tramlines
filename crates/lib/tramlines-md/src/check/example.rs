//! The example of a format, and of each of its variants, against the
//! format (grammar `format`, `format-variant`). A format is the one part of
//! a schema that keeps an example of its own, because several schemas share
//! it, and a failure of its shape shows that example.

use std::{borrow::Cow, ops::Range};

use super::label;
use crate::{
    Finding, RepoPath,
    grammar::{
        Format, FormatMatch, FormatRegistry, FormatSource, Schema, Shape, Squashed, read, read_row,
        row_code_spans, row_reading,
    },
    markdown::{self, Reading},
    text,
};

/// The examples of the formats that `schema` sees, each against its format
/// as the rules that bind it read a unit, reported on `path`: at the line of
/// the format or its variant for a format of the schema's own, and at the
/// schema's first line, naming the layer, for a format of the host's
/// layer. A formats file that the caller names, and a formats file of a
/// pack, is checked on that file, with `check_formats`.
// sokf-implements: TL_65
// sokf-implements: MD-6_AC-8
pub(super) fn schema_formats(schema: &Schema, path: &RepoPath) -> Vec<Finding> {
    let mut out = Vec::new();
    // A format's example reads as the rules that bind the format read a
    // unit: as prose, in its reading, against the format as read, as a row,
    // cell by cell, or as a line of a fence, as written (TLMD_259).
    let bound = schema.bound_formats();
    for (name, (format, source)) in &schema.core.formats.entries {
        if matches!(source, FormatSource::File(_) | FormatSource::Pack(_)) {
            continue;
        }
        let reads: Vec<Reads> = [
            (bound.prose.contains(name), Reads::Prose),
            (bound.rows.contains(name), Reads::Row),
            (bound.lines.contains(name), Reads::Lines),
        ]
        .into_iter()
        .filter_map(|(bound, reads)| bound.then_some(reads))
        .collect();
        let own = matches!(source, FormatSource::Schema(_));
        let layer = if own {
            String::new()
        } else {
            format!(" ({})", source.label())
        };
        for (criterion, message, line) in format_failures(name, format, &layer, &reads) {
            let at = if own { line } else { schema.core.line };
            out.push(Finding::error(path.clone(), Some(at), criterion, message));
        }
    }
    out
}

/// The example of each format of `registry` that `source` wrote, against
/// its format, reported on `path` at the line of the format or its variant,
/// and the warnings on its patterns, at the line of the format or of a
/// ban's entry.
// sokf-implements: TL_43
// sokf-implements: TL_65
pub fn check_formats(
    registry: &FormatRegistry,
    source: &FormatSource,
    path: &RepoPath,
) -> Vec<Finding> {
    registry
        .entries
        .iter()
        .filter(|(_, (_, s))| s == source)
        .flat_map(|(name, (format, _))| {
            // A file of formats names no rule that binds them, so an example
            // fails only where it fails both as prose and as a line.
            format_failures(name, format, "", &[])
                .into_iter()
                .map(|(criterion, message, line)| {
                    Finding::error(path.clone(), Some(line), criterion, message)
                })
        })
        .chain(super::spelling::check_formats(registry, source, path))
        .collect()
}

/// How a rule that binds a format reads a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reads {
    /// A rule of prose other than a table row: in its reading, as a
    /// paragraph alone.
    Prose,
    /// A rule of a table row: in its reading, cell by cell.
    Row,
    /// A rule of the lines of a fence: as written.
    Lines,
}

impl Reads {
    /// A text as such a rule reads it, with the map of its bytes.
    fn reading(self, text: &str) -> Reading {
        match self {
            Reads::Prose => markdown::reading(text),
            Reads::Row => row_reading(text),
            Reads::Lines => Reading::written(text),
        }
    }

    /// The format as such a rule reads it: its shapes as read, or as
    /// written for a line of a fence.
    fn format(self, format: &Format) -> Cow<'_, Format> {
        match self {
            Reads::Prose => Cow::Owned(format.read_with(&read)),
            Reads::Row => Cow::Owned(format.read_with(&read_row)),
            Reads::Lines => Cow::Borrowed(format),
        }
    }

    /// The code spans of `text`, an example as such a rule reads it: those
    /// of each cell alone for a row, those of the text as one line for other
    /// prose, and none for a line of a fence, whose backticks are text.
    fn code_spans(self, text: &str) -> Vec<Range<usize>> {
        match self {
            Reads::Row => row_code_spans(text),
            Reads::Prose => markdown::code_spans_in(text),
            Reads::Lines => Vec::new(),
        }
    }
}

/// One failure of an example of a format: its criterion, its message, and
/// the line of the format or of its variant.
type FormatFailure = (&'static str, String, usize);

/// The failures of the examples of the format `name`, as each rule that
/// binds it reads them, `reads`, each against the format as that rule reads
/// it, one failure for each message, or, where no rule is known to bind it,
/// its failures as prose only where it fails as a line too.
fn format_failures(
    name: &str,
    format: &Format,
    layer: &str,
    reads: &[Reads],
) -> Vec<FormatFailure> {
    let failures = |r: Reads| format_examples(name, &r.format(format), layer, r);
    if reads.is_empty() {
        let failed = failures(Reads::Prose);
        return if failed.is_empty() || failures(Reads::Lines).is_empty() {
            Vec::new()
        } else {
            failed
        };
    }
    let mut failed: Vec<FormatFailure> = Vec::new();
    for &r in reads {
        for f in failures(r) {
            if !failed.iter().any(|g| g.1 == f.1) {
                failed.push(f);
            }
        }
    }
    failed
}

/// The failures of the examples of the format `name`: each criterion, its
/// message, and the line of the format, or of the variant whose example it
/// is. `layer` names a
/// farther layer in the message.
fn format_examples(name: &str, format: &Format, layer: &str, reads: Reads) -> Vec<FormatFailure> {
    // The example as the rules read it, mapped to the example as written,
    // which a failure quotes.
    let read_line = |text: &str| written(text, &reads.reading(text));
    let mut out = Vec::new();
    let line_of = |variant: Option<&str>| {
        variant
            .and_then(|v| format.raw.get("variants")?.get(v))
            .map_or(format.raw.line, |node| node.line)
    };
    // An example is written as its line stands, a fence's indent and all;
    // every shape reads it squashed (TL_23). A variant's example speaks for
    // its own variant, so it is held to that one first.
    let examples: Vec<(Option<(&str, &Shape)>, &str)> = match &format.example {
        Some(example) => vec![(None, example.as_str())],
        None => format
            .variants
            .iter()
            .map(|(vi, v)| (Some((vi.as_str(), &v.shape)), v.example.as_str()))
            .collect(),
    };
    for (own, line) in examples {
        let quoted = read_line(line);
        let text = quoted.squashed.text.clone();
        // The bans leave out the code spans of the example as the rule
        // reads it: of a paragraph or of a row, and none of a line of a
        // fence.
        // sokf-implements: TLMD_111
        let code = reads.code_spans(&text);
        let masked = markdown::mask_code(&text, &code);
        let checked = quoted.quoting(|q| format.check_quoting(&text, &masked, "line", q));
        let problem = match (own, checked) {
            (Some((vi, shape)), _) if !shape.matches(&text, |_| None) => Some(format!(
                "the example {} of variant `{vi}` of format `{name}`{layer} does not match its own variant: it {}", text::code(line),
                quoted.quoting(|q| shape.failure_quoting(&text, q))
            )),
            // The failure of a format shows its examples, which here are
            // the one that failed, so the example check leaves them out.
            (_, FormatMatch::Fail(reason) | FormatMatch::Refused(reason)) => {
                let reason = without_example(&reason);
                Some(format!("the example {} of format `{name}`{layer} {reason}", text::code(line)))
            }
            // The example speaks for the key as well as the shape, so one
            // that captures no key fails its format.
            // sokf-implements: TL_65
            (_, FormatMatch::Ok(None)) => format.key.as_ref().map(|key| {
                format!(
                    "the example {} of format `{name}`{layer} carries no key: the format captures `{key}`", text::code(line)
                )
            }),
            (_, FormatMatch::Ok(Some(_))) => None,
        };
        if let Some(message) = problem {
            out.push(("TL_65", message, line_of(own.map(|(vi, _)| vi))));
        }
    }
    // Each variant's example tells it from the others, so a line is the
    // variant it reads as, and a failure names the one it meant. An example
    // that fails its own variant is reported above.
    // sokf-implements: TL_43
    for (i, (vi, variant)) in format.variants.iter().enumerate() {
        let text = read_line(&variant.example).squashed.text;
        if !variant.shape.matches(&text, |_| None) {
            continue;
        }
        for (j, (vj, other)) in format.variants.iter().enumerate() {
            if i != j && other.shape.matches(&text, |_| None) {
                out.push((
                    "TL_43",
                    format!(
                        "the example of variant `{vi}` of format `{name}`{layer} also matches variant `{vj}`"
                    ),
                    line_of(Some(vi)),
                ));
            }
        }
    }
    out
}

/// `reason`, the failure of a format, without the example of the format
/// that it ends with, where a finding names that example already.
fn without_example(reason: &str) -> &str {
    reason
        .rsplit_once("; a line of this kind reads ")
        .or_else(|| reason.rsplit_once(" A line of this kind reads "))
        .map_or(reason, |(why, _)| why)
}

/// `text`, an example as written, and `reading`, its reading, as a check
/// reads a unit: squashed, the reading mapped to the text, by which a
/// failure quotes the example as written.
fn written(text: &str, reading: &Reading) -> label::Read {
    label::Read {
        squashed: Squashed::mapped(&reading.text, &reading.map),
        label: None,
        shown: Squashed::new(text),
    }
}
