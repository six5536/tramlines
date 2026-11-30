//! The skeleton of a new document: what the schema prescribes at one state
//! combination, and the values that the host gives the document.
//!
//! No text is invented. The skeleton writes only the headings and the texts
//! that the schema fixes, the values that the host gives, and the
//! frontmatter that the schema prescribes, so every part that it leaves out
//! is a part that its writer has still to write, and the check of the
//! skeleton names each one as missing.

use std::{collections::BTreeMap, fmt::Write as _};

use super::{Deriver, deriver::Container};
use crate::{
    RepoPath,
    check::{self, Host},
    grammar::{Schema, States},
};

// sokf:begin refusal
/// A text of its own that the skeleton can't write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The rule's line in the schema.
    pub line: usize,
    /// The key of the criterion that refuses the skeleton: `TLMD_277`, for
    /// a text that the schema fixes, or a value that the host gives, which
    /// the heading or the unit bound to it reads back otherwise, or
    /// `TLMD_324`, for a value that a unit bound to it refuses for its
    /// inline HTML or a ban of the unit's rule.
    pub criterion: &'static str,
    /// What the rule asked for that the skeleton can't write.
    pub what: String,
}
// sokf:end refusal

/// What to tell an author whose schema derives no skeleton, one refusal
/// per line at the line of the rule that raised it. A joined sentence is
/// unreadable: each refusal names a rule of its own, and several of them
/// carry a clause apiece.
pub fn no_template(type_name: &str, schema: Option<&RepoPath>, refusals: &[Refusal]) -> String {
    let mut out = format!("the schema of `{type_name}` derives no skeleton:");
    for r in refusals {
        match schema {
            Some(path) => {
                let _ = write!(out, "\n  {path}:{}: {}", r.line, r.what);
            }
            None => {
                let _ = write!(out, "\n  line {}: {}", r.line, r.what);
            }
        }
    }
    out
}

/// The skeleton of a new document at one state combination, whose
/// frontmatter holds `values`: what the schema prescribes and the values,
/// and no example. It is refused only where it can't write a text of its
/// own: a value that a heading, a paragraph, or an item bound to it reads
/// back otherwise, or that such a unit refuses for its inline HTML or a ban
/// of its rule, in any part that the states admit, whether or not the
/// skeleton writes that part, or a text that the schema fixes and such a
/// unit reads back otherwise.
// sokf-implements: MD-17_AC-1
// sokf:begin skeleton
pub fn skeleton(
    schema: &Schema,
    states: &States,
    host: &dyn Host,
    values: &BTreeMap<String, String>,
) -> std::result::Result<String, Vec<Refusal>> {
    // sokf:end skeleton
    run(&mut deriver(schema, states, host, values))
}

// sokf-implements: MD-17_AC-7
// sokf:begin skeleton-gaps
/// The keys of the findings that the check of a skeleton reports on a part
/// that the skeleton lacks, the parts that its writer has still to write: a
/// section (`TLMD_18`), a block (`TLMD_152`), a block where one of another
/// kind stands (`TLMD_69`), the units that the `min` of a block needs or the
/// repetitions that the `min` of a group needs (`TLMD_146`), a position of a
/// sequence (`TLMD_147`), the units that the `min` of a rule needs
/// (`TLMD_93`), and a frontmatter value (`TL_143`). A host that checks a
/// skeleton can read every other error as a fault of the values that it
/// gave.
pub const SKELETON_GAPS: &[&str] = &[
    "TLMD_18", "TLMD_152", "TLMD_69", "TLMD_146", "TLMD_147", "TLMD_93", "TL_143",
];
// sokf:end skeleton-gaps

/// The derivation of the skeleton at one state combination.
fn deriver<'a>(
    schema: &'a Schema,
    states: &'a States,
    host: &'a dyn Host,
    given: &'a BTreeMap<String, String>,
) -> Deriver<'a> {
    let mut d = Deriver {
        given,
        schema,
        host,
        states,
        keys: BTreeMap::new(),
        container: Container::default(),
        values: BTreeMap::new(),
        section_rule: None,
        group_rule: None,
        refusals: Vec::new(),
        value_faults: Vec::new(),
        scope: None,
        labels: check::words_of(schema, host),
        named_label: None,
    };
    // sokf-implements: TLMD_256
    // sokf-implements: MD-5_AC-22
    if !d.labels.is_empty() {
        d.named_label = host
            .skeleton_label(&schema.labels)
            .filter(|k| d.labels.has_key(k));
    }
    d
}

/// Run the derivation `d`.
fn run(d: &mut Deriver<'_>) -> std::result::Result<String, Vec<Refusal>> {
    let mut lines = d.frontmatter();
    if !lines.is_empty() {
        lines.push(String::new());
    }
    lines.extend(d.body());
    // A text that the skeleton writes is refused where it writes it, and
    // one that it leaves out with its part is held here, so that a value
    // that no document can hold never starts one.
    d.bound_elsewhere();
    if !d.refusals.is_empty() {
        return Err(d.refusals.clone());
    }
    let mut text = lines.join("\n");
    // sokf-implements: MD-17_AC-6
    while text.ends_with("\n\n") {
        text.pop();
    }
    if !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(text)
}

/// The words of a slug, space-joined, the first letter upper-cased.
pub fn derived_title(slug: &str) -> String {
    let words = slug.split('-').filter(|w| !w.is_empty());
    let joined = words.collect::<Vec<_>>().join(" ");
    let mut chars = joined.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}
