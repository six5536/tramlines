---
type: HowTo
id: how-to-gate-rules-by-state
title: Apply a rule in some states only
description: Declare the states that a document moves through, and gate a section, a block, or a frontmatter key to some of them with `only`.
order: 30
---

# Apply a rule in some states only

When a document changes as its work progresses, declare its states in a `lifecycle`. An issue, for example, gains an outcome when it closes. Then gate each rule that applies only in some states with `only`. At the end, one schema describes the document in every state, and the check requires the parts that each state needs.

In this guide, you write a schema for an issue, which is open or closed, and a bug or a feature. Only a bug includes a reproduction, and only a closed issue includes an outcome and a date.

## Before you begin

- A schema with sections and frontmatter, as in [Your first schema][sokf:tutorial-first-schema].

## Steps

1. Declare each dimension of the lifecycle under `lifecycle`, in order, with its frontmatter `key` and its `states`. Each dimension is a required frontmatter key whose value is one of its states. Don't declare the key again under `frontmatter`. Explain the states to a writer in the guidance of the schema, before its first heading, as [Write examples and guidance][sokf:how-to-write-examples-and-guidance] shows.

2. Set `only` on each rule that applies only in some states. `only` maps a dimension to a state, or to a list of states. A rule with `only` applies when the state of the document is in the set for every dimension that `only` names. Any rule can take `only`: a section, a block, a frontmatter key, or any other rule of a schema.

**`issue.yaml`**

```yaml
line-limit: 0
lifecycle:
  - key: state
    states: [open, closed]
  - { key: kind, states: [bug, feature] }
frontmatter:
  title: {}
  closed-on:
    pattern: '^\d{4}-\d{2}-\d{2}$'
    only: { state: closed }
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
  - heading: Reproduction
    level: 2
    only: { kind: bug }
    blocks:
      - kind: numbered-list
  - heading: Outcome
    level: 2
    only: { state: closed, kind: [bug, feature] }
    blocks:
      - kind: prose
```

3. Write an example of the issue for each combination of states, in a file of its own beside the schema. Name each file after the schema and its states, joined by hyphens in the order of the lifecycle, such as `issue.open-bug.example.md` for an open bug. The command checks each example at the states in its frontmatter, as it checks a document, and reports each combination that has no example, so that a writer can always see a whole issue in the states that they are writing:

**`issue.open-bug.example.md`**

```markdown
---
title: The parser rejects a tab
state: open
kind: bug
---

# The parser rejects a tab

A list item indented with a tab is read as a code block.

## Reproduction

1. Indent a list item with a tab.
2. Run the check.
```

**`issue.open-feature.example.md`**

```markdown
---
title: Read a tab as four spaces
state: open
kind: feature
---

# Read a tab as four spaces

A tab before a list item counts as four spaces, as most editors show it.
```

**`issue.closed-bug.example.md`**

```markdown
---
title: The parser rejects a tab
state: closed
kind: bug
closed-on: "2026-09-30"
---

# The parser rejects a tab

A list item indented with a tab is read as a code block.

## Reproduction

1. Indent a list item with a tab.
2. Run the check.

## Outcome

The parser now reads a tab as four spaces.
```

**`issue.closed-feature.example.md`**

```markdown
---
title: Read a tab as four spaces
state: closed
kind: feature
closed-on: "2026-10-14"
---

# Read a tab as four spaces

A tab before a list item counts as four spaces, as most editors show it.

## Outcome

The parser reads a tab as four spaces, and the guide says so.
```

4. Check an open bug. This open bug includes a reproduction but lacks an outcome and a date:

**`tab.md`**

```markdown
---
title: The parser rejects a tab
state: open
kind: bug
---

# The parser rejects a tab

A list item indented with a tab is read as a code block.

## Reproduction

1. Indent a list item with a tab.
2. Run the check.
```

```console
$ tramlines validate --schema issue.yaml tab.md
0 errors, 0 warnings
```

5. Change the state, and check again. After the bug is closed, the check requires the outcome and the date:

**`tab.md`**

```markdown
---
title: The parser rejects a tab
state: closed
kind: bug
---

# The parser rejects a tab

A list item indented with a tab is read as a code block.

## Reproduction

1. Indent a list item with a tab.
2. Run the check.
```

```console
$ tramlines validate --schema issue.yaml tab.md
tab.md: error[TLMD_18]: section `## Outcome` is missing (schema issue, section "Outcome")
tab.md:2: error[TL_54]: frontmatter key `closed-on` is missing (schema issue, key `closed-on`)
2 errors, 0 warnings
[exit 1]
```

The check reports a part that the state of the document doesn't allow as undeclared. A feature can't include a reproduction:

**`tabs-as-spaces.md`**

```markdown
---
title: Read a tab as four spaces
state: open
kind: feature
---

# Read a tab as four spaces

A list item indented with a tab is read as a code block.

## Reproduction

1. Indent a list item with a tab.
```

```console
$ tramlines validate --schema issue.yaml tabs-as-spaces.md
tabs-as-spaces.md:11: error[TLMD_19]: heading `## Reproduction` is not declared (schema issue)
1 error, 0 warnings
[exit 1]
```

Add the outcome and the date, and the closed bug passes:

**`tab.md`**

```markdown
---
title: The parser rejects a tab
state: closed
kind: bug
closed-on: "2026-09-30"
---

# The parser rejects a tab

A list item indented with a tab is read as a code block.

## Reproduction

1. Indent a list item with a tab.
2. Run the check.

## Outcome

The parser now reads a tab as four spaces.
```

```console
$ tramlines validate --schema issue.yaml tab.md
0 errors, 0 warnings
```

6. Start a new document with `tramlines new`. The command prints the new document at the states that `--state` names. For each dimension that `--state` doesn't name, it takes the first state. The new document holds the parts that those states need and that the schema fixes, such as the heading `Outcome` of a closed issue, and each required key with no value. After it, the command names the complete example of those states, `issue.closed-feature.example.md`, which shows a whole closed feature. Write each part in your own words:

```console
$ tramlines new --schema issue.yaml --state state=closed --state kind=feature
---
title:
closed-on:
state: closed
kind: feature
---

## Outcome

Example: issue.closed-feature.example.md
```

## Troubleshooting

- `TL_62`: a lifecycle key is missing. Add the key. See [TL_62][sokf:errors-lifecycle#tl_62].
- `TL_108`: the value of a lifecycle key isn't one of its states. Set the key to one of the states that the message lists. See [TL_108][sokf:errors-lifecycle#tl_108].
- `TL_20`: a condition names a dimension or a state that the lifecycle doesn't declare. Fix the name. See [TL_20][sokf:errors-conditions#tl_20].
- `TL_111`: a rule declares a condition, and the schema has no lifecycle. Declare the lifecycle. See [TL_111][sokf:errors-conditions#tl_111].
- `TL_136`: a condition is an empty list, or a map lists no state for a dimension. Give the list a map, or the dimension a state. See [TL_136][sokf:errors-conditions#tl_136].
- `TL_95`: the lifecycle declares one dimension twice. Remove one. See [TL_95][sokf:errors-lifecycle#tl_95].
- `TL_112`: `frontmatter` declares the key of a lifecycle dimension. Remove it from `frontmatter`. See [TL_112][sokf:errors-lifecycle#tl_112].
- `TL_145`: a combination of states has no example. Write one beside the schema. See [TL_145][sokf:errors-example-files#tl_145].
- `TL_149`: the name of an example spells other states than its frontmatter. Rename the file, or correct its states. See [TL_149][sokf:errors-example-files#tl_149].

## See also

- [Schema keys: `lifecycle-dimension`][sokf:reference-schema-keys#lifecycle-dimension]
- [Write examples and guidance][sokf:how-to-write-examples-and-guidance]
- [Constrain frontmatter and ids][sokf:how-to-constrain-frontmatter], to put a state in the id of a document
- [Strict by default][sokf:explanation-strict-by-default]
- [Complete examples and the skeleton][sokf:explanation-scaffolds]
- [Apply a rule under several conditions][sokf:how-to-combine-conditions], to give `only` a list of maps and `optional` a condition
- [Section 6 of the core specification][sokf:tramlines:tramlines-spec#6-frontmatter-and-lifecycle]

<!-- sokf:links -->

[sokf:errors-conditions#tl_111]: /docs/reference/errors-conditions.md#tl_111
[sokf:errors-conditions#tl_136]: /docs/reference/errors-conditions.md#tl_136
[sokf:errors-conditions#tl_20]: /docs/reference/errors-conditions.md#tl_20
[sokf:errors-example-files#tl_145]: /docs/reference/errors-example-files.md#tl_145
[sokf:errors-example-files#tl_149]: /docs/reference/errors-example-files.md#tl_149
[sokf:errors-lifecycle#tl_108]: /docs/reference/errors-lifecycle.md#tl_108
[sokf:errors-lifecycle#tl_112]: /docs/reference/errors-lifecycle.md#tl_112
[sokf:errors-lifecycle#tl_62]: /docs/reference/errors-lifecycle.md#tl_62
[sokf:errors-lifecycle#tl_95]: /docs/reference/errors-lifecycle.md#tl_95
[sokf:explanation-scaffolds]: /docs/explanation/examples.md
[sokf:explanation-strict-by-default]: /docs/explanation/strict-by-default.md
[sokf:how-to-combine-conditions]: /docs/how-to/combine-conditions.md
[sokf:how-to-constrain-frontmatter]: /docs/how-to/constrain-frontmatter.md
[sokf:how-to-write-examples-and-guidance]: /docs/how-to/write-examples-and-guidance.md
[sokf:reference-schema-keys#lifecycle-dimension]: /docs/reference/schema-keys.md#lifecycle-dimension
[sokf:tramlines:tramlines-spec#6-frontmatter-and-lifecycle]: /knowledge/spec/tramlines-spec.md#6-frontmatter-and-lifecycle
[sokf:tutorial-first-schema]: /docs/tutorials/first-schema.md
