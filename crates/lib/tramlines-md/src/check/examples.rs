//! The complete examples of a schema, which the host reads from files of
//! their own: each checked as a document at the states in its
//! frontmatter, and each combination of states held to one example.

use serde::Serialize;

use super::{Host, Took, TookBy};
use crate::{
    Finding, Locator, RepoPath, Severity,
    document::Document,
    grammar::{BodyTaken, ExampleDocument, Only, Schema, States, Taken, squash},
    text,
};

// sokf:begin check-examples
/// One complete example of a schema, as the host read it: the path of its
/// file and its text. The guide gives back each example in the same form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExampleText {
    /// The file of the example, which each finding of its check is on.
    pub path: RepoPath,
    /// The text of the example.
    pub text: String,
}
// sokf:end check-examples

/// Every finding of the complete examples `examples` of `schema`, which
/// the host gives in the order that it reads them: each finding of an
/// example's check at the states in its frontmatter, on its own path, an
/// error on the later of two examples that have the states of one
/// combination, and an error on `path`, the file of the schema, for each
/// combination that no example has the states of. `id` names the schema
/// in the findings of each example. The examples are kept in `schema`, in
/// place of those of an earlier call, and so are the texts that the rules
/// took in each example that passes, which a finding on a later document
/// shows. The entries of the deprecated key `examples` count for no
/// combination.
// sokf-implements: TL_144
// sokf-implements: TL_145
// sokf-implements: TL_146
// sokf-implements: TL_147
// sokf:begin check-examples
pub fn check_examples(
    schema: &mut Schema,
    examples: Vec<ExampleText>,
    host: &dyn Host,
    path: &RepoPath,
    id: &str,
) -> Vec<Finding> {
    // sokf:end check-examples
    let dialect = host.dialect();
    let combinations = schema.combinations();
    // The texts of an earlier call belong to other examples. The first
    // check of each example then shows none, and what it records doesn't
    // depend on the texts that it shows.
    schema.taken = BodyTaken::default();
    schema.core.taken = Taken::default();
    // The path of the first example that has the states of each
    // combination.
    let mut first: Vec<Option<RepoPath>> = vec![None; combinations.len()];
    // Each example in the order that the host gives them.
    let mut checked: Vec<Checked> = Vec::new();
    for example in examples {
        let parsed = Document::parse(example.path.clone(), &example.text, &dialect);
        // sokf-implements: MD-18_AC-1
        let (out, took) = parsed.check_taking(schema, host, Locator::schema(id), true);
        let states = schema.states(parsed.frontmatter.as_ref());
        // An example that lacks a state, or holds one that its dimension
        // doesn't declare, fails as any document does, and has the states
        // of no combination.
        let at = combinations.iter().position(|c| *c == states);
        let mut second = None;
        if let Some(i) = at {
            match &first[i] {
                // sokf-implements: MD-18_AC-3
                Some(earlier) => {
                    // The finding stands at the key of the first dimension of
                    // the lifecycle that the frontmatter holds.
                    let line = schema
                        .core
                        .lifecycle
                        .iter()
                        .find_map(|d| parsed.frontmatter.as_ref()?.key_line(&d.key))
                        .unwrap_or(1);
                    second = Some(Finding::error(
                        example.path.clone(),
                        Some(line),
                        "TL_146",
                        format!(
                            "{} is already the example of {}",
                            text::code(earlier.as_str()),
                            named(&combinations[i])
                        ),
                    ));
                }
                None => first[i] = Some(example.path.clone()),
            }
        }
        // Only an example that passes, and that is the one example of its
        // combination, shows a writer what to write.
        // sokf-implements: TL_151
        let passes = at.is_some()
            && second.is_none()
            && !out.findings.iter().any(|f| f.severity == Severity::Error);
        let values = if passes {
            values(schema, &parsed, &states, &out.findings)
        } else {
            Vec::new()
        };
        checked.push(Checked {
            at: at.unwrap_or(combinations.len()),
            parsed,
            text: example.text,
            states,
            findings: out.findings,
            second,
            took: if passes { took } else { Vec::new() },
            values,
        });
    }
    // The examples in the order of their combinations, one that has the
    // states of none after them all.
    let mut order: Vec<usize> = (0..checked.len()).collect();
    order.sort_by_key(|&k| checked[k].at);
    keep_taken(schema, &checked, &order);
    // An example with a finding is checked again, so that its findings show
    // the texts of the other examples, as those of any document do.
    // sokf-implements: TL_150
    for example in checked.iter_mut().filter(|e| !e.findings.is_empty()) {
        example.findings = example
            .parsed
            .check(schema, host, Locator::schema(id))
            .findings;
    }
    let mut findings = Vec::new();
    for example in &mut checked {
        findings.append(&mut example.findings);
        findings.extend(example.second.take());
    }
    // The lifecycle declares the combinations, so a missing one stands
    // there.
    let line = schema
        .core
        .key_lines
        .get("lifecycle")
        .copied()
        .unwrap_or(schema.core.line);
    // sokf-implements: MD-18_AC-2
    for (combination, _) in combinations
        .iter()
        .zip(&first)
        .filter(|(_, example)| example.is_none())
    {
        let message = if combination.0.is_empty() {
            "the schema has no example".to_string()
        } else {
            format!("no example has the states {}", named(combination))
        };
        findings.push(Finding::error(path.clone(), Some(line), "TL_145", message));
    }
    // sokf-implements: MD-18_AC-4
    let mut checked: Vec<Option<Checked>> = checked.into_iter().map(Some).collect();
    schema.examples = order
        .into_iter()
        .filter_map(|k| checked[k].take())
        .map(|example| ExampleDocument {
            path: example.parsed.path,
            text: example.text,
            states: example.states,
        })
        .collect();
    findings
}

/// Keep in `schema` the texts that the rules took in each of `checked`, in
/// `order`, the order of their combinations.
// sokf-implements: MD-18_AC-6
fn keep_taken(schema: &mut Schema, checked: &[Checked], order: &[usize]) {
    for example in order.iter().map(|&k| &checked[k]) {
        for took in &example.took {
            let (texts, key) = match took.by {
                TookBy::Unit(index) => (&mut schema.taken.units, index),
                TookBy::Target(index) => (&mut schema.taken.targets, index),
            };
            texts.add(key, &example.states, took.text.clone());
        }
        for (key, value) in &example.values {
            schema
                .core
                .taken
                .add(key.clone(), &example.states, value.clone());
        }
    }
}

/// One complete example as its check left it.
struct Checked {
    /// The place of its combination, or the number of combinations where it
    /// has the states of none.
    at: usize,
    /// The example, parsed.
    parsed: Document,
    /// Its text, as the host passed it.
    text: String,
    /// The states in its frontmatter.
    states: States,
    /// The findings of its check.
    findings: Vec<Finding>,
    /// The error that it has the states of an earlier example.
    second: Option<Finding>,
    /// The texts that its rules took with no finding on them, where it
    /// passes.
    took: Vec<Took>,
    /// The value of each frontmatter key, where it passes.
    values: Vec<(String, String)>,
}

/// The value that `parsed`, an example at `states` whose check reported
/// `findings`, gives each frontmatter key that `schema` declares at those
/// states, where no finding stands on the value: a scalar, or the first
/// value of a list, which the shape of the key reads alone. A finding of
/// the constraint of another key is not on the value, though it can share
/// its line, as one of a missing key stands on the first line of the
/// frontmatter.
// sokf-implements: TL_151
fn values(
    schema: &Schema,
    parsed: &Document,
    states: &States,
    findings: &[Finding],
) -> Vec<(String, String)> {
    let Some(front) = parsed.frontmatter.as_ref() else {
        return Vec::new();
    };
    schema
        .core
        .frontmatter
        .iter()
        .filter(|(_, constraint)| constraint.common.only.admits(states))
        .filter_map(|(key, constraint)| {
            let value = front.get(key)?;
            let value = value.as_seq().map_or(Some(value), <[_]>::first)?;
            let text = value.scalar_text().filter(|t| !t.trim().is_empty())?;
            // A finding of a rule names the rule by its line in the schema.
            let of_another_key = |f: &Finding| {
                f.rule_line.is_some_and(|l| {
                    l != constraint.common.line
                        && schema
                            .core
                            .frontmatter
                            .iter()
                            .any(|(_, c)| c.common.line == l)
                })
            };
            let clean = !findings
                .iter()
                .any(|f| f.line == Some(value.line) && !of_another_key(f));
            clean.then(|| (key.clone(), squash(&text)))
        })
        .collect()
}

/// A combination of states as a finding names it: as an `only` marker
/// writes it, in a code span, or the schema where it names no state.
fn named(combination: &States) -> String {
    if combination.0.is_empty() {
        return "the schema".to_string();
    }
    text::code(&Only(combination.0.clone()).render())
}
