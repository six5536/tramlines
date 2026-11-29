//! The guide that a host asks for: the guidance of a schema and each
//! complete example that some states admit, in the order of the
//! combinations, with the path and the text that the host gave it.

use serde_json::json;
use tramlines_md::{
    RepoPath,
    check::{ExampleText, NullHost, check_examples},
    derive::guide,
    grammar::{Schema, States},
};

use crate::common::{SCHEMA_ID, compile_ok, give_guidance, said, states};

/// An issue that is open or closed, of one of four kinds, and planned or
/// not, so that it has 16 combinations of states.
const ISSUE: &str = r"line-limit: 0
lifecycle:
  - key: state
    states: [open, closed]
  - key: kind
    states: [bug, feature, chore, epic]
  - key: plan
    states: [unplanned, planned]
sections:
  - heading: Problem
    level: 2
    blocks:
      - kind: prose
";

/// The guidance of the issue: a note on the type, and one heading for its
/// section.
const GUIDANCE: &str = "An issue states one problem.\n\n## Problem\n\nThe problem says what goes wrong, and for whom.\n";

/// The issue schema with its guidance and an example of each combination,
/// each named after its states as `tramlines` names it.
fn issue() -> Schema {
    let mut schema = compile_ok(ISSUE);
    assert_eq!(
        give_guidance(&mut schema, 1, GUIDANCE),
        Vec::<String>::new()
    );
    let mut examples = Vec::new();
    for state in ["open", "closed"] {
        for kind in ["bug", "feature", "chore", "epic"] {
            for plan in ["unplanned", "planned"] {
                examples.push(ExampleText {
                    path: RepoPath::parse(&format!("/issue.{state}-{kind}-{plan}.example.md"))
                        .expect("a path"),
                    text: format!(
                        "---\nstate: {state}\nkind: {kind}\nplan: {plan}\n---\n\n## Problem\n\nThe kettle of this {kind} takes too long to boil.\n"
                    ),
                });
            }
        }
    }
    // The host passes them in another order than the combinations.
    examples.reverse();
    let findings: Vec<String> = check_examples(
        &mut schema,
        examples,
        &NullHost,
        &RepoPath::root(),
        SCHEMA_ID,
    )
    .iter()
    .map(said)
    .collect();
    assert_eq!(findings, Vec::<String>::new());
    schema
}

/// The path of each example of `schema`'s guide at `at`.
fn paths(schema: &Schema, at: &States) -> Vec<String> {
    guide(schema, at)
        .examples
        .iter()
        .map(|e| e.path.to_string())
        .collect()
}

// The guide at the open states alone gives the guidance and the eight
// examples of those states, in the order of the combinations, whatever
// the order in which the host passed them.
// sokf-tests: TLMD_320
// sokf-tests: MD-13_AC-7
#[test]
fn guide_examples_at_open_states() {
    let schema = issue();
    let open = guide(&schema, &states(&[("state", "open")]));
    assert_eq!(open.guidance.as_deref(), Some(GUIDANCE));
    assert_eq!(
        paths(&schema, &states(&[("state", "open")])),
        [
            "/issue.open-bug-unplanned.example.md",
            "/issue.open-bug-planned.example.md",
            "/issue.open-feature-unplanned.example.md",
            "/issue.open-feature-planned.example.md",
            "/issue.open-chore-unplanned.example.md",
            "/issue.open-chore-planned.example.md",
            "/issue.open-epic-unplanned.example.md",
            "/issue.open-epic-planned.example.md",
        ]
    );
    assert!(
        open.examples[0].text.contains("this bug takes"),
        "{}",
        open.examples[0].text
    );
}

// The states of one combination admit its example alone, several states of
// a dimension admit an example of each, and no states admit every example.
// sokf-tests: TLMD_320
// sokf-tests: MD-13_AC-7
#[test]
fn the_states_asked_for_choose_the_examples() {
    let schema = issue();
    let one = states(&[("state", "closed"), ("kind", "chore"), ("plan", "planned")]);
    assert_eq!(
        paths(&schema, &one),
        ["/issue.closed-chore-planned.example.md"]
    );
    let mut either = states(&[("kind", "epic"), ("plan", "planned")]);
    either
        .0
        .insert("state".into(), vec!["closed".into(), "open".into()]);
    assert_eq!(
        paths(&schema, &either),
        [
            "/issue.open-epic-planned.example.md",
            "/issue.closed-epic-planned.example.md",
        ]
    );
    assert_eq!(paths(&schema, &States::default()).len(), 16);
    // A state that the lifecycle doesn't declare admits no example.
    assert_eq!(
        paths(&schema, &states(&[("state", "draft")])),
        Vec::<String>::new()
    );
}

// A schema whose host passed no guidance and no example gives a guide with
// neither.
// sokf-tests: TLMD_320
// sokf-tests: MD-13_AC-7
#[test]
fn a_schema_without_guidance_or_examples_gives_an_empty_guide() {
    let schema = compile_ok(ISSUE);
    let g = guide(&schema, &states(&[("state", "open")]));
    assert_eq!(g.guidance, None);
    assert!(g.examples.is_empty(), "{:?}", g.examples);
}

// The guide serialises as two fields, the guidance and the examples, each
// example with its path and its text.
// sokf-tests: MD-13_AC-7
#[test]
fn the_guide_serialises_as_the_guidance_and_the_examples() {
    let schema = issue();
    // sokf:begin guide
    // The guide of a document at its states, or at the states that it is
    // moving to: the guidance of the schema and each complete example that
    // those states admit, for a host to show the writer.
    let at = states(&[("state", "open"), ("kind", "bug"), ("plan", "planned")]);
    let json = serde_json::to_value(guide(&schema, &at)).expect("the guide serialises");
    // sokf:end guide
    assert_eq!(
        json,
        json!({
            "guidance": GUIDANCE,
            "examples": [{
                "path": "/issue.open-bug-planned.example.md",
                "text": "---\nstate: open\nkind: bug\nplan: planned\n---\n\n## Problem\n\nThe kettle of this bug takes too long to boil.\n",
            }],
        })
    );
}
