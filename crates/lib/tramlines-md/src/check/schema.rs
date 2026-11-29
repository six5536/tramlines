//! A compiled schema held to itself: the examples of its formats, the
//! spellings of its regexes, the words of its labels, the texts that its
//! rules fix, and the entries of the deprecated key `examples`.

use super::{Host, example, label, spelling};
use crate::{
    Finding, Locator, RepoPath, Severity,
    derive::unwritable,
    document::Document,
    grammar::{Block, Schema, Shape, Text},
    markdown::Dialect,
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
    // sokf-implements: MD-6_AC-12
    findings.extend(fixed_texts(schema, path));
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

/// A finding for each `text` of a unit rule that no unit of its kind can
/// hold, such as `<div>` for a paragraph, which starts an HTML block, and
/// for each `const` of a frontmatter key that such a unit is bound to: no
/// document passes the rule, so the fault is the schema's. A block or a
/// rule whose hard `max` of zero bans each unit demands none, so its text
/// is no fault.
// sokf-implements: TLMD_277
fn fixed_texts(schema: &Schema, path: &RepoPath) -> Vec<Finding> {
    fn walk(schema: &Schema, blocks: Option<&[Block]>, path: &RepoPath, out: &mut Vec<Finding>) {
        for block in blocks.unwrap_or(&[]) {
            if block.hard_max() == Some(0) {
                continue;
            }
            walk(schema, block.blocks.as_deref(), path, out);
            for rule in block.units() {
                if rule.hard_max() == Some(0) {
                    continue;
                }
                let fixed = match &rule.shape {
                    Some(Shape::Text(Text::Literal(t))) => {
                        Some((t.clone(), "the `text` of a unit rule".to_string()))
                    }
                    Some(Shape::Text(Text::From(key))) => schema
                        .core
                        .constraint(key)
                        .and_then(|c| c.const_.clone())
                        .map(|v| (v, format!("the `const` of the frontmatter `{key}`"))),
                    _ => None,
                };
                if let Some((text, subject)) = fixed
                    && let Err(why) = unwritable(block.kind, &text, &subject)
                {
                    out.push(Finding::error(
                        path.clone(),
                        Some(rule.common.line),
                        "TLMD_277",
                        why,
                    ));
                }
                walk(schema, rule.blocks.as_deref(), path, out);
            }
        }
    }
    let mut out = Vec::new();
    if let Some(p) = &schema.preamble {
        walk(schema, p.blocks.as_deref(), path, &mut out);
    }
    for section in &schema.sections {
        walk(schema, section.blocks.as_deref(), path, &mut out);
    }
    out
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
