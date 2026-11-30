//! A compiled schema held to itself: the examples of its formats, the
//! spellings of its regexes, the words of its labels, and the entries of the
//! deprecated key `examples`. The texts that its rules fix are judged where
//! a skeleton or a repair writes them, by what they read back as.

use super::{Host, example, label, spelling};
use crate::{
    Finding, Locator, RepoPath, Severity, document::Document, grammar::Schema, markdown::Dialect,
    text,
};

/// Every finding a compiled schema raises on itself, reported on `path`;
/// `id` names the schema in the findings of the entries of its deprecated
/// key `examples`, each of which fails the schema where it fails. The
/// complete examples that a host keeps in files of their own are the work
/// of `check_examples`, which proves that the schema can be satisfied.
// sokf-implements: TL_69
// sokf:begin check-schema
pub fn check_schema(schema: &Schema, host: &dyn Host, path: &RepoPath, id: &str) -> Vec<Finding> {
    // sokf:end check-schema
    // Every finding is on `path`, the schema's file.
    // sokf-implements: MD-6_AC-7
    // sokf-implements: MD-5_AC-1
    let dialect = host.dialect();
    // sokf-implements: MD-6_AC-1
    let mut findings = example::schema_formats(schema, path);
    // sokf-implements: MD-6_AC-11
    findings.extend(spelling::check(schema, path, id));
    findings.extend(same_words(schema, host, path));
    // The complete examples live in files of their own, which the host
    // passes to `check_examples`.
    // sokf-implements: TL_147
    if let Some(&line) = schema.core.key_lines.get("examples") {
        findings.push(Finding::warning(
            path.clone(),
            Some(line),
            "TL_147",
            "the key `examples` is deprecated",
        ));
    }
    findings.extend(entries(schema, host, path, id, &dialect));
    findings
}

/// A finding on the schema for each error of each entry of the deprecated
/// key `examples`. An entry is a governed document: its own states decide,
/// and a marker in it is an error.
#[expect(
    deprecated,
    reason = "because the entries of the deprecated key `examples` are still checked until a release removes it"
)]
fn entries(
    schema: &Schema,
    host: &dyn Host,
    path: &RepoPath,
    id: &str,
    dialect: &Dialect,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (n, example) in schema.core.examples.iter().enumerate() {
        let parsed = Document::parse(path.clone(), &example.document, dialect);
        // sokf-implements: MD-6_AC-9
        let out = parsed.check(schema, host, Locator::schema(id));
        for f in out
            .findings
            .iter()
            .filter(|f| f.severity == Severity::Error)
        {
            findings.push(Finding::error(
                path.clone(),
                Some(example.line),
                "TL_69",
                format!("example {} fails: {}", n + 1, inner(f)),
            ));
        }
    }
    findings
}

/// A finding of an entry of `examples`, as the finding on the schema
/// quotes it: `line N: [KEY] message`.
fn inner(f: &Finding) -> String {
    let at = f.line.map(|l| format!("line {l}: ")).unwrap_or_default();
    format!("{at}[{}] {}", f.criterion, f.message)
}

/// A finding for each label whose words, as the host gives them, are the
/// words of an earlier label, because a document that writes them then
/// reads as the earlier label alone.
// sokf-implements: TLMD_270
fn same_words(schema: &Schema, host: &dyn Host, path: &RepoPath) -> Vec<Finding> {
    let words = label::words_of(schema, host);
    let labels: Vec<(&str, &str)> = words.iter().collect();
    let line = schema.core.key_lines.get("labels").copied();
    labels
        .iter()
        .enumerate()
        .filter_map(|(i, (key, w))| {
            // A document's label is matched against the host's words as
            // given, squashed, so only the same words are one label there.
            let (first, _) = labels[..i].iter().find(|(_, v)| v == w)?;
            Some(Finding::error(
                path.clone(),
                line,
                "TLMD_270",
                format!(
                    "the labels `{first}` and `{key}` both read {} in the words that the host gives",
                    text::code(&format!("[{w}]"))
                ),
            ))
        })
        .collect()
}
