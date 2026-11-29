---
type: ErrorReference
id: errors-limits
title: "Errors: limits"
description: "The errors that tramlines reports for the form of a limit in a schema, and for a `min` above the count of its `max`, and how to fix each one."
order: 13
---

# Errors: limits

These errors come from the form of a `max` in a schema, and from a `min` above its count, which section 3 of the core specification defines. [Blocks][sokf:errors-blocks], [Units][sokf:errors-units], and [Frontmatter][sokf:errors-frontmatter] list the errors of a document that holds more than a hard limit allows.

## TL_137

A `max` is a number, where tramlines reads a map of a limit and its `when-at-limit` text ([TL_137][sokf:tramlines:tramlines-spec#tl_137]).

### Message

```text
<file>:<line>: error[TL_137]: `max` is a map of a limit and its `when-at-limit` text, not a number: write `max: { hard: <n>, when-at-limit: "…" }` to keep the check, or `soft` for a limit that is never checked
```

### Cause

Every `max`, of a block, of a rule under `rules` or `lines`, and of a frontmatter list, is a map. It holds one of `soft` and `hard`, with the count, and `when-at-limit`, the text that tells the writer what to do with the content that doesn't fit within the limit. A bare number tells the writer how many units fit, but not where the rest goes, so the writer squeezes the content into the count.

### Fix

Replace the number with the map that the message shows. Write `hard` where the structure needs the count, such as one list in a section, and the engine checks it. Write `soft` for the usual length, which the engine never checks. In `when-at-limit`, tell the writer, in the language of the schema, what to do with more.

### Example

This schema limits the summary with a bare number:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Note
    level: 1
    blocks:
      - kind: prose
        max: 1
```

**`note.md`**

```markdown
# Note

The kettle needs descaling.
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:7: error[TL_137]: `max` is a map of a limit and its `when-at-limit` text, not a number: write `max: { hard: 1, when-at-limit: "…" }` to keep the check, or `soft` for a limit that is never checked
1 error, 0 warnings
[exit 1]
```

Write the usual length as a soft limit, with the text for the writer:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Note
    level: 1
    blocks:
      - kind: prose
        max:
          soft: 1
          when-at-limit: "Put the details in the list that follows."
```

**`note.example.md`**

```markdown
# Note

The kettle needs descaling.
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TL_138

The `when-at-limit` of a `max` is empty ([TL_138][sokf:tramlines:tramlines-spec#tl_138]).

### Message

```text
<file>:<line>: error[TL_138]: `when-at-limit` of `max` is empty
```

### Cause

An error on a hard limit quotes `when-at-limit` after its own words. An empty text tells the writer nothing about the content that doesn't fit within the limit.

### Fix

Write the text that tells the writer what to do with more, such as where the rest of the content goes.

### Example

This schema gives its limit an empty text:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Note
    level: 1
    blocks:
      - kind: bullet-list
        max:
          hard: 3
          when-at-limit: ""
```

**`note.md`**

```markdown
# Note

- Descale the kettle.
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:9: error[TL_138]: `when-at-limit` of `max` is empty
1 error, 0 warnings
[exit 1]
```

Write the text:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Note
    level: 1
    blocks:
      - kind: bullet-list
        max:
          hard: 3
          when-at-limit: "Put further tasks in the next note."
```

**`note.example.md`**

```markdown
# Note

- Descale the kettle.
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TL_98

A rule or a frontmatter key declares a `min` greater than the count of its `max` ([TL_98][sokf:tramlines:tramlines-spec#tl_98]).

### Message

```text
<file>:<line>: error[TL_98]: `min` <min> is above `max` <max>
```

### Cause

`min` and `max` bound how many units a block or a rule takes or counts, or how many elements a frontmatter list contains. When `min` is larger than the count of a hard `max`, no count meets both bounds, and no document can then satisfy the rule. When `min` is larger than the count of a soft `max`, every writer is told to stop short of the minimum.

### Fix

Change the schema. Swap the two numbers, or correct the one that's wrong.

### Example

This rule requires at least two items and allows at most one:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Note
    level: 1
    blocks:
      - kind: bullet-list
        rules:
          - template: "${:slug}"
            min: 2
            rule-id: grocery
            max:
              hard: 1
              when-at-limit: "Put further items in a second note."
```

**`note.md`**

```markdown
# Note

- milk
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:8: error[TL_98]: `min` 2 is above `max` 1
1 error, 0 warnings
[exit 1]
```

Set `min` to a value no higher than the count of `max`:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Note
    level: 1
    blocks:
      - kind: bullet-list
        rules:
          - template: "${:slug}"
            min: 1
            rule-id: grocery
            max:
              hard: 2
              when-at-limit: "Put further items in a second note."
```

**`note.example.md`**

```markdown
# Note

- milk
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

<!-- sokf:links -->

[sokf:errors-blocks]: /docs/reference/errors-blocks.md
[sokf:errors-frontmatter]: /docs/reference/errors-frontmatter.md
[sokf:errors-units]: /docs/reference/errors-units.md
[sokf:tramlines:tramlines-spec#tl_137]: /knowledge/spec/tramlines-spec.md#tl_137
[sokf:tramlines:tramlines-spec#tl_138]: /knowledge/spec/tramlines-spec.md#tl_138
[sokf:tramlines:tramlines-spec#tl_98]: /knowledge/spec/tramlines-spec.md#tl_98
