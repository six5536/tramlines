---
type: ErrorReference
id: errors-scaffolds
title: "Errors: texts that no unit holds"
description: The errors that tramlines reports for a text that a rule fixes, or a title or an id that a new document takes, where no paragraph or item can hold it or the unit bound to it refuses it.
order: 71
---

# Errors: texts that no unit holds

These errors come from a text that a paragraph or an item must read as, and that it can't hold: the `text` that a rule fixes, or the value of a frontmatter key that a rule binds when `tramlines new` writes it into a new document, where no paragraph or item can hold it, or where the unit bound to it refuses it. Section 10 of the Markdown specification defines these errors.

## TLMD_277

A paragraph or an item must read as a text that no paragraph or item can hold ([TLMD_277][sokf:tramlines:tramlines-md-spec#tlmd_277]).

### Message

```text
<file>:<line>: error[TLMD_277]: the `text` of a unit rule holds `<text>`, which no <unit> can hold: it starts <block>
<file>:<line>: error[TLMD_277]: the `text` of a unit rule is empty, which no <unit> can hold
<file>:<line>: error[TLMD_277]: the `const` of the frontmatter `<key>` holds `<value>`, which no <unit> can hold: it starts <block>
error: the new document fails the schema at line <line> of the schema: [TLMD_277] the value that the skeleton writes for the frontmatter `<key>` holds `<value>`, which no <unit> can hold: it starts <block>
```

### Cause

A paragraph or an item whose rule declares `text` must read as that text, and one whose rule declares `text: { from: <key> }` must read as the value of the frontmatter key. No paragraph or item reads as an empty text, as a text that starts an HTML block, such as `<div>`, or as a text of images alone, such as `![logo](logo.png)`, because the text would make that block instead. A text that starts another kind of block, such as `# x`, is no error: tramlines writes it with a backslash before the character that starts the block.

`tramlines validate` reports the `text` of a rule, and the `const` of a frontmatter key that a rule binds, as an error on the schema file, at the line of the rule, because no document can pass the rule. A block or a rule whose hard `max` of 0 bans each unit is no such rule, because a document holds none of its units. `tramlines new` reports the title or the id that you give it, and stops with exit code 2, where a paragraph or an item of the new document's states takes its text from that value, whether or not the new document writes that paragraph, because no document with that value can pass.

### Fix

For the `text` of a rule or the `const` of a key, change the schema: write a text that a paragraph or an item can hold, or declare a block of the kind `html` where the part is HTML, or of the kind `image` where it is an image. For a value of `tramlines new`, give another title or id.

### Example

The fixed notice of this schema is an HTML element:

**`memo.yaml`**

```yaml
line-limit: 0
frontmatter:
  title: {}
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        each:
          text: "<div>Internal: do not forward.</div>"
```

**`memo.example.md`**

```markdown
---
title: Office move
---

# Office move

Internal: do not forward.
```

```console
$ tramlines validate --schema memo.yaml
memo.example.md:7: error[TL_74]: `Internal: do not forward.` must read `<div>Internal: do not forward.</div>` (schema memo, section "<title>" block 1)
memo.yaml:10: error[TLMD_277]: the `text` of a unit rule holds `<div>Internal: do not forward.</div>`, which no paragraph can hold: it starts an HTML block
2 errors, 0 warnings
[exit 1]
```

The complete example fails the rule too, because none of its paragraphs can read as the notice. Write the notice as text that a paragraph holds:

**`memo.yaml`**

```yaml
line-limit: 0
frontmatter:
  title: {}
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        each:
          text: "Internal: do not forward."
```

```console
$ tramlines validate --schema memo.yaml
0 errors, 0 warnings
```

In this schema, the first paragraph of each step repeats the title, and the steps have headings that vary, so a new document holds no step:

**`recipe.yaml`**

```yaml
line-limit: 0
frontmatter:
  title: {}
sections:
  - heading: { pattern: '^Step \d+$' }
    level: 1
    repeat: true
    blocks:
      - kind: prose
        each:
          text: { from: title }
```

**`recipe.example.md`**

```markdown
---
title: Lemon cake
---

# Step 1

Lemon cake
```

```console
$ tramlines new --schema recipe.yaml --title '<div>'
error: the new document fails the schema at line 11 of the schema: [TLMD_277] the value that the skeleton writes for the frontmatter `title` holds `<div>`, which no paragraph can hold: it starts an HTML block
[exit 2]
```

Give the document a title that a paragraph can hold:

```console
$ tramlines new --schema recipe.yaml --title 'Lemon cake'
---
title: Lemon cake
---

Example: recipe.example.md
```

## TLMD_324

A paragraph or an item that a rule binds to a frontmatter key refuses the title or the id that a new document takes for the key, for the inline HTML in it or for a ban of the rule ([TLMD_324][sokf:tramlines:tramlines-md-spec#tlmd_324]).

### Message

```text
error: the new document fails the schema at line <line> of the schema: [TLMD_324] the value that the skeleton writes for the frontmatter `<key>` holds `<value>`, which the <unit> bound to it can't hold: <reason>
```

### Cause

`tramlines new` writes the title or the id that you give it into the frontmatter of the new document, and each paragraph or item whose rule declares `text: { from: <key> }` must read as that value. The block of such a unit accepts no inline HTML unless it declares `inline-html`, and a ban of the unit's rule refuses any text that its pattern matches, so a document that holds the unit can't pass with such a value where the rule or the block reports the fault as an error, as [TLMD_312][sokf:errors-keys-and-repairs#tlmd_312] reports on a finished document. HTML or a banned text inside a code span is no fault, and a ban or a block whose `severity` is `warn` refuses nothing. The command checks the value against every such unit at the new document's states, whether or not the new document writes the unit, and stops with exit code 2. The reason is the one that `tramlines validate` gives for the same value in a document whose blocks keep the order of the schema.

### Fix

Give another title or id: write the HTML as text, put it in a code span, or leave out the banned words.

### Example

In this schema, the paragraph under each note repeats the title, and the notes have headings that vary, so a new document holds no note:

**`note.yaml`**

```yaml
line-limit: 0
frontmatter:
  title: {}
sections:
  - heading: { pattern: "^Note" }
    level: 1
    blocks:
      - kind: prose
        each:
          text: { from: title }
```

**`note.example.md`**

```markdown
---
title: A note
---

# Note one

A note
```

```console
$ tramlines new --schema note.yaml --title 'A <b>bold</b> note'
error: the new document fails the schema at line 10 of the schema: [TLMD_324] the value that the skeleton writes for the frontmatter `title` holds `A <b>bold</b> note`, which the paragraph bound to it can't hold: inline HTML is not accepted here
[exit 2]
```

Give the document a title without the HTML:

```console
$ tramlines new --schema note.yaml --title 'A bold note'
---
title: A bold note
---

Example: note.example.md
```

<!-- sokf:links -->

[sokf:errors-keys-and-repairs#tlmd_312]: /docs/reference/errors-keys-and-repairs.md#tlmd_312
[sokf:tramlines:tramlines-md-spec#tlmd_277]: /knowledge/spec/tramlines-md-spec.md#tlmd_277
[sokf:tramlines:tramlines-md-spec#tlmd_324]: /knowledge/spec/tramlines-md-spec.md#tlmd_324
