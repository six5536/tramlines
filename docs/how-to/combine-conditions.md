---
type: HowTo
id: how-to-combine-conditions
title: Apply a rule under several conditions
description: Give `only` a list of maps, and `optional` a condition of its own, so that one rule covers every combination of states that needs its part.
order: 35
---

# Apply a rule under several conditions

When a part of a document belongs to more than one combination of states, give its `only` a list of maps instead of one map. When a part is required in some states and optional in others, give its `optional` a condition. At the end, one rule covers every combination of states that needs the part, and the check still requires it wherever it isn't optional.

In this guide, an issue is open or closed, and a bug or a feature. Every bug and every closed issue includes a review. A bug includes a workaround, which becomes optional once the bug is closed.

## Before you begin

- A schema with a lifecycle and rules gated by `only`, as in [Apply a rule in some states only][sokf:how-to-gate-rules-by-state].

## Steps

1. Give `only` a list of maps. The rule applies when the state of the document matches any map of the list, and each map matches as a single `only` does. To make a section or a block optional in some states and required in the others, give its `optional` a condition of the same form:

**`issue.yaml`**

```yaml
line-limit: 0
lifecycle:
  - { key: state, states: [open, closed] }
  - { key: kind, states: [bug, feature] }
frontmatter:
  title: {}
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
  - heading: Workaround
    level: 2
    only: { kind: bug }
    optional: { state: closed }
    blocks:
      - kind: prose
  - heading: Review
    level: 2
    only: [{ kind: bug }, { state: closed }]
    blocks:
      - kind: prose
```

2. Write an example of each combination of states beside the schema, so that a writer sees which parts each state needs:

**`issue.open-bug.example.md`**

```markdown
---
title: The parser rejects a tab
state: open
kind: bug
---

# The parser rejects a tab

A list item indented with a tab is read as a code block.

## Workaround

Indent the list item with spaces.

## Review

The tab is the only character that the parser reads as an indent of its own.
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
---

# The parser rejects a tab

A list item indented with a tab is read as a code block.

## Review

The parser reads a tab as four spaces.
```

**`issue.closed-feature.example.md`**

```markdown
---
title: Read a tab as four spaces
state: closed
kind: feature
---

# Read a tab as four spaces

A tab before a list item counts as four spaces, as most editors show it.

## Review

The guide now says how the parser reads a tab.
```

3. Check an open bug, which needs both sections:

**`tab.md`**

```markdown
---
title: The parser rejects a tab
state: open
kind: bug
---

# The parser rejects a tab

A list item indented with a tab is read as a code block.
```

```console
$ tramlines validate --schema issue.yaml tab.md
tab.md: error[TLMD_18]: section `## Workaround` is missing (schema issue, section "Workaround")
tab.md: error[TLMD_18]: section `## Review` is missing (schema issue, section "Review")
2 errors, 0 warnings
[exit 1]
```

4. Close the bug, which then needs only the review:

**`tab.md`**

```markdown
---
title: The parser rejects a tab
state: closed
kind: bug
---

# The parser rejects a tab

A list item indented with a tab is read as a code block.

## Review

The parser reads a tab as four spaces.
```

```console
$ tramlines validate --schema issue.yaml tab.md
0 errors, 0 warnings
```

A new document that `tramlines new` starts at the states of a closed bug leaves the workaround out, because the section is optional there, and one at the states of an open bug holds its heading, because the section is required there.

## Troubleshooting

- `TL_136`: a condition is an empty list, or a map lists no state for a dimension. Give the list a map, or the dimension a state. See [TL_136][sokf:errors-conditions#tl_136].
- `TL_20`: a condition names a dimension or a state that the lifecycle doesn't declare. Fix the name. See [TL_20][sokf:errors-conditions#tl_20].
- `TL_145`: a combination of states has no example. Write one beside the schema. See [TL_145][sokf:errors-example-files#tl_145].

## See also

- [Apply a rule in some states only][sokf:how-to-gate-rules-by-state]
- [Errors: conditions][sokf:errors-conditions]
- [Section 3 of the core specification][sokf:tramlines:tramlines-spec#3-schemas]

<!-- sokf:links -->

[sokf:errors-conditions]: /docs/reference/errors-conditions.md
[sokf:errors-conditions#tl_136]: /docs/reference/errors-conditions.md#tl_136
[sokf:errors-conditions#tl_20]: /docs/reference/errors-conditions.md#tl_20
[sokf:errors-example-files#tl_145]: /docs/reference/errors-example-files.md#tl_145
[sokf:how-to-gate-rules-by-state]: /docs/how-to/gate-rules-by-state.md
[sokf:tramlines:tramlines-spec#3-schemas]: /knowledge/spec/tramlines-spec.md#3-schemas
