//! `tramlines new`: the skeleton of a new document at the states that the
//! command line names, with its id and its title, after the check of the
//! schema, its complete examples, and its guidance, and of the skeleton for
//! those values, and on stderr the guidance and the path of the example of
//! those states.

use std::{collections::BTreeMap, path::Path};

use serde_json::json;
use tramlines_md::{
    Locator, RepoPath, Severity,
    check::{self, CheckOptions, ExampleText, GuidanceText, check_against},
    derive::{SKELETON_GAPS, derived_title, guide, skeleton},
    document::Document,
    edit::{apply, line_edits},
    grammar::{Schema, States},
    markdown::Dialect,
    text,
};

use crate::{
    Stop,
    cli::NewArgs,
    guide, load,
    texts::{Texts, Words},
};

/// Print the skeleton of a new document, with its guide on stderr, or one
/// JSON object with its id, the skeleton and the guide.
// sokf-implements: CLI-12_AC-1
// sokf-implements: CLI-12_AC-10
// sokf-implements: CLI-12_AC-15
// sokf-implements: CLI-12_AC-17
pub fn new(args: &NewArgs) -> Result<u8, Stop> {
    let engine = load::engine(args.formats.as_deref())?;
    // A schema with errors sends the user to `validate` with the files
    // that this run reads, which its check depends on.
    let files = [
        ("--formats", args.formats.as_deref()),
        ("--texts", args.texts.as_deref()),
    ];
    let mut schema = load::compiled(&engine, &args.schema, &files)?;
    let texts = Texts::load(args.texts.as_deref())?;
    let host = Words(&texts);
    let schema_id = load::schema_id(&args.schema);
    // The command line is read against the compiled schema first, so that
    // a mistake in it is named before a fault of the schema.
    let states = states(&schema, &args.state)?;
    let id = id(&schema, args, &states)?;
    // sokf-implements: CLI-12_AC-7
    // sokf-implements: CLI-12_AC-13
    let has_title = declares(&schema, "title");
    if args.title.is_some() && !has_title {
        return Err(Stop::plain(format!(
            "{}: the schema declares no frontmatter key `title`",
            args.schema.display()
        )));
    }
    // The title is the one `--title` names, else the words of the slug, or
    // of the id, where the schema declares a title.
    // An empty `--title` names no title, so the title comes from the slug or
    // the id, as without the option, and words that hold nothing name none.
    let named = args.title.as_ref().filter(|t| !blank(t));
    let title = match (named, &args.slug, &id) {
        (Some(title), _, _) => Some(title.clone()),
        (None, Some(slug), _) if has_title => Some(derived_title(slug)),
        (None, None, Some(id)) if has_title => Some(derived_title(id)),
        _ => None,
    }
    .filter(|t| !blank(t));
    let mut values = BTreeMap::new();
    if let Some(title) = named {
        fixed(&schema, "title", title)?;
    }
    for (key, value) in [("id", &id), ("title", &title)] {
        if let Some(value) = value {
            values.insert(key.to_string(), value.clone());
        }
    }
    let beside = checked(&mut schema, &args.schema, &files, &host, &schema_id)?;
    // The schema passed its check, so a skeleton that the engine refuses
    // can't write the id or the title where the schema binds them.
    // sokf-implements: CLI-12_AC-8
    // sokf-implements: CLI-12_AC-9
    // sokf-implements: CLI-12_AC-12
    let made = skeleton(&schema, &states, &host, &values).map_err(|refusals| {
        let first = refusals.first();
        Stop::plain(first.map_or_else(String::new, |r| {
            format!(
                "the new document fails the schema at line {} of the schema: [{}] {}",
                r.line, r.criterion, r.what
            )
        }))
    })?;
    let document = bind(&schema, &states, &host, &schema_id, &made)?;
    // Each example is named as the command line spells the schema's
    // directory, as a finding on it is, so that the writer can open it.
    let guide = guide(&schema, &states);
    let examples: Vec<String> = guide
        .examples
        .iter()
        .map(|e| {
            beside
                .iter()
                .find(|b| b.path == e.path)
                .map_or_else(|| e.path.to_string(), |b| b.shown.clone())
        })
        .collect();
    if args.json {
        let mut one = json!({});
        // A skeleton holds an empty `id` until the command line names one.
        if let Some(id) = id
            .or_else(|| value_of(&document, "id"))
            .filter(|id| !id.is_empty())
        {
            one["id"] = json!(id);
        }
        one["document"] = json!(document);
        one["guide"] = json!({
            "guidance": guide.guidance,
            "examples": guide
                .examples
                .iter()
                .zip(&examples)
                .map(|(e, path)| json!({ "path": path, "text": e.text }))
                .collect::<Vec<_>>(),
        });
        println!("{one}");
    } else {
        print!("{document}");
        eprint!("{}", guide::text(guide.guidance.as_deref(), &examples));
    }
    Ok(0)
}

/// Check `schema`, compiled from `path`, and the guidance and the complete
/// examples beside it, as `validate` checks them, with `host`, and return
/// the files of the examples. The guidance and the examples stay in
/// `schema`, for the guide, and so that the failure of a value quotes the
/// line of an example. An error stops the run before any document is
/// derived, and sends the user to `validate` with `files`, which reports
/// it.
// sokf-implements: CLI-12_AC-11
// sokf-implements: CLI-7_AC-2
fn checked(
    schema: &mut Schema,
    path: &Path,
    files: &[(&str, Option<&Path>)],
    host: &Words<'_>,
    id: &str,
) -> Result<Vec<load::Beside>, Stop> {
    let mut found = check::check_schema(schema, host, &RepoPath::root(), id);
    if let Some((beside, text)) = load::guidance(path)? {
        let guidance = GuidanceText {
            path: beside.path,
            line: 1,
            text,
        };
        found.extend(check::check_guidance(schema, guidance, host));
    }
    let (beside, texts): (Vec<_>, Vec<_>) = load::examples(path, schema)?.into_iter().unzip();
    let examples = beside
        .iter()
        .zip(texts)
        .map(|(b, text)| ExampleText {
            path: b.path.clone(),
            text,
        })
        .collect();
    found.extend(check::check_examples(
        schema,
        examples,
        host,
        &RepoPath::root(),
        id,
    ));
    found.extend(load::misnamed(schema, id));
    if found.iter().any(|f| f.severity == Severity::Error) {
        return Err(load::has_errors(path, files));
    }
    Ok(beside)
}

/// Refuse a value that `--title` names for `key` where the schema
/// fixes the key by `const` to another value, which the new document can't
/// hold.
// sokf-implements: CLI-12_AC-16
fn fixed(schema: &Schema, key: &str, value: &str) -> Result<(), Stop> {
    let fixed = schema.core.constraint(key).and_then(|c| c.const_.as_ref());
    match fixed {
        Some(fixed) if fixed != value => Err(Stop::plain(format!(
            "`{value}` is not `{fixed}`, the `{key}` that the schema fixes"
        ))),
        _ => Ok(()),
    }
}

/// One state of each dimension: the state that `--state` names, else the
/// dimension's first.
// sokf-implements: CLI-12_AC-2
// sokf-implements: CLI-12_AC-3
fn states(schema: &Schema, named: &[(String, String)]) -> Result<States, Stop> {
    let mut states = States::default();
    for (key, state) in named {
        let Some(dim) = schema.core.dimension(key) else {
            let lifecycle = &schema.core.lifecycle;
            return Err(Stop::plain(if lifecycle.is_empty() {
                format!("`{key}` is no lifecycle key: the schema declares no lifecycle")
            } else {
                format!(
                    "`{key}` is no lifecycle key; the keys are {}",
                    text::code_list(lifecycle.iter().map(|d| &d.key), ", ")
                )
            }));
        };
        if !dim.states.contains(state) {
            return Err(Stop::plain(format!(
                "`{state}` is no state of `{key}`; the states are {}",
                text::code_list(&dim.states, ", ")
            )));
        }
        states.0.insert(key.clone(), vec![state.clone()]);
    }
    for dim in &schema.core.lifecycle {
        if !states.0.contains_key(&dim.key)
            && let Some(first) = dim.states.first()
        {
            states.0.insert(dim.key.clone(), vec![first.clone()]);
        }
    }
    Ok(states)
}

/// Whether the schema declares the frontmatter key `key`.
fn declares(schema: &Schema, key: &str) -> bool {
    schema.core.frontmatter.iter().any(|(k, _)| k == key)
}

/// The id that `--id` names, or that `--slug` fills into the id template.
/// `None` where the command line names neither.
// sokf-implements: CLI-12_AC-4
// sokf-implements: CLI-12_AC-5
// sokf-implements: CLI-12_AC-6
fn id(schema: &Schema, args: &NewArgs, states: &States) -> Result<Option<String>, Stop> {
    if (args.id.is_some() || args.slug.is_some()) && !declares(schema, "id") {
        return Err(Stop::plain(
            "the schema declares no frontmatter key `id`".into(),
        ));
    }
    let template = schema.core.id_template();
    // An `--id` that holds nothing names no id, as an empty `--title` names
    // no title.
    if let Some(id) = args.id.as_ref().filter(|i| !blank(i)) {
        if let Some(t) = template
            && !t.matches(id)
        {
            return Err(Stop::plain(format!(
                "`{id}` does not match the id template `{}`",
                t.regex()
            )));
        }
        return Ok(Some(id.clone()));
    }
    let Some(slug) = &args.slug else {
        return Ok(None);
    };
    let Some(t) = template.filter(|t| t.has_slug()) else {
        return Err(Stop::plain(
            "the schema's `id` has no template with a `slug` hole; name the id with `--id`".into(),
        ));
    };
    if t.seq_width().is_some() {
        return Err(Stop::plain(
            "the id template has a `seq` hole; name the whole id with `--id`".into(),
        ));
    }
    t.render_with(1, Some(slug), states)
        .map(Some)
        .map_err(Stop::plain)
}

/// The value of the frontmatter key `key` in `document`.
fn value_of(document: &str, key: &str) -> Option<String> {
    let parsed = Document::parse(RepoPath::root(), document, &Dialect::default());
    parsed
        .frontmatter?
        .get(key)
        .and_then(tramlines_md::Spanned::scalar_text)
}

/// The skeleton `document` with the headings and units that its frontmatter
/// binds repaired, as `--fix` repairs them, once its check against the
/// schema as a document finds no fault of the id or the title. An error
/// whose key `SKELETON_GAPS` holds is a part that the writer has still to
/// write. Any other error, and a frontmatter that doesn't read, is a fault
/// of the id or the title, which stops the run, because no document with
/// them passes.
// sokf-implements: CLI-12_AC-8
// sokf-implements: CLI-12_AC-12
fn bind(
    schema: &Schema,
    states: &States,
    host: &Words<'_>,
    id: &str,
    document: &str,
) -> Result<String, Stop> {
    let check = |text: &str| {
        let parsed = Document::parse(RepoPath::root(), text, &Dialect::default());
        let mut out = check_against(
            parsed.view(),
            schema,
            states,
            host,
            CheckOptions::default(),
            Locator::schema(id),
        );
        if let Some(problem) = &parsed.problem {
            out.findings.insert(0, problem.clone());
        }
        (parsed, out)
    };
    let (parsed, out) = check(document);
    let edits = if parsed.problem.is_some() {
        Vec::new()
    } else {
        line_edits(
            &parsed.text,
            &parsed.segments,
            &out.repairs,
            &out.label_repairs,
            None,
        )
    };
    let bound = if edits.is_empty() {
        document.to_string()
    } else {
        apply(&parsed.text, &edits).map_err(|e| Stop::plain(e.to_string()))?
    };
    let (_, out) = check(&bound);
    let fault = out
        .findings
        .iter()
        .find(|f| f.severity == Severity::Error && !SKELETON_GAPS.contains(&f.criterion.as_str()));
    if let Some(f) = fault {
        return Err(Stop::plain(format!(
            "the new document fails the schema at line {}: [{}] {}",
            f.line.unwrap_or(0),
            f.criterion,
            f.message
        )));
    }
    Ok(bound)
}

/// Whether `text` holds nothing but whitespace, as a frontmatter value
/// that holds no value does.
fn blank(text: &str) -> bool {
    text.trim().is_empty()
}
