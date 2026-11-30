---
type: ErrorReference
id: errors-scaffolds
title: "Errors: texts that no unit holds"
description: The errors that tramlines new reports for a title or an id that a new document takes, or a text that a rule fixes, where the heading or the unit bound to it reads it back otherwise or refuses it.
order: 71
---

# Errors: texts that no unit holds

These errors come from a text that `tramlines new` writes into a new document: the title or the id that you give it, the `const` of a frontmatter key, or the `text` that a rule fixes, where the heading, the paragraph, or the item bound to it reads it back otherwise, or refuses it. Section 10 of the Markdown specification defines these errors.

## TLMD_277

A heading, a paragraph, or an item of a new document reads back otherwise than the text that it must read as ([TLMD_277][sokf:tramlines:tramlines-md-spec#tlmd_277]).

### Message

```text
error: the new document fails the schema at line <line> of the schema: [TLMD_277] the value that the skeleton writes for the frontmatter `<key>` holds `<value>`, which the <unit> bound to it can't hold: it reads back as <what>
error: the new document fails the schema at line <line> of the schema: [TLMD_277] the `text` of a unit rule holds `<text>`, which the <unit> bound to it can't hold: it reads back as <what>
```

### Cause

`tramlines new` writes each heading, paragraph, and item that the schema binds to a frontmatter value, or whose rule fixes a `text`, with the label that the skeleton writes on the unit, reads the line back as tramlines reads a document, and compares it with the text. Where the text doesn't read back, the message says what it read back as, and an empty text reads `is empty` in place of `holds <value>`. A text that is empty, or holds only an anchor of the form that tramlines generates, such as `<a id="x"></a>`, reads back as `nothing` or as `no text`, because tramlines removes such an anchor from every heading and unit before it reads them. A paragraph that starts with a tag, such as `<div>`, reads back as `an html block`, and one of images alone, such as `![logo](logo.png)`, as `an image block`. A text can also read back as another text: `x <a id="y"></a>` as `` `x` ``, without its anchor, and a value such as `[agent] x`, in a unit whose rule only allows a label, as `` `x` ``, because the unit reads `[agent]` as its label.

A text that starts another kind of block, such as `# x`, is no error: tramlines writes it with a backslash before the character that starts the block. Where the rule declares `label: required`, the skeleton writes the schema's first label before the text, as in `[human] <div>`, which keeps the line a paragraph, so such a text reads back. Where the rule declares `label: optional`, the skeleton writes no label, because a label says who wrote the unit, and a document can leave it out.

The command reads the value back in every heading and unit of the new document's states that is bound to it, whether or not the new document writes that part, because no document with that value can pass, and stops with exit code 2. `tramlines validate` doesn't judge the `text` of a rule or the `const` of a key by how it might read, because a paragraph can start with anything. A text that no document can hold shows in the complete examples beside the schema, which fail with [TL_74][sokf:errors-lines#tl_74] where none of their paragraphs reads as it.

### Fix

For a value of `tramlines new`, give another title or id. For the `text` of a rule or the `const` of a key, change the schema: write a text that a paragraph or an item reads back, require a label on the rule where the schema declares `labels`, or declare a block of the kind `html` where the part is HTML, or of the kind `image` where it is an image.

### Example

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
error: the new document fails the schema at line 11 of the schema: [TLMD_277] the value that the skeleton writes for the frontmatter `title` holds `<div>`, which the paragraph bound to it can't hold: it reads back as an html block
[exit 2]
```

Give the document a title that a paragraph reads back:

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
[sokf:errors-lines#tl_74]: /docs/reference/errors-lines.md#tl_74
[sokf:tramlines:tramlines-md-spec#tlmd_277]: /knowledge/spec/tramlines-md-spec.md#tlmd_277
[sokf:tramlines:tramlines-md-spec#tlmd_324]: /knowledge/spec/tramlines-md-spec.md#tlmd_324
