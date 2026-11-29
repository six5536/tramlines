//! What a check sees of a document, and what the engine asks of its
//! host: everything that lies outside the document.

use super::{CheckOptions, CheckOutput};
use crate::{
    Locator, RepoPath, Spanned,
    grammar::States,
    markdown::{Body, Dialect, Segments},
};

// sokf:begin doc-view
/// What a check sees of a document, an example, or a file with no
/// frontmatter.
#[derive(Debug, Clone, Copy)]
pub struct DocView<'a> {
    /// The file, or the schema for an entry of its deprecated `examples`.
    pub path: &'a RepoPath,
    /// The frontmatter, when the document has one that is a map;
    /// `None` leaves the frontmatter unchecked.
    pub frontmatter: Option<&'a Spanned>,
    /// The body.
    pub body: &'a Body,
    /// The markers.
    pub segments: &'a Segments,
    /// The number of lines.
    pub line_count: usize,
    /// The whole text, LF.
    pub text: &'a str,
    /// The line the body starts on.
    pub body_line: usize,
}
// sokf:end doc-view

// sokf:begin host-answers
/// What a `source-pattern` is matched against, as the host reads a
/// reference or a region's target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject {
    /// This text.
    Text(String),
    /// A document, which a `source-pattern` never admits.
    Document,
    /// Nothing the host can tell; the rule does not apply.
    Unknown,
}
// sokf:end host-answers

// sokf-implements: MD-5_AC-9
// sokf-implements: MD-5_AC-13
// sokf-implements: MD-5_AC-14
// sokf-implements: MD-5_AC-21
// sokf-implements: MD-5_AC-22
// sokf:begin host
/// What the engine asks of its host in the middle of a check: everything
/// that lies outside the document.
pub trait Host: tramlines_core::frontmatter::Host {
    /// How the host spells its markers.
    fn dialect(&self) -> Dialect;

    /// What an image in the host's reference scheme shows: `reference` is
    /// the label after `<scheme>:`.
    fn image(&self, reference: &str) -> Subject;

    /// What a region's target names, as written in its open marker.
    fn region(&self, target: &str) -> Subject;

    /// The frontmatter that a skeleton at `states` starts and ends with;
    /// `None` when the documents have no frontmatter.
    fn skeleton_front(&self, _states: &States) -> Option<SkeletonFront> {
        Some(SkeletonFront::default())
    }

    /// The words of the label that `facts` describe, in the language of
    /// the schema, which a document writes between the label's square
    /// brackets, such as `Mensch` for the key `human` in German. Where the
    /// host gives none, which it does by default, or words that are blank,
    /// hold a square bracket, or begin with `^`, the label's key is its
    /// words.
    fn label_words(&self, _facts: &LabelFacts<'_>) -> Option<String> {
        None
    }

    /// The key of the label that a skeleton writes on each unit that
    /// carries one, such as `agent`, of `labels`, the keys that the schema
    /// declares. Where the host names none, which it does by default, or a
    /// key that `labels` lacks, a unit takes the label that the `text` of
    /// its rule carries, else the first of `labels`.
    fn skeleton_label(&self, _labels: &[String]) -> Option<String> {
        None
    }

    /// Whether the engine records in `CheckOutput::accepted` each unit that
    /// a unit rule accepts, for the host's rules to read. By default it
    /// records none, which costs a check nothing.
    fn records_accepted(&self) -> bool {
        false
    }

    /// The host's own rules on `doc` at `states`, run after the engine's.
    /// The host pushes each finding into `out`, ending a finding of a rule
    /// of the schema with `locator`, and each gate of its rules, which
    /// joins `CheckOutput::gates`. By default the host adds no rule.
    fn check(
        &self,
        _doc: &DocView<'_>,
        _states: &States,
        _options: CheckOptions,
        _locator: &Locator,
        _out: &mut CheckOutput,
    ) {
    }
}
// sokf:end host

// sokf:begin host-answers
/// The facts of one label that the host words: its key, and the language
/// of the schema.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LabelFacts<'a> {
    /// The key of the label, as the schema's `labels` writes it.
    pub key: &'a str,
    /// The `language` of the schema, a BCP 47 tag as the schema writes it,
    /// or `None` where the schema declares none. A tag's case has no
    /// meaning, so compare tags ignoring case.
    pub language: Option<&'a str>,
}

impl<'a> LabelFacts<'a> {
    /// The facts of a label, for a host's own tests of its words.
    pub fn new(key: &'a str, language: Option<&'a str>) -> Self {
        LabelFacts { key, language }
    }
}

/// The host's part of a skeleton's frontmatter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkeletonFront {
    /// The keys written first, in order, each with the value the host
    /// seeds it with. A `const` and an `id` that its template renders from
    /// the states alone win over the seed, and a value that the host gives
    /// for the document wins over all but a `const`.
    pub leading: Vec<(String, Option<String>)>,
    /// The lines written after every key, before the closing fence.
    pub trailing: Vec<String>,
}
// sokf:end host-answers

// sokf-implements: MD-5_AC-10
// sokf-implements: MD-5_AC-11
// sokf:begin host-answers
/// A host that knows nothing beyond the document: every question is
/// unknown, and the engine's markers are in the default dialect.
#[derive(Debug, Clone, Copy, Default)]
pub struct NullHost;

impl Host for NullHost {
    fn dialect(&self) -> Dialect {
        Dialect::default()
    }

    fn image(&self, _: &str) -> Subject {
        Subject::Unknown
    }

    fn region(&self, _: &str) -> Subject {
        Subject::Unknown
    }
}
// sokf:end host-answers

// sokf-implements: MD-5_AC-11
impl tramlines_core::frontmatter::Host for NullHost {
    fn scalar_format(&self, _: &str, _: &str) -> Option<Result<(), String>> {
        None
    }

    fn reserved_keys(&self) -> &[&str] {
        &[]
    }
}
