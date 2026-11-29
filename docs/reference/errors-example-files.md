---
type: ErrorReference
id: errors-example-files
title: "Errors: complete examples"
description: The errors that tramlines reports for the complete examples beside a schema, one for each combination of its states, and for the deprecated `examples` key.
order: 23
---

# Errors: complete examples

These errors come from the complete examples of a schema: the whole documents of its kind in the files beside it, one for each combination of its states. Sections 7 and 10 of the core specification define them. [Errors: examples][sokf:errors-examples] lists the errors for the example of each format, and for a document under the deprecated key `examples`.

## TL_145

No complete example beside the schema has the states of a combination of the lifecycle's states, or a schema with no lifecycle has no example at all ([TL_145][sokf:tramlines:tramlines-spec#tl_145]).

### Message

```text
<file>:<line>: error[TL_145]: no example has the states `<states>`
<file>:<line>: error[TL_145]: the schema has no example
```

### Cause

A schema needs a whole document of its kind for each combination of its states: one state of each dimension of its lifecycle. The command reads the examples of the schema `<stem>.yaml` from the files beside it, named `<stem>.example.md` for a schema with no lifecycle, and otherwise `<stem>.<states>.example.md`, where `<states>` joins the states of the example with hyphens in the order of the lifecycle, such as `issue.open-bug.example.md`. Each example covers the combination in its frontmatter. An example that lacks the key of a dimension, or holds a state that the dimension doesn't declare, covers none. The error is on the line of the lifecycle, or on the first line of a schema with no lifecycle, and names the combination as an `only` would.

### Fix

Write a document of the kind at those states, in a file beside the schema named for them. If the document already exists, check that its frontmatter holds those states.

### Example

This schema has two states, and only the open one has an example:

**`chores.yaml`**

```yaml
line-limit: 0
lifecycle:
  - { key: state, states: [open, done] }
sections:
  - heading: Chores
    level: 1
    blocks:
      - kind: bullet-list
```

**`chores.open.example.md`**

```markdown
---
state: open
---

# Chores

- Water the plants.
- Take out the bins.
```

```console
$ tramlines validate --schema chores.yaml
chores.yaml:2: error[TL_145]: no example has the states `state=done`
1 error, 0 warnings
[exit 1]
```

Add an example of the other state:

**`chores.done.example.md`**

```markdown
---
state: done
---

# Chores

- Clean the windows.
```

```console
$ tramlines validate --schema chores.yaml
0 errors, 0 warnings
```

## TL_146

Two complete examples beside the schema have the same states ([TL_146][sokf:tramlines:tramlines-spec#tl_146]).

### Message

```text
<file>:<line>: error[TL_146]: `<path>` is already the example of `<states>`
<file>:<line>: error[TL_146]: `<path>` is already the example of the schema
```

### Cause

A schema has one example for each combination of its states, so that a writer at those states has one document to follow. The frontmatter of the example that the message is on holds the same states as the example that it names. The command passes the engine first the examples whose names spell the states in their frontmatter, then the others, each in the order of their names, and reports the later of the two, at the key of the first dimension of the lifecycle, or on its first line for a schema with no lifecycle. The message names the other example as the report names it, and one of the two names usually spells other states than its frontmatter too ([TL_149](#tl_149)).

### Fix

Correct the states in the frontmatter of one of the examples, or remove the example that you don't need.

### Example

The example of the done chores was copied from the open one, and its frontmatter still says `open`:

**`chores.done.example.md`**

```markdown
---
state: open
---

# Chores

- Clean the windows.
```

```console
$ tramlines validate --schema chores.yaml
chores.done.example.md: error[TL_149]: the name spells `done`, and the frontmatter holds `open`
chores.done.example.md:2: error[TL_146]: `chores.open.example.md` is already the example of `state=open`
chores.yaml:2: error[TL_145]: no example has the states `state=done`
3 errors, 0 warnings
[exit 1]
```

Correct its state:

**`chores.done.example.md`**

```markdown
---
state: done
---

# Chores

- Clean the windows.
```

```console
$ tramlines validate --schema chores.yaml
0 errors, 0 warnings
```

## TL_147

The schema declares the key `examples`, which is deprecated ([TL_147][sokf:tramlines:tramlines-spec#tl_147]).

### Message

```text
<file>:<line>: warning[TL_147]: the key `examples` is deprecated
```

### Cause

The key `examples` held complete documents inside the schema, as YAML strings. A complete example now lives in a file of its own beside the schema, which an editor shows and checks as Markdown. The command still checks each entry of the key ([TL_69][sokf:errors-examples#tl_69]), but counts none of them as the example of a combination ([TL_145](#tl_145)). The warning is on the line of the key.

### Fix

Move each document of `examples` into a file of its own beside the schema, named for its states, and remove the key.

### Example

This schema keeps its example under `examples`, and the run lists the warning with `--warnings`:

**`errands.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Errands
    level: 1
    blocks:
      - kind: bullet-list
examples:
  - document: |
      # Errands

      - Post the parcel.
```

```console
$ tramlines validate --warnings --schema errands.yaml
errands.yaml:1: error[TL_145]: the schema has no example
errands.yaml:7: warning[TL_147]: the key `examples` is deprecated
1 error, 1 warning
[exit 1]
```

Move the document into a file of its own, and remove the key:

**`errands.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Errands
    level: 1
    blocks:
      - kind: bullet-list
```

**`errands.example.md`**

```markdown
# Errands

- Post the parcel.
```

```console
$ tramlines validate --warnings --schema errands.yaml
0 errors, 0 warnings
```

## TL_149

The name of a complete example spells other states than its frontmatter holds ([TL_149][sokf:tramlines:tramlines-spec#tl_149]).

### Message

```text
<file>: error[TL_149]: the name spells `<states>`, and the frontmatter holds `<states>`
<file>: error[TL_149]: the name spells no state, and the frontmatter holds `<states>`
<file>: error[TL_149]: the name spells `<states>`, and the schema has no lifecycle
```

### Cause

A reader picks an example by its name, so the name of each example spells its states: `<stem>.<states>.example.md`, where `<states>` joins the states in its frontmatter with hyphens, in the order of the lifecycle. A schema with no lifecycle has one example, `<stem>.example.md`. The command compares each name with the frontmatter of its file, where the frontmatter holds a state for each dimension. A frontmatter that lacks a state fails the schema on its own ([TL_62][sokf:tramlines:tramlines-spec#tl_62]).

### Fix

Rename the file for the states in its frontmatter, or correct the states.

### Example

This schema has two states, and the example of the booked trip is named for a state that the schema doesn't have:

**`trips.yaml`**

```yaml
line-limit: 0
lifecycle:
  - { key: state, states: [planned, booked] }
sections:
  - heading: Trip
    level: 1
    blocks:
      - kind: prose
```

**`trips.planned.example.md`**

```markdown
---
state: planned
---

# Trip

Two nights in York in March.
```

**`trips.booking.example.md`**

```markdown
---
state: booked
---

# Trip

A week in Lisbon, with the flights and the hotel paid for.
```

```console
$ tramlines validate --schema trips.yaml
trips.booking.example.md: error[TL_149]: the name spells `booking`, and the frontmatter holds `booked`
1 error, 0 warnings
[exit 1]
```

Rename the file for the state in its frontmatter, to `trips.booked.example.md`.

<!-- sokf:links -->

[sokf:errors-examples]: /docs/reference/errors-examples.md
[sokf:errors-examples#tl_69]: /docs/reference/errors-examples.md#tl_69
[sokf:tramlines:tramlines-spec#tl_145]: /knowledge/spec/tramlines-spec.md#tl_145
[sokf:tramlines:tramlines-spec#tl_146]: /knowledge/spec/tramlines-spec.md#tl_146
[sokf:tramlines:tramlines-spec#tl_147]: /knowledge/spec/tramlines-spec.md#tl_147
[sokf:tramlines:tramlines-spec#tl_149]: /knowledge/spec/tramlines-spec.md#tl_149
[sokf:tramlines:tramlines-spec#tl_62]: /knowledge/spec/tramlines-spec.md#tl_62
