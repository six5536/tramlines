---
type: ErrorReference
id: errors-lifecycle
title: "Errors: lifecycle"
description: The errors that tramlines reports for the lifecycle of a schema and for the lifecycle keys of a document, and how to fix each one.
order: 13
---

# Errors: lifecycle

These errors come from the lifecycle of a schema and from the lifecycle keys of a document. Section 6 of the core specification defines them. [Errors: ids][sokf:errors-lifecycle-and-ids] lists the error for an `id` that holds a state other than the document's.

## TL_95

The lifecycle declares one dimension twice ([TL_95][sokf:tramlines:tramlines-spec#tl_95]).

### Message

```text
<file>:<line>: error[TL_95]: dimension `<key>` is declared twice
```

### Cause

Each dimension under `lifecycle` declares one frontmatter key, and its `states` list the values that the key can take. Two dimensions with the same key would give that key two lists of states.

### Fix

Change the schema. Merge the two dimensions into one, or give one of them another key.

### Example

This lifecycle declares `status` twice:

**`memo.yaml`**

```yaml
line-limit: 0
lifecycle:
  - { key: status, states: [draft, done] }
  - { key: status, states: [open, closed] }
sections:
  - heading: Memo
    level: 1
    blocks: []
```

**`memo.md`**

```markdown
---
status: draft
---

# Memo
```

```console
$ tramlines validate --schema memo.yaml memo.md
memo.yaml:4: error[TL_95]: dimension `status` is declared twice
1 error, 0 warnings
[exit 1]
```

Keep one dimension:

**`memo.yaml`**

```yaml
line-limit: 0
lifecycle:
  - { key: status, states: [draft, done] }
sections:
  - heading: Memo
    level: 1
    blocks: []
```

**`memo.draft.example.md`**

```markdown
---
status: draft
---

# Memo
```

**`memo.done.example.md`**

```markdown
---
status: done
---

# Memo
```

```console
$ tramlines validate --schema memo.yaml memo.md
0 errors, 0 warnings
```

## TL_112

The `frontmatter` of the schema declares the key of a lifecycle dimension ([TL_112][sokf:tramlines:tramlines-spec#tl_112]).

### Message

```text
<file>:<line>: error[TL_112]: `<key>` is a lifecycle dimension and a key under `frontmatter`
```

### Cause

A dimension under `lifecycle` declares its frontmatter key, and its `states` list the values that the key can take. Because the lifecycle declares the key, `frontmatter` can't declare it again.

### Fix

Change the schema. Remove the key of the dimension from `frontmatter`.

### Example

This schema declares `status` both as a lifecycle dimension and under `frontmatter`:

**`memo.yaml`**

```yaml
line-limit: 0
lifecycle:
  - key: status
    states: [draft, done]
frontmatter:
  status:
    enum: [draft, done]
sections:
  - heading: Memo
    level: 1
    blocks: []
```

**`memo.md`**

```markdown
---
status: draft
---

# Memo
```

```console
$ tramlines validate --schema memo.yaml memo.md
memo.yaml:6: error[TL_112]: `status` is a lifecycle dimension and a key under `frontmatter`
1 error, 0 warnings
[exit 1]
```

Remove `status` from `frontmatter`:

**`memo.yaml`**

```yaml
line-limit: 0
lifecycle:
  - key: status
    states: [draft, done]
sections:
  - heading: Memo
    level: 1
    blocks: []
```

```console
$ tramlines validate --schema memo.yaml memo.md
0 errors, 0 warnings
```

## TL_62

The key of a lifecycle dimension is missing from the frontmatter ([TL_62][sokf:tramlines:tramlines-spec#tl_62]).

### Message

```text
<file>:<line>: error[TL_62]: lifecycle key `<key>` is missing (schema <id>)
```

### Cause

The schema declares a `lifecycle`, and each of its dimensions declares a key that the frontmatter of every document must contain. The document leaves the key out.

### Fix

Add the key to the frontmatter of the document, set to one of the states of the dimension.

### Example

This schema declares a lifecycle with the key `status`:

**`task.yaml`**

```yaml
line-limit: 0
lifecycle:
  - { key: status, states: [open, closed] }
sections:
  - heading: Task
    level: 1
    blocks: []
```

**`task.open.example.md`**

```markdown
---
status: open
---

# Task
```

**`task.closed.example.md`**

```markdown
---
status: closed
---

# Task
```

This document leaves out `status`:

**`task.md`**

```markdown
# Task
```

```console
$ tramlines validate --schema task.yaml task.md
task.md:1: error[TL_62]: lifecycle key `status` is missing (schema task)
1 error, 0 warnings
[exit 1]
```

Add the key with a state:

**`task.md`**

```markdown
---
status: open
---

# Task
```

```console
$ tramlines validate --schema task.yaml task.md
0 errors, 0 warnings
```

## TL_108

The value of the key of a lifecycle dimension isn't one of the states of the dimension ([TL_108][sokf:tramlines:tramlines-spec#tl_108]).

### Message

```text
<file>:<line>: error[TL_108]: `<key>` must be one of <states>; `<value>` is not (schema <id>)
<file>:<line>: error[TL_108]: `<key>` must be one of <states>; a list is not (schema <id>)
<file>:<line>: error[TL_108]: `<key>` must be one of <states>; a map is not (schema <id>)
<file>:<line>: error[TL_108]: `<key>` must be one of <states>; an empty value is not (schema <id>)
```

### Cause

The schema declares a `lifecycle`, and the dimension lists its `states`. The document sets the key of the dimension to a value that isn't in that list. The command compares the text exactly, so `Open` isn't `open`. A list, a map, or an empty value is no state, and the message names what the key holds, because it has no text to quote.

### Fix

In the frontmatter of the document, set the key to one of the states that the message lists. If documents need another state, add it to `states` in the schema.

### Example

This schema declares a lifecycle with the key `status`:

**`task.yaml`**

```yaml
line-limit: 0
lifecycle:
  - { key: status, states: [open, closed] }
sections:
  - heading: Task
    level: 1
    blocks: []
```

This document sets `status` to a value that isn't a state:

**`task.md`**

```markdown
---
status: done
---

# Task
```

```console
$ tramlines validate --schema task.yaml task.md
task.md:2: error[TL_108]: `status` must be one of `open`, `closed`; `done` is not (schema task)
1 error, 0 warnings
[exit 1]
```

Use one of the states:

**`task.md`**

```markdown
---
status: closed
---

# Task
```

```console
$ tramlines validate --schema task.yaml task.md
0 errors, 0 warnings
```

<!-- sokf:links -->

[sokf:errors-lifecycle-and-ids]: /docs/reference/errors-lifecycle-and-ids.md
[sokf:tramlines:tramlines-spec#tl_108]: /knowledge/spec/tramlines-spec.md#tl_108
[sokf:tramlines:tramlines-spec#tl_112]: /knowledge/spec/tramlines-spec.md#tl_112
[sokf:tramlines:tramlines-spec#tl_62]: /knowledge/spec/tramlines-spec.md#tl_62
[sokf:tramlines:tramlines-spec#tl_95]: /knowledge/spec/tramlines-spec.md#tl_95
