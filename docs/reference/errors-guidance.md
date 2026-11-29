---
type: ErrorReference
id: errors-guidance
title: "Errors: guidance"
description: The errors that tramlines reports for the guidance beside a schema, whose headings name the sections of the schema, each once, in order and at its level.
order: 24
---

# Errors: guidance

These errors come from the guidance of a schema: the Markdown file beside the schema, `<stem>.guidance.md`, that holds the schema's advice to the writer of a document. The text before its first heading is about the type as a whole, and each heading after it names one section of the schema, in the schema's order and at the section's level. Section 4 of the Markdown specification defines them. [Write examples and guidance][sokf:how-to-write-examples-and-guidance] shows how to write the guidance.

## TLMD_316

A section of the schema has no heading in the guidance ([TLMD_316][sokf:tramlines:tramlines-md-spec#tlmd_316]).

### Message

```text
<file>:<line>: error[TLMD_316]: no heading names the section `<heading>`
```

### Cause

The guidance has a heading for each section of the schema, whatever its states, even where there is nothing to add, so that a writer sees the whole type in one document. The error stands where the heading belongs: at the heading of the next section that has one, or on the last line of the guidance. It names the section as the schema writes its heading, with its level.

### Fix

Add a heading for the section, in the schema's order, and write the advice on the section under it.

### Example

Each example on this page checks the guidance of this schema of recipes, which has a complete example beside it:

**`recipe.yaml`**

```yaml
line-limit: 0
frontmatter:
  title: {}
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
  - heading: Ingredients
    level: 2
    blocks:
      - kind: bullet-list
  - heading: Method
    level: 2
    blocks:
      - kind: numbered-list
```

**`recipe.example.md`**

```markdown
---
title: Lemon curd
---

# Lemon curd

A sharp spread for toast and tarts.

## Ingredients

- 3 lemons
- 100 g butter

## Method

1. Zest and juice the lemons.
2. Whisk in the eggs over a low heat.
```

This guidance has no heading for the method:

**`recipe.guidance.md`**

```markdown
A recipe tells a cook how to make one dish.

# ${title}

Say what the dish is, and when to serve it.

## Ingredients

List each ingredient with its amount, in the order of use.
```

```console
$ tramlines validate --schema recipe.yaml
recipe.guidance.md:9: error[TLMD_316]: no heading names the section `## Method`
1 error, 0 warnings
[exit 1]
```

Add the heading:

**`recipe.guidance.md`**

```markdown
A recipe tells a cook how to make one dish.

# ${title}

Say what the dish is, and when to serve it.

## Ingredients

List each ingredient with its amount, in the order of use.

## Method

Number the steps, and give each step one action.
```

```console
$ tramlines validate --schema recipe.yaml
0 errors, 0 warnings
```

## TLMD_317

A heading of the guidance names no section of the schema, or names a section that an earlier heading already names ([TLMD_317][sokf:tramlines:tramlines-md-spec#tlmd_317]).

### Message

```text
<file>:<line>: error[TLMD_317]: heading `<heading>` names no section of the schema
<file>:<line>: error[TLMD_317]: heading `<heading>` names the section of the heading on line <line>
```

### Cause

Every heading of the guidance names a section, so that advice left behind when a section is renamed or removed fails the check, rather than passing as a topic of its own. A heading names a section as the schema writes its heading: its text, its template, its pattern between slashes, or `${title}` for a heading that the frontmatter key `title` gives. Where the whole heading names no section, the command tries it again without a last part in parentheses, so `## Method (for a large batch)` names the section `Method`. A second heading of one section has no section of its own.

### Fix

Rename the heading for the section that it describes. Move notes on the frontmatter or on the type as a whole before the first heading, and merge the advice under a second heading of a section into the first.

### Example

This guidance has a heading for serving, which the schema has no section for:

**`recipe.guidance.md`**

```markdown
A recipe tells a cook how to make one dish.

# ${title}

Say what the dish is.

## Serving

Say when to serve it.

## Ingredients

List each ingredient with its amount, in the order of use.

## Method

Number the steps, and give each step one action.
```

```console
$ tramlines validate --schema recipe.yaml
recipe.guidance.md:7: error[TLMD_317]: heading `## Serving` names no section of the schema
1 error, 0 warnings
[exit 1]
```

Move the advice under the heading of the section that it belongs to:

**`recipe.guidance.md`**

```markdown
A recipe tells a cook how to make one dish.

# ${title}

Say what the dish is, and when to serve it.

## Ingredients

List each ingredient with its amount, in the order of use.

## Method

Number the steps, and give each step one action.
```

```console
$ tramlines validate --schema recipe.yaml
0 errors, 0 warnings
```

## TLMD_318

A heading of the guidance comes after the heading of a section that the schema lists after its own ([TLMD_318][sokf:tramlines:tramlines-md-spec#tlmd_318]).

### Message

```text
<file>:<line>: error[TLMD_318]: heading `<heading>` belongs before the section `<heading>`, whose heading is on line <line>
```

### Cause

The headings of the guidance come in the order of the sections in the schema, so that the guidance reads in the order of the document that it guides. The message names the first section, among those whose headings come before this one, that the schema lists after the section of this heading.

### Fix

Move the heading, with the advice under it, before the heading that the message names.

### Example

This guidance gives the method before the ingredients:

**`recipe.guidance.md`**

```markdown
A recipe tells a cook how to make one dish.

# ${title}

Say what the dish is, and when to serve it.

## Method

Number the steps, and give each step one action.

## Ingredients

List each ingredient with its amount, in the order of use.
```

```console
$ tramlines validate --schema recipe.yaml
recipe.guidance.md:11: error[TLMD_318]: heading `## Ingredients` belongs before the section `## Method`, whose heading is on line 7
1 error, 0 warnings
[exit 1]
```

Move the ingredients before the method, as the schema lists them.

## TLMD_319

A heading of the guidance has another level than its section ([TLMD_319][sokf:tramlines:tramlines-md-spec#tlmd_319]).

### Message

```text
<file>:<line>: error[TLMD_319]: heading `<heading>` is level <level>, and the section `<name>` is level <level>
```

### Cause

Each heading of the guidance has the level of its section, so that the guidance has the outline of the documents that it guides.

### Fix

Give the heading the level that the message names for the section.

### Example

This guidance writes the method as a part of the ingredients:

**`recipe.guidance.md`**

```markdown
A recipe tells a cook how to make one dish.

# ${title}

Say what the dish is, and when to serve it.

## Ingredients

List each ingredient with its amount, in the order of use.

### Method

Number the steps, and give each step one action.
```

```console
$ tramlines validate --schema recipe.yaml
recipe.guidance.md:11: error[TLMD_319]: heading `### Method` is level 3, and the section `Method` is level 2
1 error, 0 warnings
[exit 1]
```

Write the heading at level 2, as `## Method`.

<!-- sokf:links -->

[sokf:how-to-write-examples-and-guidance]: /docs/how-to/write-examples-and-guidance.md
[sokf:tramlines:tramlines-md-spec#tlmd_316]: /knowledge/spec/tramlines-md-spec.md#tlmd_316
[sokf:tramlines:tramlines-md-spec#tlmd_317]: /knowledge/spec/tramlines-md-spec.md#tlmd_317
[sokf:tramlines:tramlines-md-spec#tlmd_318]: /knowledge/spec/tramlines-md-spec.md#tlmd_318
[sokf:tramlines:tramlines-md-spec#tlmd_319]: /knowledge/spec/tramlines-md-spec.md#tlmd_319
