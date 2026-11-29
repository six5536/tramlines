//! The words of each label, by language, from the file that `--texts`
//! names, in the shape of sokf's file of texts, and the host that words
//! each label from them in the language of the schema. The command holds no
//! words of its own.

use std::{collections::BTreeMap, path::Path};

use tramlines_core::frontmatter::Host as FrontmatterHost;
use tramlines_md::{
    Locator, Spanned, Yaml,
    check::{
        CheckOptions, CheckOutput, DocView, Host, LabelFacts, NullHost, SkeletonFront, Subject,
    },
    grammar::States,
    markdown::Dialect,
    text, yaml,
};

use crate::{Stop, load};

/// The words of each label, by its language, as a tag in lower case, and
/// its key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    labels: BTreeMap<(String, String), String>,
}

impl Texts {
    /// The texts of the file at `path`, or none where the command line
    /// names no file. A file that isn't a file of texts stops the run.
    // sokf-implements: CLI-17_AC-8
    pub fn load(path: Option<&Path>) -> Result<Texts, Stop> {
        let mut texts = Texts::default();
        if let Some(path) = path {
            let shown = path.display();
            let entries = parse(&load::read(path)?).map_err(|fault| match fault {
                Fault::Yaml(why) => Stop::plain(format!("{shown}: {why}")),
                Fault::At(line, why) => Stop::plain(format!("{shown}:{line}: {why}")),
            })?;
            for e in entries {
                texts.labels.insert((e.language, e.key), e.words);
            }
        }
        Ok(texts)
    }

    /// The words of the label that `facts` describe: those of the entry
    /// `labels` of the schema's language, looked up by the tag without
    /// case, else by the tag less its last subtags, down to the language
    /// alone. `None` where the schema declares no language or the texts
    /// lack the label, so that the engine takes the label's key as its
    /// words.
    // sokf-implements: CLI-17_AC-1
    // sokf-implements: CLI-17_AC-2
    // sokf-implements: CLI-17_AC-6
    pub fn label(&self, facts: &LabelFacts<'_>) -> Option<String> {
        let lang = facts.language?;
        lookup(lang)
            .into_iter()
            .find_map(|tag| self.labels.get(&(tag, facts.key.to_string())))
            .cloned()
    }
}

/// The tags to try for `language`, in lower case: the whole tag, then the
/// tag less each last subtag in turn, skipping a shorter tag that ends in
/// a single-letter subtag, which only introduces an extension.
fn lookup(language: &str) -> Vec<String> {
    let lower = language.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('-').collect();
    (1..=parts.len())
        .rev()
        .filter(|&n| n == parts.len() || n == 1 || parts[n - 1].len() > 1)
        .map(|n| parts[..n].join("-"))
        .collect()
}

/// The null host, whose answers `Words` gives to every question but the
/// words of a label.
static NULL: NullHost = NullHost;

/// The host of `tramlines validate` and `tramlines new`, which words each
/// label from the texts and answers every other question as the null host
/// does.
pub struct Words<'a>(pub &'a Texts);

impl Host for Words<'_> {
    fn dialect(&self) -> Dialect {
        NULL.dialect()
    }

    fn image(&self, reference: &str) -> Subject {
        NULL.image(reference)
    }

    fn region(&self, target: &str) -> Subject {
        NULL.region(target)
    }

    fn skeleton_front(&self, states: &States) -> Option<SkeletonFront> {
        NULL.skeleton_front(states)
    }

    fn label_words(&self, facts: &LabelFacts<'_>) -> Option<String> {
        self.0.label(facts)
    }

    // sokf-implements: CLI-17_AC-5
    fn skeleton_label(&self, labels: &[String]) -> Option<String> {
        NULL.skeleton_label(labels)
    }

    fn records_accepted(&self) -> bool {
        NULL.records_accepted()
    }

    fn check(
        &self,
        doc: &DocView<'_>,
        states: &States,
        options: CheckOptions,
        locator: &Locator,
        out: &mut CheckOutput,
    ) {
        NULL.check(doc, states, options, locator, out);
    }
}

impl FrontmatterHost for Words<'_> {
    fn scalar_format(&self, name: &str, value: &str) -> Option<Result<(), String>> {
        NULL.scalar_format(name, value)
    }

    fn reserved_keys(&self) -> &[&str] {
        NULL.reserved_keys()
    }
}

/// The words of one label of a file of texts: its language in lower case,
/// its key, and its words.
struct Entry {
    language: String,
    key: String,
    words: String,
}

/// Why a file of texts doesn't read: YAML that doesn't parse, or a fault
/// at a line.
#[derive(Debug)]
enum Fault {
    Yaml(String),
    At(usize, String),
}

/// The words of each label of the file of texts `text`, a map from
/// language tags to their entries. It refuses any other shape, a language
/// that the file gives twice, and an entry `labels` that is no map of
/// words that a label can hold. It ignores every other entry, such as
/// sokf's `description`, or the words of a limit that a file of an earlier
/// release holds.
// sokf-implements: CLI-17_AC-7
// sokf-implements: CLI-17_AC-8
fn parse(text: &str) -> Result<Vec<Entry>, Fault> {
    let doc = yaml::parse(text, 1).map_err(|e| Fault::Yaml(e.to_string()))?;
    if matches!(doc.value, Yaml::Null) {
        return Ok(Vec::new());
    }
    let Some(languages) = doc.as_map() else {
        return Err(Fault::At(
            doc.line,
            "the file is no map from language tags to their texts".into(),
        ));
    };
    let mut out = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (tag, value) in languages {
        if !text::is_language_tag(&tag.value) {
            return Err(Fault::At(
                tag.line,
                format!("`{}` is no language tag in the syntax of BCP 47", tag.value),
            ));
        }
        // A tag counts without case, so `EN` repeats `en`.
        let language = tag.value.to_ascii_lowercase();
        if let Some(first) = seen.insert(language.clone(), tag.line) {
            return Err(Fault::At(
                tag.line,
                format!("`{}` gives the language of line {first} again", tag.value),
            ));
        }
        let Some(labels) = map_of(value, &tag.value)?
            .iter()
            .find(|(key, _)| key.value == "labels")
        else {
            continue;
        };
        // sokf-implements: CLI-17_AC-3
        for (key, value) in map_of(&labels.1, "labels")? {
            out.push(Entry {
                language: language.clone(),
                key: key.value.clone(),
                words: label_words(value, &format!("labels.{}", key.value))?,
            });
        }
    }
    Ok(out)
}

/// The entries of `value`, the value of `what`, which must be a map.
fn map_of<'v>(value: &'v Spanned, what: &str) -> Result<&'v [(Spanned<String>, Spanned)], Fault> {
    value
        .as_map()
        .ok_or_else(|| Fault::At(value.line, format!("`{what}` is no map")))
}

/// The words of the label `entry`, a string that a label can hold between
/// its brackets: not blank, with no square bracket and no placeholder, and
/// not beginning with `^`, which opens a footnote reference.
fn label_words(value: &Spanned, entry: &str) -> Result<String, Fault> {
    let fail = |why: String| Fault::At(value.line, why);
    let Some(text) = value.as_str() else {
        return Err(fail(format!("`{entry}` is no string")));
    };
    if let Some(name) = placeholders(text).first() {
        return Err(fail(format!(
            "`{entry}` holds `{{{name}}}`, which is no placeholder of it; it takes no placeholder"
        )));
    }
    if text.trim().is_empty() || text.contains(['[', ']']) || text.trim().starts_with('^') {
        return Err(fail(format!(
            "`{entry}` holds no words that a label can hold between its brackets: give words with no `[` or `]` that don't begin with `^`"
        )));
    }
    Ok(text.to_string())
}

/// The name of each placeholder `{name}` of `text`: one or more letters,
/// digits, `-`, or `_` between braces, so `{}` is text.
fn placeholders(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let name = after
            .find('}')
            .map(|end| (end, &after[..end]))
            .filter(|(_, name)| {
                !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            });
        match name {
            Some((end, name)) => {
                out.push(name);
                rest = &after[end + 1..];
            }
            None => rest = after,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // sokf-tests: CLI-17_AC-6
    #[test]
    fn a_tag_is_looked_up_without_case_and_then_without_its_last_subtags() {
        assert_eq!(lookup("de-CH-1996"), ["de-ch-1996", "de-ch", "de"]);
        assert_eq!(lookup("EN"), ["en"]);
        // A single-letter subtag only introduces an extension.
        assert_eq!(lookup("en-a-bbb"), ["en-a-bbb", "en"]);
        // The whole tag is tried first, whatever its last subtag.
        assert_eq!(lookup("de-x-a"), ["de-x-a", "de"]);
        // The words of a label follow the lookup.
        let mut texts = Texts::default();
        for e in parse("de: { labels: { human: Mensch } }\n").unwrap() {
            texts.labels.insert((e.language, e.key), e.words);
        }
        let words = |tag| texts.label(&LabelFacts::new("human", Some(tag)));
        assert_eq!(words("DE-ch").as_deref(), Some("Mensch"));
        assert_eq!(words("en"), None);
        assert_eq!(texts.label(&LabelFacts::new("human", None)), None);
    }

    #[test]
    fn a_placeholder_is_a_name_between_braces() {
        assert_eq!(
            placeholders("a {count} {not here} {} {unit}{"),
            ["count", "unit"]
        );
    }

    // A file of an earlier release that words each limit still reads, and
    // gives the words of its labels alone.
    // sokf-tests: CLI-17_AC-7
    #[test]
    fn the_words_of_a_limit_are_ignored() {
        let entries = parse(
            "de:\n  limit: [x]\n  rule-unit: '{unit}'\n  units: { item: { one: Punkt } }\n  labels: { human: Mensch }\n",
        )
        .unwrap();
        let read: Vec<(&str, &str, &str)> = entries
            .iter()
            .map(|e| (e.language.as_str(), e.key.as_str(), e.words.as_str()))
            .collect();
        assert_eq!(read, [("de", "human", "Mensch")]);
    }
}
