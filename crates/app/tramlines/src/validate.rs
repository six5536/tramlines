//! `tramlines validate`: the schema against its grammar and its own
//! examples, and the guidance beside it against its sections, then each
//! document against the schema, repaired first with `--fix`, then the
//! complete examples beside the schema.

use std::path::{Path, PathBuf};

use tramlines_md::{
    Finding, Locator, RepoPath,
    check::{self, CheckOutput, ExampleText, GuidanceText, Host, example},
    document::Document,
    grammar::{FormatSource, Schema},
    markdown::Dialect,
    text,
};

use crate::{
    Stop,
    cli::ValidateArgs,
    load::{self, is_stdin},
    report::{self, Report},
    texts::{Texts, Words},
};

/// Check the schema and every document, print the report, and give the
/// exit code.
// sokf-implements: CLI-1_AC-1
// sokf-implements: TL_85
// sokf-implements: TL_93
pub fn validate(args: &ValidateArgs) -> Result<u8, Stop> {
    let piped = args.docs.iter().filter(|d| is_stdin(d)).count();
    // sokf-implements: CLI-11_AC-3
    if piped > 1 {
        return Err(Stop::plain("`-` is named more than once".into()));
    }
    // sokf-implements: CLI-11_AC-5
    if args.fix && piped == 1 && (args.json || args.github) {
        return Err(Stop::plain(
            "`--fix` with `-` takes no `--json` and no `--github`".into(),
        ));
    }
    // A query that does not compile stops the run before `--fix` writes a file.
    let query = args.query.as_deref().map(report::compile).transpose()?;
    // With `--fix`, a document on standard input goes back to stdout, and
    // the report to stderr, whatever the run finds.
    let pipe = args.fix && piped == 1;
    // Only the text report prints the count of fixable findings.
    let text_report = !args.json && !args.github && args.query.is_none();
    // A document named twice is one document, checked and repaired once.
    // sokf-implements: CLI-1_AC-13
    let mut docs: Vec<&PathBuf> = Vec::new();
    for doc in &args.docs {
        if !docs.contains(&doc) {
            docs.push(doc);
        }
    }
    // Every document has a format before any is read.
    // sokf-implements: CLI-3_AC-3
    for doc in &docs {
        load::format_of(doc, args.format.as_deref())?;
    }
    let engine = load::engine(args.formats.as_deref())?;
    // The words of each label come from the file of texts, as they do for
    // `tramlines new`, so a document that it starts passes.
    // sokf-implements: CLI-17_AC-4
    let texts = Texts::load(args.texts.as_deref())?;
    let host = Words(&texts);
    let id = load::schema_id(&args.schema);
    // sokf-implements: CLI-1_AC-7
    // sokf-implements: CLI-4_AC-2
    let shown = |p: &Path| p.display().to_string();
    let mut report = Report::default();
    // The formats file holds its own examples, so their faults sit on it.
    // sokf-implements: CLI-2_AC-6
    if let Some(path) = args.formats.as_deref() {
        let source = FormatSource::File(path.display().to_string());
        report.add(
            &shown(path),
            example::check_formats(&engine.registry, &source, &RepoPath::root()),
        );
    }
    // The repaired document on standard input, which goes to stdout.
    let mut repaired_stdin = None;
    // sokf-implements: CLI-1_AC-4
    match load::schema(&engine, &args.schema)? {
        // sokf-implements: CLI-1_AC-5
        Err(findings) => {
            report.add(&shown(&args.schema), findings);
            if pipe {
                repaired_stdin = Some(load::read_doc(Path::new("-"))?);
            }
        }
        Ok(mut schema) => {
            self_check(&args.schema, &mut schema, (&host, &id), &mut report)?;
            // Every document and every example is read before any is
            // rewritten, so a file that does not read stops the run with no
            // file changed.
            // sokf-implements: CLI-9_AC-5
            let texts = docs
                .iter()
                .map(|d| load::read_doc(d))
                .collect::<Result<Vec<_>, _>>()?;
            let examples = Examples::read(&args.schema, &schema, &docs, &texts)?;
            // The examples are checked before any document, so that a
            // finding on a document shows a text that its rule took in one.
            // sokf-implements: CLI-7_AC-2
            let first = examples.check(&mut schema, &host, &id, |i| examples.texts[i].clone());
            // The text of each document as the run leaves it, and its
            // findings.
            let mut done: Vec<Done> = Vec::new();
            // sokf-implements: CLI-1_AC-11
            for (doc, text) in docs.iter().copied().zip(texts) {
                // The engine reads a document without its byte order mark,
                // and a repaired document keeps it.
                // sokf-implements: CLI-8_AC-3
                // sokf-implements: CLI-8_AC-4
                let body = text.strip_prefix(load::BOM).unwrap_or(&text);
                let bom = &text[..text.len() - body.len()];
                let (body, findings) = if args.fix {
                    fix(&schema, &host, &id, doc, bom, body, &mut report)?
                } else {
                    let (parsed, out) = check(&schema, &host, &id, body);
                    // A repair that fails is a defect of the build, which a
                    // run of `--fix` reports; here it settles nothing.
                    // sokf-implements: CLI-4_AC-13
                    if text_report {
                        let fixable = parsed
                            .fixable(&schema, &host, Locator::schema(&id), &out)
                            .unwrap_or_default();
                        report.fixable(fixable.iter().map(|&i| &out.findings[i]));
                    }
                    (body.to_string(), out.findings)
                };
                if pipe && is_stdin(doc) {
                    repaired_stdin = Some(format!("{bom}{body}"));
                }
                done.push(Done {
                    shown: shown(doc),
                    text: body,
                    findings,
                });
            }
            // sokf-implements: CLI-1_AC-14
            let found = examples.after_repairs(&mut schema, (&host, &id), &mut done, first);
            for d in &done {
                report.add(&d.shown, d.findings.clone());
            }
            examples.report(found, &shown(&args.schema), &done, &mut report);
        }
    }
    report.finish();
    // sokf-implements: CLI-5_AC-1
    let code = u8::from(report.has_errors());
    // sokf-implements: CLI-11_AC-4
    if pipe {
        print!("{}", repaired_stdin.unwrap_or_default());
        eprint!("{}", report.text(args.warnings));
    // sokf-implements: CLI-10_AC-3
    } else if let Some(expr) = &query {
        print!("{}", report::query(expr, &report.json())?);
    } else if args.json {
        println!("{}", report.json());
    } else if args.github {
        print!("{}", report.github(args.warnings));
    } else {
        print!("{}", report.text(args.warnings));
    }
    Ok(code)
}

/// Check `schema`, compiled from `path`, against itself, and the guidance
/// beside it, where it has one, against its sections, which keeps the
/// guidance in `schema`. Each finding goes to `report`, on the schema or on
/// the file of the guidance.
fn self_check(
    path: &Path,
    schema: &mut Schema,
    (host, id): (&dyn Host, &str),
    report: &mut Report,
) -> Result<(), Stop> {
    report.add(
        &path.display().to_string(),
        // sokf-implements: CLI-1_AC-6
        check::check_schema(schema, host, &RepoPath::root(), id),
    );
    // sokf-implements: CLI-1_AC-16
    if let Some((beside, text)) = load::guidance(path)? {
        let guidance = GuidanceText {
            path: beside.path,
            line: 1,
            text,
        };
        report.add(&beside.shown, check::check_guidance(schema, guidance, host));
    }
    Ok(())
}

/// A document as the run leaves it.
struct Done {
    /// The document as the report names it.
    shown: String,
    /// Its text, without a byte order mark, as the repairs leave it.
    text: String,
    /// Its findings.
    findings: Vec<Finding>,
}

/// The complete examples beside the schema, read before any document is
/// rewritten.
struct Examples {
    /// The examples, as the command finds them.
    found: Vec<load::Beside>,
    /// The text of each as the run reads it: the text of its file, or the
    /// text of the document that it is, without a byte order mark, where
    /// the command line names it.
    texts: Vec<String>,
    /// The place among the documents of the command line of each example
    /// that the command line names as a document.
    named: Vec<Option<usize>>,
}

impl Examples {
    /// The examples of `schema`, compiled from `path`, and which of `docs`,
    /// whose texts `doc_texts` holds, each one is.
    fn read(
        path: &Path,
        schema: &Schema,
        docs: &[&PathBuf],
        doc_texts: &[String],
    ) -> Result<Self, Stop> {
        let (found, mut texts): (Vec<_>, Vec<_>) =
            load::examples(path, schema)?.into_iter().unzip();
        let named: Vec<Option<usize>> = found
            .iter()
            .map(|b| docs.iter().position(|d| same_file(d, &b.file)))
            .collect();
        // An example that the command line names is read as the document,
        // as the engine reads a document: without its byte order mark.
        for (text, d) in texts.iter_mut().zip(&named) {
            if let Some(d) = d {
                let read = &doc_texts[*d];
                *text = read.strip_prefix(load::BOM).unwrap_or(read).to_string();
            }
        }
        Ok(Examples {
            found,
            texts,
            named,
        })
    }

    /// The findings of the examples of `schema` with `host`, which keep the
    /// texts that the rules took in them in `schema`: each example as
    /// `text` gives it by its place, and each example whose name spells
    /// other states than it holds.
    fn check(
        &self,
        schema: &mut Schema,
        host: &dyn Host,
        id: &str,
        text: impl Fn(usize) -> String,
    ) -> Vec<Finding> {
        let texts = self
            .found
            .iter()
            .enumerate()
            .map(|(i, b)| ExampleText {
                path: b.path.clone(),
                text: text(i),
            })
            .collect();
        let mut found = check::check_examples(schema, texts, host, &RepoPath::root(), id);
        found.extend(load::misnamed(schema, id));
        found
    }

    /// The findings of the examples: `first`, those of their check before
    /// the documents, or, where `--fix` rewrote an example that the command
    /// line names as a document, those of a check of the examples as `done`
    /// leaves them, after which each document of `done` is checked again,
    /// so that its findings quote the same examples.
    fn after_repairs(
        &self,
        schema: &mut Schema,
        (host, id): (&dyn Host, &str),
        done: &mut [Done],
        first: Vec<Finding>,
    ) -> Vec<Finding> {
        let as_left = |i: usize| {
            self.named[i].map_or_else(|| self.texts[i].clone(), |d| done[d].text.clone())
        };
        if (0..self.found.len()).all(|i| as_left(i) == self.texts[i]) {
            return first;
        }
        let found = self.check(schema, host, id, as_left);
        for d in done.iter_mut() {
            d.findings = check(schema, host, id, &d.text).1.findings;
        }
        found
    }

    /// Add `found`, the findings of the examples, which `shown` names, to
    /// `report`, each example that the command line names as a document in
    /// its spelling there, and a finding that the check of that document
    /// already reported once.
    fn report(self, found: Vec<Finding>, shown: &str, done: &[Done], report: &mut Report) {
        // Each example as the report names it: in the spelling of the
        // document that it is, where the command line names it.
        let names: Vec<&str> = self
            .found
            .iter()
            .zip(&self.named)
            .map(|(b, named)| named.map_or(b.shown.as_str(), |d| done[d].shown.as_str()))
            .collect();
        for mut f in found {
            // A finding that names another example names it as the report
            // does, not at the path that the engine parsed it at.
            if f.criterion == "TL_146" {
                for (b, name) in self.found.iter().zip(&names) {
                    f.message = f
                        .message
                        .replace(&text::code(b.path.as_str()), &text::code(name));
                }
            }
            let Some(i) = self.found.iter().position(|b| b.path == f.path) else {
                report.add(shown, [f]);
                continue;
            };
            match self.named[i].map(|d| &done[d]) {
                Some(doc) if doc.findings.iter().any(|g| same_finding(g, &f)) => {}
                _ => report.add(names[i], [f]),
            }
        }
    }
}

/// Whether `doc`, as the command line names it, is the file `file`.
fn same_file(doc: &Path, file: &Path) -> bool {
    !is_stdin(doc)
        && match (std::fs::canonicalize(doc), std::fs::canonicalize(file)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
}

/// Whether two findings are one, whatever path each is on.
fn same_finding(a: &Finding, b: &Finding) -> bool {
    (a.line, a.severity, &a.criterion, &a.message) == (b.line, b.severity, &b.criterion, &b.message)
}

/// The document as parsed, and its check against the schema with `host`.
fn check(schema: &Schema, host: &dyn Host, id: &str, text: &str) -> (Document, CheckOutput) {
    // sokf-implements: CLI-1_AC-2
    // sokf-implements: CLI-6_AC-2
    let parsed = Document::parse(RepoPath::root(), text, &Dialect::default());
    let out = parsed.check(schema, host, Locator::schema(id));
    (parsed, out)
}

/// The document repaired, and the findings that remain. A file whose
/// text changes is written back, with its own line endings and its byte
/// order mark, `bom`; standard input is left to the caller.
// sokf-implements: CLI-9_AC-1
// sokf-implements: CLI-9_AC-2
fn fix(
    schema: &Schema,
    host: &dyn Host,
    id: &str,
    doc: &Path,
    bom: &str,
    text: &str,
    report: &mut Report,
) -> Result<(String, Vec<Finding>), Stop> {
    let (parsed, out) = check(schema, host, id, text);
    // sokf-implements: CLI-9_AC-6
    if parsed.problem.is_some() {
        return Ok((text.to_string(), out.findings));
    }
    // sokf-implements: CLI-9_AC-3
    let Some(mut repaired) = parsed
        .repair(&out)
        .map_err(|e| Stop::plain(e.to_string()))?
    else {
        return Ok((text.to_string(), out.findings));
    };
    // sokf-implements: CLI-9_AC-4
    if text.contains("\r\n") {
        repaired = repaired.replace('\n', "\r\n");
    } else if text.contains('\r') && !text.contains('\n') {
        repaired = repaired.replace('\n', "\r");
    }
    if !is_stdin(doc) {
        std::fs::write(doc, format!("{bom}{repaired}"))
            .map_err(|e| Stop::plain(format!("{}: {e}", doc.display())))?;
        report.rewrote(&doc.display().to_string());
    }
    let remaining = check(schema, host, id, &repaired).1.findings;
    Ok((repaired, remaining))
}
