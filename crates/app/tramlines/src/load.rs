//! What the commands read: files, standard input, the format of each
//! document, the formats file, the schema, and the complete examples and
//! the guidance beside it.

use std::{
    fmt::Write as _,
    io::Read,
    path::{Path, PathBuf},
};

use tramlines_md::{
    Finding, RepoPath, Spanned,
    document::Document,
    grammar::{
        FormatRegistry, FormatSource, Grammar, RegexCache, Schema, States, compile, load_grammar,
    },
    markdown::Dialect,
    text, yaml,
};

use crate::{Stop, cli::FORMATS};

/// Whether `path` names standard input.
pub fn is_stdin(path: &Path) -> bool {
    path.as_os_str() == "-"
}

/// The UTF-8 byte order mark, which an editor on Windows can write at the
/// start of a file.
pub const BOM: char = '\u{feff}';

/// The text of `path`, without a byte order mark.
// sokf-implements: CLI-8_AC-3
pub fn read(path: &Path) -> Result<String, Stop> {
    let text = read_raw(path)?;
    Ok(match text.strip_prefix(BOM) {
        Some(rest) => rest.to_string(),
        None => text,
    })
}

// sokf-implements: CLI-5_AC-2
fn read_raw(path: &Path) -> Result<String, Stop> {
    std::fs::read_to_string(path).map_err(|e| Stop::plain(format!("{}: {e}", path.display())))
}

/// The text of a document as it is written, byte order mark and all: a
/// file, or standard input for `-`.
// sokf-implements: CLI-11_AC-1
pub fn read_doc(path: &Path) -> Result<String, Stop> {
    if !is_stdin(path) {
        return read_raw(path);
    }
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| Stop::plain(format!("-: {e}")))?;
    Ok(text)
}

/// The format of `doc`: the one `--format` names, else the one its
/// extension matches. Standard input has no extension.
// sokf-implements: CLI-3_AC-1
// sokf-implements: TL_88
// sokf-implements: TL_89
// sokf-implements: TL_90
// sokf-implements: TL_91
pub fn format_of(doc: &Path, named: Option<&str>) -> Result<&'static str, Stop> {
    let known = || text::code_list(FORMATS.iter().map(|(f, _)| f), ", ");
    if let Some(name) = named {
        return FORMATS
            .iter()
            .find(|(f, _)| *f == name)
            .map(|(f, _)| *f)
            // sokf-implements: CLI-3_AC-6
            // sokf-implements: CLI-3_AC-7
            .ok_or_else(|| {
                Stop::on(
                    "TL_91",
                    format!("no format `{name}`; the formats are {}", known()),
                )
            });
    }
    // sokf-implements: CLI-11_AC-2
    if is_stdin(doc) {
        return Err(Stop::on(
            "TL_90",
            format!(
                "-: standard input has no extension; name its format with `--format` ({})",
                known()
            ),
        ));
    }
    let ext = doc.extension().and_then(|e| e.to_str()).unwrap_or("");
    FORMATS
        .iter()
        .find(|(_, exts)| exts.contains(&ext))
        .map(|(f, _)| *f)
        // sokf-implements: CLI-3_AC-4
        // sokf-implements: CLI-3_AC-5
        .ok_or_else(|| {
            Stop::on(
                "TL_90",
                format!(
                    "{}: no format matches the extension `{ext}`; name one with `--format` ({})",
                    doc.display(),
                    known()
                ),
            )
        })
}

/// The engine's state for one run: the grammar, the regex cache and the
/// layer of the formats file.
pub struct Engine {
    /// The markdown grammar on the core grammar.
    pub grammar: Grammar,
    /// The compiled regular expressions.
    pub regexes: RegexCache,
    /// The formats file, or an empty registry.
    pub registry: FormatRegistry,
}

/// The engine, with the formats file that `formats` names.
// sokf-implements: CLI-2_AC-1
// sokf-implements: TL_86
// sokf-implements: TL_87
pub fn engine(formats: Option<&Path>) -> Result<Engine, Stop> {
    let grammar = load_grammar().map_err(|e| Stop::plain(e.to_string()))?;
    let regexes = RegexCache::new();
    let registry = match formats {
        Some(path) => formats_file(path, &grammar, &regexes)?,
        // sokf-implements: CLI-2_AC-4
        None => FormatRegistry::default(),
    };
    Ok(Engine {
        grammar,
        regexes,
        registry,
    })
}

/// The formats file at `path`, its entries labelled with the path.
// sokf-implements: CLI-2_AC-2
fn formats_file(
    path: &Path,
    grammar: &Grammar,
    regexes: &RegexCache,
) -> Result<FormatRegistry, Stop> {
    // sokf-implements: CLI-2_AC-3
    let fail = |why: String| Stop::on("TL_87", format!("{}: {why}", path.display()));
    // A YAML anchor, alias or tag breaks TL_14, as it does in a schema.
    // sokf-implements: TL_14
    let root = yaml::parse(&read(path)?, 1).map_err(|e| {
        if e.is_refused() {
            Stop::on("TL_14", format!("{}: {e}", path.display()))
        } else {
            fail(e.to_string())
        }
    })?;
    let registry = root
        .get("registry")
        .ok_or_else(|| fail("no registry".into()))?;
    FormatRegistry::from_yaml_at(
        registry,
        root.get("types"),
        FormatSource::File(path.display().to_string()),
        grammar,
        regexes,
        &RepoPath::root(),
        None,
    )
    // A fault in the registry is the fault it would be in a schema's own
    // `formats`, so it keeps that criterion's key.
    // sokf-implements: TL_124
    // sokf-implements: CLI-2_AC-5
    .map_err(|findings| {
        Stop::each(findings.into_iter().map(|f| {
            let at = f.line.map_or_else(String::new, |l| format!(":{l}"));
            (
                f.criterion,
                format!("{}{at}: {}", path.display(), f.message),
            )
        }))
    })
}

/// The schema at `path`, which a command other than `validate` needs whole:
/// one that does not compile stops the run, and the stop sends the user
/// to `validate` with `files`, as `has_errors` does.
pub fn compiled(
    engine: &Engine,
    path: &Path,
    files: &[(&str, Option<&Path>)],
) -> Result<Schema, Stop> {
    schema(engine, path)?.map_err(|_| has_errors(path, files))
}

/// The stop of a command other than `validate` on the schema at `path`,
/// which has errors: it sends the user to `validate` with `files`, each
/// option that names a file and the file that the run read, so that
/// `validate` checks what the run checked and reports the errors.
pub fn has_errors(path: &Path, files: &[(&str, Option<&Path>)]) -> Stop {
    let shown = path.display();
    let mut run = format!("tramlines validate --schema {shown}");
    for (option, file) in files {
        if let Some(file) = file {
            let _ = write!(run, " {option} {}", file.display());
        }
    }
    Stop::plain(format!("{shown}: the schema has errors; run `{run}`"))
}

/// The id of the schema at `path`: the stem of its filename.
// sokf-implements: CLI-1_AC-3
pub fn schema_id(path: &Path) -> String {
    path.file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned())
}

/// The schema at `path`, compiled over the formats file, or the findings
/// that keep it from compiling. A schema that does not parse as YAML
/// stops the run.
// sokf-implements: TL_14
pub fn schema(engine: &Engine, path: &Path) -> Result<Result<Schema, Vec<Finding>>, Stop> {
    // A YAML anchor, alias or tag breaks TL_14; any other fault, TL_13.
    // sokf-implements: CLI-5_AC-3
    // sokf-implements: CLI-6_AC-1
    let written = yaml::parse(&read(path)?, 1).map_err(|e| {
        let criterion = if e.is_refused() { "TL_14" } else { "TL_13" };
        Stop::on(criterion, format!("{}: {e}", path.display()))
    })?;
    Ok(compile(
        &written,
        &engine.grammar,
        &engine.registry,
        &engine.regexes,
        &RepoPath::root(),
        &schema_id(path),
        &Dialect::default(),
    ))
}

/// A file beside the schema, a complete example or the guidance, as the
/// command finds it.
#[derive(Debug, Clone)]
pub struct Beside {
    /// The file.
    pub file: PathBuf,
    /// The file as the report names it: the schema as the command line
    /// spells it, with the file's name in place of the schema's.
    pub shown: String,
    /// The path that the engine parses the file at: `/` and the file's
    /// name.
    pub path: RepoPath,
}

/// The extensions of a file that the command reads as a schema beside
/// another, whose examples it can claim.
const SCHEMA_EXTENSIONS: &[&str] = &["yaml", "yml", "json"];

/// The complete examples beside `schema`, compiled from `path`,
/// `<dir>/<stem>.<ext>`: each file in `<dir>` named `<stem>.example.md` or
/// `<stem>.<states>.example.md`, but for one that another schema beside it
/// claims, as `sibling_claims` decides. The examples whose names spell the
/// states in their frontmatter come first, then the others, each in the
/// order of their names, so that a second example at one combination is
/// the misnamed one.
// sokf-implements: TL_148
pub fn examples(path: &Path, schema: &Schema) -> Result<Vec<(Beside, String)>, Stop> {
    let stem = schema_id(path);
    let listed = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let spelt_dir = spelt_dir(path);
    let fail = |e: std::io::Error| Stop::plain(format!("{}: {e}", listed.display()));
    let mut files = Vec::new();
    for entry in std::fs::read_dir(listed).map_err(fail)? {
        let file = entry.map_err(fail)?.path();
        if file.is_file() {
            files.push(file);
        }
    }
    let siblings = siblings(&files, path, &stem);
    let combinations: Vec<String> = schema
        .combinations()
        .iter()
        .filter_map(|c| spelling(schema, c))
        .collect();
    let mut out = Vec::new();
    for file in files {
        let Some(name) = file.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some(spelt) = spelt_states(name, &stem) else {
            continue;
        };
        if !combinations.iter().any(|c| c == spelt) && sibling_claims(&siblings, name, &stem) {
            continue;
        }
        let Some(at) = RepoPath::parse(&format!("/{name}")) else {
            continue;
        };
        let text = read(&file)?;
        let parsed = Document::parse(at.clone(), &text, &Dialect::default());
        let right = spelling(schema, &schema.states(parsed.frontmatter.as_ref()))
            .is_some_and(|held| held == spelt);
        out.push((
            !right,
            Beside {
                shown: format!("{spelt_dir}{name}"),
                path: at,
                file,
            },
            text,
        ));
    }
    out.sort_by(|a, b| (a.0, &a.1.shown).cmp(&(b.0, &b.1.shown)));
    Ok(out.into_iter().map(|(_, b, text)| (b, text)).collect())
}

/// The schema at `path` as the command line spells it, up to its file
/// name, so that a file beside it is named in the same spelling on every
/// platform.
fn spelt_dir(path: &Path) -> String {
    let given = path.display().to_string();
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    given
        .strip_suffix(&name)
        .map_or_else(String::new, str::to_string)
}

/// The guidance beside `schema`, `<dir>/<stem>.guidance.md` for the schema
/// `<dir>/<stem>.<ext>`, with its text, or `None` where no such file
/// exists. A schema read from standard input has no directory, and so no
/// guidance.
// sokf-implements: CLI-1_AC-16
pub fn guidance(schema: &Path) -> Result<Option<(Beside, String)>, Stop> {
    if is_stdin(schema) {
        return Ok(None);
    }
    let name = format!("{}.guidance.md", schema_id(schema));
    let file = schema.with_file_name(&name);
    if !file.is_file() {
        return Ok(None);
    }
    let Some(path) = RepoPath::parse(&format!("/{name}")) else {
        return Ok(None);
    };
    let text = read(&file)?;
    Ok(Some((
        Beside {
            // In the spelling of the schema's directory on the command
            // line, as an example is named.
            shown: format!("{}{name}", spelt_dir(schema)),
            path,
            file,
        },
        text,
    )))
}

/// Another schema beside the schema that the command checks, whose stem
/// can name the same examples: its stem, and the name that each
/// combination of its states spells, where its lifecycle reads.
struct Sibling {
    stem: String,
    combinations: Vec<String>,
}

/// The other schemas among `files`, beside the schema at `path` of the
/// stem `stem`, whose stems can name an example of that stem: one that
/// starts with the other followed by a dot.
fn siblings(files: &[PathBuf], path: &Path, stem: &str) -> Vec<Sibling> {
    files
        .iter()
        .filter(|f| f.file_name() != path.file_name())
        .filter(|f| {
            f.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| SCHEMA_EXTENSIONS.contains(&e))
        })
        .filter_map(|f| {
            let other = schema_id(f);
            let overlaps =
                |a: &str, b: &str| a.strip_prefix(b).is_some_and(|rest| rest.starts_with('.'));
            (overlaps(&other, stem) || overlaps(stem, &other)).then(|| Sibling {
                combinations: std::fs::read_to_string(f)
                    .ok()
                    .and_then(|t| spelt_combinations(&t))
                    .unwrap_or_default(),
                stem: other,
            })
        })
        .collect()
}

/// Whether a schema of `siblings` claims the file `name` that the schema
/// of the stem `stem` could read as an example whose name spells none of
/// its combinations: one whose combination the name spells, else one
/// with a longer stem that the name fits, so that a misnamed example is
/// the example of the longest stem that it fits.
fn sibling_claims(siblings: &[Sibling], name: &str, stem: &str) -> bool {
    let spells = |s: &Sibling| {
        spelt_states(name, &s.stem).is_some_and(|spelt| s.combinations.iter().any(|c| c == spelt))
    };
    siblings.iter().any(spells)
        || siblings
            .iter()
            .any(|s| s.stem.len() > stem.len() && spelt_states(name, &s.stem).is_some())
}

/// The name that each combination of the lifecycle of the schema written
/// as `text` spells, read from the YAML alone, or `None` where its
/// lifecycle doesn't read.
fn spelt_combinations(text: &str) -> Option<Vec<String>> {
    let yaml = yaml::parse(text, 1).ok()?;
    let mut out: Vec<Vec<String>> = vec![Vec::new()];
    for dim in yaml
        .get("lifecycle")
        .map_or(Some(&[][..]), Spanned::as_seq)?
    {
        let states = dim
            .get("states")?
            .as_seq()?
            .iter()
            .map(Spanned::scalar_text)
            .collect::<Option<Vec<String>>>()?;
        out = out
            .into_iter()
            .flat_map(|base| {
                states.iter().map(move |state| {
                    let mut one = base.clone();
                    one.push(state.clone());
                    one
                })
            })
            .collect();
    }
    Some(out.into_iter().map(|c| c.join("-")).collect())
}

/// The name that `states` spell for `schema`: the state of each dimension
/// of its lifecycle, in its order, joined by hyphens, or `None` where
/// `states` hold none for a dimension.
fn spelling(schema: &Schema, states: &States) -> Option<String> {
    let held = schema
        .core
        .lifecycle
        .iter()
        .map(|d| states.0.get(&d.key)?.first().map(String::as_str))
        .collect::<Option<Vec<&str>>>()?;
    Some(held.join("-"))
}

/// The states that `name` spells as the name of a complete example of the
/// schema `stem`: `""` for `<stem>.example.md`, `<states>` for
/// `<stem>.<states>.example.md`, and `None` where `name` is no name of an
/// example of the schema.
fn spelt_states<'n>(name: &'n str, stem: &str) -> Option<&'n str> {
    let rest = name.strip_prefix(stem)?.strip_suffix(".example.md")?;
    if rest.is_empty() {
        return Some(rest);
    }
    rest.strip_prefix('.').filter(|states| !states.is_empty())
}

/// An error on each complete example that `check_examples` kept in
/// `schema`, of the schema `stem`, whose name spells other states than its
/// frontmatter holds: those states joined by hyphens, in the order of the
/// lifecycle's keys, or none for a schema with no lifecycle. An example
/// whose frontmatter lacks the state of a dimension already fails its
/// schema, so its name goes unchecked.
// sokf-implements: TL_149
// sokf-implements: CLI-1_AC-15
pub fn misnamed(schema: &Schema, stem: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for example in &schema.examples {
        let Some(held) = spelling(schema, &example.states) else {
            continue;
        };
        let Some(spelt) = spelt_states(example.path.file_name(), stem) else {
            continue;
        };
        if spelt == held {
            continue;
        }
        let name = if spelt.is_empty() {
            "no state".to_string()
        } else {
            text::code(spelt)
        };
        let frontmatter = if schema.core.lifecycle.is_empty() {
            "the schema has no lifecycle".to_string()
        } else {
            format!("the frontmatter holds {}", text::code(&held))
        };
        out.push(Finding::error(
            example.path.clone(),
            None,
            "TL_149",
            format!("the name spells {name}, and {frontmatter}"),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_of_an_example_spells_its_states() {
        assert_eq!(spelt_states("issue.example.md", "issue"), Some(""));
        assert_eq!(
            spelt_states("issue.open-feature.example.md", "issue"),
            Some("open-feature")
        );
        assert_eq!(
            spelt_states("issue.v2.open.example.md", "issue"),
            Some("v2.open")
        );
        assert_eq!(spelt_states("issues.example.md", "issue"), None);
        assert_eq!(spelt_states("issue..example.md", "issue"), None);
        assert_eq!(spelt_states("issue.open.md", "issue"), None);
        assert_eq!(
            spelt_states("issue.v2.open.example.md", "issue.v2"),
            Some("open")
        );
    }

    #[test]
    fn a_schema_spells_its_combinations_in_the_order_of_its_lifecycle() {
        let text = "lifecycle:\n  - { key: state, states: [open, closed] }\n  - { key: kind, states: [bug, v1.0] }\n";
        assert_eq!(
            spelt_combinations(text),
            Some(vec![
                "open-bug".to_string(),
                "open-v1.0".to_string(),
                "closed-bug".to_string(),
                "closed-v1.0".to_string()
            ])
        );
        assert_eq!(
            spelt_combinations("line-limit: 0\n"),
            Some(vec![String::new()])
        );
        assert_eq!(spelt_combinations("lifecycle: [\n"), None);
    }
}
