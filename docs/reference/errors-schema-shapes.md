---
type: ErrorReference
id: errors-schema-shapes
title: "Errors: shapes and templates"
description: The errors that tramlines reports for the shapes of the rules of a schema and for the holes of its templates, and the warning on a pattern that names a spelling of markup that the engine never reads.
order: 11
---

# Errors: shapes and templates

These errors come from the shapes of the rules of a schema: the one shape that each rule declares, the holes of a template, and a heading written as a string that holds a hole. Section 4 of the core specification defines these errors, and the markdown specification defines the error on a heading, in its section 4, and the warning on a pattern that names a spelling of markup that the engine never reads, in its section 8. For a template or a pattern of a format, a message starts with ``format `<format>`: ``, and for a variant, with ``format `<format>`: variant `<variant>`: ``.

## TL_22

A rule of the schema declares more than one shape, or a format declares a shape beside `variants` ([TL_22][sokf:tramlines:tramlines-spec#tl_22]).

### Message

```text
<file>:<line>: error[TL_22]: `<shape>` and `<shape>` beside each other: a rule has one shape
<file>:<line>: error[TL_22]: a shape beside `format`: a rule has one shape, its own or the format's
<file>:<line>: error[TL_22]: `<rule map>` needs exactly one of <keys>
```

### Cause

A shape is `text`, `template`, or `pattern`, and a rule that binds a `format` takes the shape of the format. A rule has more than one shape when it declares two shapes, or a shape beside a `format`. A frontmatter constraint has more than one shape when it declares two shapes. Its `format`, such as `url`, checks the value beside a shape and isn't a shape of its own. The last message reports a format, a variant, or a heading with two shapes, or a format that declares a shape beside `variants`. A format, a variant, or a heading with no shape causes a separate error, [TL_105](#tl_105).

### Fix

Change the schema. Keep one shape on the rule and remove the others. To bind a format, remove the rule's own shape. A format declares either one shape or `variants`.

### Example

This frontmatter constraint declares both a `template` and a `pattern`:

**`note.yaml`**

```yaml
line-limit: 0
frontmatter:
  title:
    template: "${}"
    pattern: ".+"
sections:
  - heading: Note
    level: 1
    blocks: []
```

**`note.md`**

```markdown
---
title: Groceries
---

# Note
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:4: error[TL_22]: `template` and `pattern` beside each other: a rule has one shape
1 error, 0 warnings
[exit 1]
```

Keep the `pattern`:

**`note.yaml`**

```yaml
line-limit: 0
frontmatter:
  title:
    pattern: ".+"
sections:
  - heading: Note
    level: 1
    blocks: []
```

**`note.example.md`**

```markdown
---
title: Groceries
---

# Note
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TL_105

A format declares no shape and no `variants`, or a variant or a heading rule declares no shape ([TL_105][sokf:tramlines:tramlines-spec#tl_105]).

### Message

```text
<file>:<line>: error[TL_105]: `<rule map>` needs exactly one of <keys>
```

### Cause

A format names the shape of one line. It must declare a `text`, a `template`, or a `pattern`, or else `variants`, each with a shape of its own. A variant, and a heading written as a map, must declare a shape too. The map in the schema declares none of them.

### Fix

Change the schema. Add the shape that the line must have: `text` for fixed text, `template` for text with holes, or `pattern` for a regular expression. A format can declare `variants` instead.

### Example

This format has an example and no shape:

**`note.yaml`**

```yaml
line-limit: 0
formats:
  day:
    example: Monday
sections:
  - heading: Note
    level: 1
    blocks: []
```

**`note.md`**

```markdown
# Note
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:4: error[TL_105]: `format` needs exactly one of `text`, `template`, `pattern`, `variants`
1 error, 0 warnings
[exit 1]
```

Add a pattern:

**`note.yaml`**

```yaml
line-limit: 0
formats:
  day:
    pattern: "^[A-Z][a-z]+day$"
    example: Monday
sections:
  - heading: Note
    level: 1
    blocks: []
```

**`note.example.md`**

```markdown
# Note
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TL_25

A template of the schema contains no hole ([TL_25][sokf:tramlines:tramlines-spec#tl_25]).

### Message

```text
<file>:<line>: error[TL_25]: template `<template>` has no hole; write it as `text`
```

### Cause

A template is text with holes, written `${name:type}`, at the places where the text varies. A template with no hole is fixed text, and fixed text belongs in `text`. The sequence `$${` writes a literal `${`, so a template that contains only `$${` has no hole.

### Fix

Change the schema. Write the fixed text as `text`, or add a hole where the text varies.

### Example

This heading template contains fixed text only:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: { template: Note }
    level: 1
    blocks: []
```

**`note.md`**

```markdown
# Note
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:3: error[TL_25]: template `Note` has no hole; write it as `text`
1 error, 0 warnings
[exit 1]
```

Write the heading as text:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Note
    level: 1
    blocks: []
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TLMD_321

The heading of a section is a string that holds a hole ([TLMD_321][sokf:tramlines:tramlines-md-spec#tlmd_321]).

### Message

```text
<file>:<line>: error[TLMD_321]: heading `<heading>` holds a hole: write `heading: { template: … }`
```

### Cause

A heading written as a string is fixed text, which a heading of the document must equal. A hole, written `${name:type}`, belongs to a template, so a string that holds one is a template written in the wrong place: as text, it would match only a heading that holds the hole itself.

### Fix

Change the schema. Write the heading as a `heading` rule with a `template`, such as `heading: { template: "Step ${:int}" }`.

### Example

This heading of a step is written as a string:

**`steps.yaml`**

```yaml
line-limit: 0
sections:
  - heading: "Step ${:int}"
    level: 1
    repeat: true
    blocks: []
```

**`steps.example.md`**

```markdown
# Step 1

# Step 2
```

```console
$ tramlines validate --schema steps.yaml
steps.yaml:3: error[TLMD_321]: heading `Step ${:int}` holds a hole: write `heading: { template: … }`
1 error, 0 warnings
[exit 1]
```

Write the heading as a template:

**`steps.yaml`**

```yaml
line-limit: 0
sections:
  - heading: { template: "Step ${:int}" }
    level: 1
    repeat: true
    blocks: []
```

```console
$ tramlines validate --schema steps.yaml
0 errors, 0 warnings
```

## TL_119

A template of the schema uses one hole name twice ([TL_119][sokf:tramlines:tramlines-spec#tl_119]).

### Message

```text
<file>:<line>: error[TL_119]: template `<template>` names the hole `<name>` twice
```

### Cause

Each named hole of a template captures its own part of the text, and a `key` can name that part. Each name must therefore be unique within the template. A hole with no name, `${}` or `${:type}`, captures nothing and can appear any number of times.

### Fix

Change the schema. Rename one of the holes, or remove the name from a hole that nothing refers to.

### Example

This template names the hole `w` twice:

**`note.yaml`**

```yaml
line-limit: 0
frontmatter:
  title:
    template: "${w:word} ${w:word}"
sections:
  - heading: Note
    level: 1
    blocks: []
```

**`note.md`**

```markdown
---
title: Weekly groceries
---

# Note
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:4: error[TL_119]: template `${w:word} ${w:word}` names the hole `w` twice
1 error, 0 warnings
[exit 1]
```

Give each hole its own name:

**`note.yaml`**

```yaml
line-limit: 0
frontmatter:
  title:
    template: "${first:word} ${rest:word}"
sections:
  - heading: Note
    level: 1
    blocks: []
```

**`note.example.md`**

```markdown
---
title: Weekly groceries
---

# Note
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TL_120

A hole of a template names a type that isn't available to the schema ([TL_120][sokf:tramlines:tramlines-spec#tl_120]).

### Message

```text
<file>:<line>: error[TL_120]: template `<template>`: no type `<type>`
```

### Cause

Each hole matches the regular expression of its type: a built-in type such as `slug` or `int`, or a type under `types` in the schema or in the `--formats` file. The type that the hole names is none of these. A misspelt type name often causes this error.

### Fix

Change the schema. Correct the name of the type, use a built-in type, or declare the type under `types`.

### Example

This template uses a type `name` that the schema doesn't declare:

**`note.yaml`**

```yaml
line-limit: 0
frontmatter:
  title:
    template: "${:name}"
sections:
  - heading: Note
    level: 1
    blocks: []
```

**`note.md`**

```markdown
---
title: Groceries
---

# Note
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:4: error[TL_120]: template `${:name}`: no type `name`
1 error, 0 warnings
[exit 1]
```

Declare the type:

**`note.yaml`**

```yaml
line-limit: 0
types:
  name: "[A-Z][a-z]+"
frontmatter:
  title:
    template: "${:name}"
sections:
  - heading: Note
    level: 1
    blocks: []
```

**`note.example.md`**

```markdown
---
title: Groceries
---

# Note
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TL_121

A hole of a template isn't closed, or its name isn't valid ([TL_121][sokf:tramlines:tramlines-spec#tl_121]).

### Message

```text
<file>:<line>: error[TL_121]: template `<template>` has an unclosed `${`
<file>:<line>: error[TL_121]: template `<template>`: hole name `<name>` must be letters, digits and `_`, not starting with a digit
```

### Cause

A hole opens with `${` and closes with `}`. Its name, the part before the `:`, contains only letters, digits, and `_`, and doesn't start with a digit. To write `${` as text in a template, write `$${`.

### Fix

Change the schema. Close the hole, or rename it with letters, digits, and `_`.

### Example

This hole name contains a hyphen:

**`note.yaml`**

```yaml
line-limit: 0
frontmatter:
  title:
    template: "${first-word} ${}"
sections:
  - heading: Note
    level: 1
    blocks: []
```

**`note.md`**

```markdown
---
title: Weekly groceries
---

# Note
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:4: error[TL_121]: template `${first-word} ${}`: hole name `first-word` must be letters, digits and `_`, not starting with a digit
1 error, 0 warnings
[exit 1]
```

Use an underscore:

**`note.yaml`**

```yaml
line-limit: 0
frontmatter:
  title:
    template: "${first_word} ${}"
sections:
  - heading: Note
    level: 1
    blocks: []
```

**`note.example.md`**

```markdown
---
title: Weekly groceries
---

# Note
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TLMD_264

A pattern of the schema names a spelling of markup that the engine never reads, so the pattern never matches that text ([TLMD_264][sokf:tramlines:tramlines-md-spec#tlmd_264]).

### Message

```text
<file>:<line>: warning[TLMD_264]: the pattern `<pattern>` names `<text>`, which reads `<reading>`; it never matches that text outside a code span (schema <id>, <place of the rule>)
```

### Cause

The warning is on the schema, at the line of the rule or the format that holds the pattern, or, for a ban, at the line of its own entry in `prohibited-patterns`. A format that patches a farther one can hold bans from the farther file, so its bans stand at the line of the format. The engine reads each paragraph, item, row, and heading in one fixed spelling of its markup: each emphasis as `_x_`, each strong emphasis as `**x**`, each code span in its shortest backticks, and each escape that changes nothing as the plain character. A `pattern`, a `select-pattern`, a ban, and a type read that spelling, so that a formatter's choice of spelling changes no finding. A run of literal text of the pattern reads otherwise, such as `\*Note\*`, which names `*Note*`, read as `_Note_`. The pattern never matches that text in any document, outside a code span, whose content reads as written. The lines of a fence read as written, so a rule of the lines of a fence draws no warning. A table row reads each cell alone, so a pattern of a rule of a row, and of a format that such a rule binds, reads each run as the cells read it.

### Fix

Change the schema. Write the run of the pattern in the fixed spelling, such as `_Note_` for `*Note*`, and `**Note**` for `__Note__`.

### Example

This schema matches a note by its emphasis, written with asterisks, and the run lists the warning with `--warnings`. No document passes the schema, so it has no example beside it either:

**`memo.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Notes
    level: 1
    blocks:
      - kind: bullet-list
        each:
          pattern: '^\*Note\*: '
```

**`memo.md`**

```markdown
# Notes

- _Note_: the end.
```

```console
$ tramlines validate --warnings --schema memo.yaml memo.md
memo.md:3: error[TL_74]: `_Note_: the end.` does not match `^\*Note\*: ` (schema memo, section "Notes" block 1)
memo.yaml:1: error[TL_145]: the schema has no example
memo.yaml:8: warning[TLMD_264]: the pattern `^\*Note\*: ` names `*Note*: `, which reads `_Note_: `; it never matches that text outside a code span (schema memo, section "Notes" block 1)
2 errors, 1 warning
[exit 1]
```

Write the emphasis in the fixed spelling:

**`memo.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Notes
    level: 1
    blocks:
      - kind: bullet-list
        each:
          pattern: "^_Note_: "
```

**`memo.example.md`**

```markdown
# Notes

- _Note_: the end.
```

```console
$ tramlines validate --warnings --schema memo.yaml memo.md
0 errors, 0 warnings
```

<!-- sokf:links -->

[sokf:tramlines:tramlines-md-spec#tlmd_264]: /knowledge/spec/tramlines-md-spec.md#tlmd_264
[sokf:tramlines:tramlines-md-spec#tlmd_321]: /knowledge/spec/tramlines-md-spec.md#tlmd_321
[sokf:tramlines:tramlines-spec#tl_105]: /knowledge/spec/tramlines-spec.md#tl_105
[sokf:tramlines:tramlines-spec#tl_119]: /knowledge/spec/tramlines-spec.md#tl_119
[sokf:tramlines:tramlines-spec#tl_120]: /knowledge/spec/tramlines-spec.md#tl_120
[sokf:tramlines:tramlines-spec#tl_121]: /knowledge/spec/tramlines-spec.md#tl_121
[sokf:tramlines:tramlines-spec#tl_22]: /knowledge/spec/tramlines-spec.md#tl_22
[sokf:tramlines:tramlines-spec#tl_25]: /knowledge/spec/tramlines-spec.md#tl_25
