---
type: ErrorReference
id: errors-missing-parts
title: "Errors: missing parts"
description: The errors that tramlines reports when a document leaves out a frontmatter key or a section that its schema requires, and how to fix each one.
order: 90
---

# Errors: missing parts

These errors come from a document that leaves out a part that its schema requires: a frontmatter key, which section 6 of the core specification defines, or a section, which section 4 of the markdown specification defines.

## TL_54

A frontmatter key that the schema requires is missing from the document ([TL_54][sokf:tramlines:tramlines-spec#tl_54]).

### Message

```text
<file>:<line>: error[TL_54]: frontmatter key `<key>` is missing (schema <id>, key `<key>`)
```

### Cause

The schema declares the key under `frontmatter` without `optional`, and the frontmatter of the document doesn't set it.

### Fix

Add the key to the frontmatter of the document, or set `optional: true` on the key in the schema, where a document can do without it.

### Example

Each example on this page checks a book review against this schema, which requires a rating in the frontmatter and a section headed `Verdict`:

**`review.yaml`**

```yaml
line-limit: 0
frontmatter:
  title: {}
  rating:
    enum: ["1", "2", "3", "4", "5"]
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
  - heading: Verdict
    level: 2
    blocks:
      - kind: prose
```

**`review.example.md`**

```markdown
---
title: Middlemarch
rating: "5"
---

# Middlemarch

A town in the Midlands, seen through a dozen lives.

## Verdict

Long, and worth every page.
```

This review has no rating:

**`orlando.md`**

```markdown
---
title: Orlando
---

# Orlando

A poet who lives for four centuries.

## Verdict

A joy from start to finish.
```

```console
$ tramlines validate --schema review.yaml orlando.md
orlando.md:2: error[TL_54]: frontmatter key `rating` is missing (schema review, key `rating`)
1 error, 0 warnings
[exit 1]
```

With the rating in its frontmatter, the review passes:

**`orlando.md`**

```markdown
---
title: Orlando
rating: "4"
---

# Orlando

A poet who lives for four centuries.

## Verdict

A joy from start to finish.
```

```console
$ tramlines validate --schema review.yaml orlando.md
0 errors, 0 warnings
```

## TLMD_18

A section that the schema requires at the states of the document is missing from it ([TLMD_18][sokf:tramlines:tramlines-md-spec#tlmd_18]).

### Message

```text
<file>: error[TLMD_18]: section `<heading>` is missing (schema <id>, section "<name>")
```

### Cause

The schema declares the section without `optional`, or with an `optional` condition that the states of the document don't meet, and the document has no heading that the section takes. A heading with another text or at another level doesn't count, because the section takes only the heading that it declares.

### Fix

Add the heading of the section, at its level and in the order of the schema, with the blocks that the section requires. Where a document can do without the section, set `optional` on it in the schema.

### Example

This review, checked against the schema of the first example, ends before its verdict:

**`orlando.md`**

```markdown
---
title: Orlando
rating: "4"
---

# Orlando

A poet who lives for four centuries.
```

```console
$ tramlines validate --schema review.yaml orlando.md
orlando.md: error[TLMD_18]: section `## Verdict` is missing (schema review, section "Verdict")
1 error, 0 warnings
[exit 1]
```

With the section back, the review passes:

**`orlando.md`**

```markdown
---
title: Orlando
rating: "4"
---

# Orlando

A poet who lives for four centuries.

## Verdict

A joy from start to finish.
```

```console
$ tramlines validate --schema review.yaml orlando.md
0 errors, 0 warnings
```

<!-- sokf:links -->

[sokf:tramlines:tramlines-md-spec#tlmd_18]: /knowledge/spec/tramlines-md-spec.md#tlmd_18
[sokf:tramlines:tramlines-spec#tl_54]: /knowledge/spec/tramlines-spec.md#tl_54
