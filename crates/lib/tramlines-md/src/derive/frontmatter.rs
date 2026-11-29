//! The frontmatter of a skeleton: the host's leading keys, the declared
//! keys, the lifecycle keys and the host's trailing lines.

use super::Deriver;
use crate::{Yaml, grammar::FrontmatterConstraint, yaml};

/// A scalar written plain where it reads back as itself, else quoted: a
/// value of plain characters that YAML reads as no string, such as `1.0`,
/// `2026`, `true` or `null`, is quoted too, so that it stays a text and
/// never reads as a number, a boolean, or no value.
// sokf-implements: TLMD_304
fn scalar(value: &str) -> String {
    let plain = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_alphanumeric() || " ._/-".contains(c))
        && !value.starts_with(' ')
        && !value.ends_with(' ')
        && reads_back(value);
    if plain {
        value.to_string()
    } else {
        format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

impl Deriver<'_> {
    /// The frontmatter block, fence to fence: the host's leading keys, the
    /// declared keys, the lifecycle keys, then the host's trailing lines.
    /// Nothing where the host's documents carry no frontmatter, or where
    /// there is nothing to write.
    // sokf-implements: TLMD_132
    // sokf-implements: TLMD_304
    pub(super) fn frontmatter(&mut self) -> Vec<String> {
        // sokf-implements: MD-5_AC-8
        let Some(front) = self.host.skeleton_front(self.states) else {
            return Vec::new();
        };
        let mut out = vec!["---".to_string()];
        let mut written: Vec<String> = Vec::new();
        // sokf-implements: MD-5_AC-6
        for (key, seed) in &front.leading {
            // sokf-implements: MD-5_AC-7
            let constraint = self.schema.core.constraint(key);
            let given = self.given_value(key, constraint);
            let Some(value) = self.leading_choice(constraint, given, seed.as_ref()) else {
                // sokf-implements: MD-17_AC-3
                if constraint.is_some_and(|c| !c.optional) {
                    out.push(format!("{key}:"));
                    written.push(key.clone());
                }
                continue;
            };
            out.push(format!("{key}: {}", scalar(&value)));
            self.values.insert(key.clone(), value);
            written.push(key.clone());
        }
        let schema = self.schema;
        for (key, constraint) in &schema.core.frontmatter {
            // A value that the host gives is the document's, so it is
            // written whatever the gate of its key, as `tramlines new
            // --title` wrote it.
            let given = self.given_value(key, Some(constraint));
            if written.contains(key)
                || (given.is_none() && !constraint.common.only.admits(self.states))
            {
                continue;
            }
            let value = match &given {
                Some(v) => Some(v.clone()),
                None => (!constraint.optional)
                    .then(|| self.prescribed(constraint))
                    .flatten(),
            };
            let Some(value) = value else {
                // sokf-implements: MD-17_AC-3
                if !constraint.optional {
                    out.push(format!("{key}:"));
                    written.push(key.clone());
                }
                continue;
            };
            written.push(key.clone());
            let rendered = if constraint.list {
                let one = scalar(&value);
                let n = if given.is_some() {
                    1
                } else {
                    constraint.min.unwrap_or(1).max(1)
                };
                format!("[{}]", vec![one; n].join(", "))
            } else {
                scalar(&value)
            };
            out.push(format!("{key}: {rendered}"));
            self.values.insert(key.clone(), value);
        }
        for dim in &self.schema.core.lifecycle {
            let state = dim.state_in(self.states).cloned().unwrap_or_default();
            out.push(format!("{}: {}", dim.key, scalar(&state)));
            self.values.insert(dim.key.clone(), state);
        }
        // sokf-implements: MD-5_AC-6
        out.extend(front.trailing);
        if out.len() == 1 {
            return Vec::new();
        }
        out.push("---".to_string());
        out
    }

    /// The value that a leading key of the host takes: the value that the
    /// host gives for the document, else, for a key that isn't optional,
    /// the value that the schema prescribes or the host's seed.
    fn leading_choice(
        &self,
        constraint: Option<&FrontmatterConstraint>,
        given: Option<String>,
        seed: Option<&String>,
    ) -> Option<String> {
        if given.is_some() {
            return given;
        }
        // A skeleton writes an optional key only where the host gives the
        // document its value.
        if constraint.is_some_and(|c| c.optional) {
            return None;
        }
        constraint
            .and_then(|c| self.prescribed(c))
            .or_else(|| seed.cloned())
    }

    /// The value of `key` that the host gives for the document, or the
    /// `const` of the key where the schema fixes it, which no document can
    /// change, or `None` where the host gives none.
    // sokf-implements: MD-17_AC-3
    // sokf-implements: TLMD_304
    fn given_value(&self, key: &str, constraint: Option<&FrontmatterConstraint>) -> Option<String> {
        let given = self.given.get(key).filter(|v| !v.is_empty())?;
        // A `const` wins over the host's value, which no document changes.
        Some(
            constraint
                .and_then(|c| c.const_.clone())
                .unwrap_or_else(|| given.clone()),
        )
    }

    /// The value that the schema prescribes for a key of a skeleton: its
    /// `const`, or the `id` that its template renders from the states
    /// alone, with no `slug` hole and no `seq` hole.
    // sokf-implements: MD-17_AC-3
    // sokf-implements: TLMD_304
    fn prescribed(&self, c: &FrontmatterConstraint) -> Option<String> {
        if let Some(v) = &c.const_ {
            return Some(v.clone());
        }
        let t = c.id_template.as_ref()?;
        if t.has_slug() || t.seq_width().is_some() {
            return None;
        }
        t.render_with(1, None, self.states).ok()
    }
}

/// Whether YAML reads `value`, written plain as the value of a key, back
/// as the same text.
fn reads_back(value: &str) -> bool {
    let text = yaml::parse(&format!("k: {value}\n"), 1)
        .ok()
        .and_then(|y| y.get("k").map(|v| v.value.clone()));
    text == Some(Yaml::Str(value.to_string()))
}
