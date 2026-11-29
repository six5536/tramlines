//! A document as the engine reads it on its own: its frontmatter and its
//! body, parsed in a dialect, with nothing of a host.

use std::sync::LazyLock;

use crate::{
    Finding, Locator, RepoPath, Result, Spanned, Yaml,
    check::{self, CheckOptions, CheckOutput, DocView, Host, Took},
    edit::{self, AnchorEdit},
    grammar::Schema,
    markdown::{self, Body, Dialect, Segments, split_frontmatter},
    yaml,
};

// sokf:begin document
/// One document, parsed.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// The file.
    pub path: RepoPath,
    /// The text, LF.
    pub text: String,
    /// The frontmatter, when present and read.
    pub frontmatter: Option<Spanned>,
    /// Why the frontmatter could not be read, when it could not.
    pub problem: Option<Finding>,
    /// The body.
    pub body: Body,
    /// The markers.
    pub segments: Segments,
    /// The line the body starts on.
    pub body_line: usize,
}
// sokf:end document

impl Document {
    /// Parse `text`, the document at `path`, its markers as `dialect`
    /// spells them. A CRLF text, and a carriage return alone, are read as
    /// LF.
    // sokf:begin document
    pub fn parse(path: RepoPath, text: &str, dialect: &Dialect) -> Self {
        // sokf:end document
        // sokf-implements: MD-3_AC-1
        // sokf-implements: CLI-8_AC-1
        let mut text = text.replace("\r\n", "\n");
        // A carriage return alone is the same line ending in an older form,
        // and a line feed in its place moves no byte after it.
        if text.contains('\r') {
            text = text.replace('\r', "\n");
        }
        let split = split_frontmatter(&text);
        let (frontmatter, problem) = match split.frontmatter {
            // sokf-implements: MD-3_AC-4
            None => (None, None),
            Some((written, line)) => match yaml::parse(written, line) {
                Ok(y) => (Some(y), None),
                // YAML that parses and uses what the frontmatter refuses is
                // a fault of its own.
                // sokf-implements: MD-3_AC-3
                // sokf-implements: TL_53
                // sokf-implements: TL_123
                Err(e) => {
                    let criterion = if e.is_refused() { "TL_123" } else { "TL_53" };
                    (
                        None,
                        Some(Finding::error(
                            path.clone(),
                            Some(line - 1),
                            criterion,
                            format!("the frontmatter does not read: {e}"),
                        )),
                    )
                }
            },
        };
        // sokf-implements: MD-3_AC-2
        let segments = markdown::segments(split.body, split.body_line, dialect);
        let body = markdown::parse(split.body, split.body_line, &segments, dialect);
        let body_line = split.body_line;
        Document {
            path,
            text,
            frontmatter,
            problem,
            body,
            segments,
            body_line,
        }
    }

    /// The document checked against `schema` at the states its frontmatter
    /// holds, each finding ending with `locator`. A frontmatter that does
    /// not read is the first finding.
    // sokf:begin document
    pub fn check(&self, schema: &Schema, host: &dyn Host, locator: Locator) -> CheckOutput {
        // sokf:end document
        self.check_taking(schema, host, locator, false).0
    }

    /// As `check`, with each text that a rule took with no finding on it,
    /// where `record` asks for them, as the check of a complete example
    /// does.
    pub(crate) fn check_taking(
        &self,
        schema: &Schema,
        host: &dyn Host,
        locator: Locator,
        record: bool,
    ) -> (CheckOutput, Vec<Took>) {
        // sokf-implements: MD-3_AC-9
        let states = schema.states(self.frontmatter.as_ref());
        let (mut out, taken) = check::check_taking(
            self.view(),
            schema,
            &states,
            host,
            CheckOptions::default(),
            locator,
            record,
        );
        if let Some(problem) = &self.problem {
            out.findings.insert(0, problem.clone());
        }
        (out, taken)
    }

    /// The text with the repairs of `out` and the anchors its keys need
    /// applied, or `None` where they change nothing.
    // sokf:begin document
    pub fn repair(&self, out: &CheckOutput) -> Result<Option<String>> {
        // sokf:end document
        // sokf-implements: MD-3_AC-10
        let anchors = AnchorEdit {
            body: &self.body,
            placements: &out.anchors,
            text: &self.text,
            renames: &[],
        };
        let edits = edit::line_edits(
            &self.text,
            &self.segments,
            &out.repairs,
            &out.label_repairs,
            Some(&anchors),
        );
        if edits.is_empty() {
            return Ok(None);
        }
        let repaired = edit::apply(&self.text, &edits)?;
        Ok((repaired != self.text).then_some(repaired))
    }

    /// The index in `out.findings` of each finding that `repair` settles:
    /// each that a check of the repaired text, parsed in the dialect of
    /// `host`, no longer reports with the same severity, key, and message,
    /// then with its numbers aside, because a repair that removes a line
    /// renumbers the findings that name a line or a count of lines, then
    /// with its quoted texts aside too, because a repair that rewrites a
    /// text, such as a renamed heading, rewords a finding that quotes it.
    /// `host` and `locator` are those that checked `out`, and the dialect
    /// of `host` is the one that parsed the document. The number of
    /// indices is exact; where two findings read alike in a looser
    /// comparison, the index can name the one before the other. No index
    /// where the frontmatter does not read or the repairs change nothing.
    // sokf:begin document
    pub fn fixable(
        &self,
        schema: &Schema,
        host: &dyn Host,
        locator: Locator,
        out: &CheckOutput,
    ) -> Result<Vec<usize>> {
        // sokf:end document
        // sokf-implements: MD-3_AC-19
        if self.problem.is_some() {
            return Ok(Vec::new());
        }
        let Some(repaired) = self.repair(out)? else {
            return Ok(Vec::new());
        };
        let after = Document::parse(self.path.clone(), &repaired, &host.dialect())
            .check(schema, host, locator);
        let mut left: Vec<&Finding> = after.findings.iter().collect();
        let mut settled: Vec<Option<usize>> = (0..out.findings.len()).map(Some).collect();
        // A finding that the second check repeats word for word stays, then
        // one that it repeats with other numbers, then one that it repeats
        // with other quoted texts.
        let forms: [fn(&str) -> String; 3] = [str::to_owned, without_numbers, without_quotes];
        for words in forms {
            for (i, f) in out.findings.iter().enumerate() {
                if settled[i].is_none() {
                    continue;
                }
                let same = left.iter().position(|g| {
                    g.severity == f.severity
                        && g.criterion == f.criterion
                        && words(&g.message) == words(&f.message)
                });
                if let Some(at) = same {
                    left.swap_remove(at);
                    settled[i] = None;
                }
            }
        }
        Ok(settled.into_iter().flatten().collect())
    }

    /// The number of lines.
    pub fn line_count(&self) -> usize {
        self.text.lines().count()
    }

    /// What a check sees of the document. A markdown document always has
    /// frontmatter to check: one that is absent, or that is not a map, is
    /// checked as an empty map, so each key the schema demands is reported.
    /// One that does not read is not checked; its problem is the finding.
    // sokf:begin document
    pub fn view(&self) -> DocView<'_> {
        // sokf:end document
        // sokf-implements: TL_54
        // sokf-implements: TL_94
        // sokf-implements: MD-3_AC-5
        // sokf-implements: MD-3_AC-6
        // sokf-implements: MD-3_AC-7
        static EMPTY: LazyLock<Spanned> = LazyLock::new(|| Spanned::new(Yaml::Map(vec![]), 1));
        let frontmatter = match (&self.frontmatter, &self.problem) {
            (_, Some(_)) => None,
            (Some(f), None) if f.as_map().is_some() => Some(f),
            _ => Some(&*EMPTY),
        };
        DocView {
            path: &self.path,
            frontmatter,
            body: &self.body,
            segments: &self.segments,
            line_count: self.line_count(),
            text: &self.text,
            body_line: self.body_line,
        }
    }
}

/// `message` with each run of digits read as one `#`.
fn without_numbers(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    for c in message.chars() {
        if !c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('#') {
            out.push('#');
        }
    }
    out
}

/// `message` with each code span read as one ``` `` ```, and its numbers
/// aside, as `without_numbers` reads them.
fn without_quotes(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(open) = rest.find('`') {
        out.push_str(&rest[..open]);
        let ticks = rest[open..].len() - rest[open..].trim_start_matches('`').len();
        let after = &rest[open + ticks..];
        // A span closes at the next run of as many backticks, and a run
        // that none closes is text.
        let mut close = None;
        let mut at = 0;
        while let Some(i) = after[at..].find('`') {
            let start = at + i;
            let run = after[start..].len() - after[start..].trim_start_matches('`').len();
            if run == ticks {
                close = Some(start + run);
                break;
            }
            at = start + run;
        }
        if let Some(end) = close {
            out.push_str("``");
            rest = &after[end..];
        } else {
            out.push_str(&rest[open..open + ticks]);
            rest = after;
        }
    }
    out.push_str(rest);
    without_numbers(&out)
}
