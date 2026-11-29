//! The guidance of a schema, which the host reads beside the schema: one
//! markdown document whose headings name the sections of the schema, each
//! once, in order and at its level, held to those sections and kept in
//! the schema.

use super::{Host, sections::label};
use crate::{
    Finding, RepoPath,
    document::Document,
    grammar::{Schema, Section, Shape, Text, squash},
    markdown::{self, Heading},
    text,
};

// sokf:begin check-guidance
/// The guidance of a schema, as the host read it: the path of its file,
/// the line of the file where the guidance starts, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuidanceText {
    /// The file of the guidance, which each finding of its check is on.
    pub path: RepoPath,
    /// The line of the file where the text starts, from 1, such as the
    /// line after the fence of a schema written in markdown.
    pub line: usize,
    /// The text of the guidance.
    pub text: String,
}
// sokf:end check-guidance

/// Every finding of `guidance` against the sections of `schema`: an error
/// on each heading that names no section of its own, comes after the
/// heading of a section that the schema lists after its own, or has
/// another level than its section, and on each section that no heading
/// names. Each finding stands on the path of the guidance at its line in
/// that file. The guidance is kept in `schema`, in place of that of an
/// earlier call.
// sokf-implements: MD-19_AC-4
// sokf:begin check-guidance
pub fn check_guidance(
    schema: &mut Schema,
    guidance: GuidanceText,
    host: &dyn Host,
) -> Vec<Finding> {
    // sokf:end check-guidance
    // The guidance has no frontmatter, so a blank line before it keeps a
    // thematic break on its first line from reading as the start of one.
    let parsed = Document::parse(
        guidance.path.clone(),
        &format!("\n{}", guidance.text),
        &host.dialect(),
    );
    // The line of the file that holds line `n` of the parsed text, which is
    // line `n - 1` of the guidance.
    // sokf-implements: MD-19_AC-3
    let at = |n: usize| guidance.line + n.saturating_sub(2);
    let names: Vec<String> = schema.sections.iter().map(|s| read(&name(s))).collect();
    let mut findings = Vec::new();
    // The section that each heading took, by the heading's place.
    let mut took: Vec<Option<usize>> = Vec::with_capacity(parsed.body.headings.len());
    // The heading that took each section.
    let mut taken: Vec<Option<usize>> = vec![None; names.len()];
    // The first section that the next heading in order can take.
    let mut cursor = 0;
    for (k, h) in parsed.body.headings.iter().enumerate() {
        let shown = text::code(&label(h.level, &h.text));
        let candidates = candidates(&names, h);
        // sokf-implements: TLMD_313
        // sokf-implements: MD-19_AC-1
        if let Some(&i) = candidates.iter().find(|&&i| i >= cursor) {
            took.push(Some(i));
            taken[i] = Some(k);
            cursor = i + 1;
        } else if let Some(&i) = candidates.iter().find(|&&i| taken[i].is_none()) {
            // A section listed before the cursor that no heading has named
            // yet: the heading names it out of order, before the first
            // heading whose section the schema lists after it.
            took.push(Some(i));
            taken[i] = Some(k);
            let before = took
                .iter()
                .zip(&parsed.body.headings)
                .find_map(|(t, later)| t.filter(|&j| j > i).map(|j| (j, later.line)));
            if let Some((j, line)) = before {
                // sokf-implements: TLMD_318
                // sokf-implements: MD-19_AC-2
                findings.push(Finding::error(
                    guidance.path.clone(),
                    Some(at(h.line)),
                    "TLMD_318",
                    format!(
                        "heading {shown} belongs before the section {}, whose heading is on line {}",
                        text::code(&label(schema.sections[j].level, &name(&schema.sections[j]))),
                        at(line)
                    ),
                ));
            }
        } else {
            took.push(None);
            // sokf-implements: TLMD_317
            // sokf-implements: MD-19_AC-2
            let message = match candidates.first().and_then(|&i| taken[i]) {
                Some(first) => format!(
                    "heading {shown} names the section of the heading on line {}",
                    at(parsed.body.headings[first].line)
                ),
                None => format!("heading {shown} names no section of the schema"),
            };
            findings.push(Finding::error(
                guidance.path.clone(),
                Some(at(h.line)),
                "TLMD_317",
                message,
            ));
            continue;
        }
        let section = took.last().copied().flatten().map(|i| &schema.sections[i]);
        // sokf-implements: TLMD_319
        // sokf-implements: MD-19_AC-2
        if let Some(section) = section.filter(|s| s.level != h.level) {
            findings.push(Finding::error(
                guidance.path.clone(),
                Some(at(h.line)),
                "TLMD_319",
                format!(
                    "heading {shown} is level {}, and the section {} is level {}",
                    h.level,
                    text::code(&name(section)),
                    section.level
                ),
            ));
        }
    }
    // A section that no heading names stands where its heading belongs:
    // at the heading of the next section that has one, or else after the
    // last line of the guidance.
    // sokf-implements: TLMD_316
    // sokf-implements: MD-19_AC-2
    let last = at(parsed.text.lines().count().max(2));
    for (i, section) in schema.sections.iter().enumerate() {
        if taken[i].is_some() {
            continue;
        }
        let line = taken[i + 1..]
            .iter()
            .flatten()
            .next()
            .map_or(last, |&k| at(parsed.body.headings[k].line));
        findings.push(Finding::error(
            guidance.path.clone(),
            Some(line),
            "TLMD_316",
            format!(
                "no heading names the section {}",
                text::code(&label(section.level, &name(section)))
            ),
        ));
    }
    schema.guidance = Some(guidance);
    findings
}

/// The name of `section` in the guidance: its heading as a finding names
/// it, its text, its template, or its pattern between slashes, but
/// `${key}` for a heading that the frontmatter key `key` gives.
// sokf-implements: TLMD_314
fn name(section: &Section) -> String {
    match &section.heading.shape {
        Shape::Text(Text::From(key)) => format!("${{{key}}}"),
        _ => section.label(),
    }
}

/// A text as the check compares it: its reading as a paragraph alone,
/// each run of whitespace one space.
fn read(text: &str) -> String {
    squash(&markdown::reading(text).text)
}

/// The sections whose names `names` holds, by place, that `h` names: those
/// whose name reads as the heading does, or else as the heading does
/// without a last part in parentheses.
// sokf-implements: TLMD_315
fn candidates(names: &[String], h: &Heading) -> Vec<usize> {
    let heading = squash(&h.reading.text);
    let matching = |want: &str| -> Vec<usize> {
        names
            .iter()
            .enumerate()
            .filter(|(_, n)| n.as_str() == want)
            .map(|(i, _)| i)
            .collect()
    };
    let whole = matching(&heading);
    if !whole.is_empty() {
        return whole;
    }
    without_parentheses(&heading).map_or_else(Vec::new, matching)
}

/// `text` without its last part in parentheses, the text from the `(`
/// that the closing `)` at its end matches, and the space before it, or
/// `None` where it ends in no such part or is nothing else.
fn without_parentheses(text: &str) -> Option<&str> {
    let inner = text.strip_suffix(')')?;
    let mut depth = 0_usize;
    for (at, c) in inner.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' if depth == 0 => {
                let short = inner[..at].trim_end();
                return (!short.is_empty()).then_some(short);
            }
            '(' => depth -= 1,
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::without_parentheses;

    #[test]
    fn a_heading_loses_only_its_last_part_in_parentheses() {
        assert_eq!(
            without_parentheses("Steps to reproduce (a bug)"),
            Some("Steps to reproduce")
        );
        assert_eq!(
            without_parentheses("Notes (draft) (a closed issue)"),
            Some("Notes (draft)")
        );
        assert_eq!(without_parentheses("Notes (see (a))"), Some("Notes"));
        assert_eq!(without_parentheses("(a bug)"), None);
        assert_eq!(without_parentheses("Notes"), None);
        assert_eq!(without_parentheses("Notes a)"), None);
    }
}
