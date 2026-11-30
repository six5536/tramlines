---
type: Explanation
id: explanation-scaffolds
title: Complete examples and the skeleton
description: Why a schema shows its type through whole example documents rather than an example on each rule, what the check of those examples proves, and why a new document starts from a skeleton that holds no example.
order: 45
---

# Complete examples and the skeleton

A schema shows a writer what its documents look like through complete examples: whole documents of its type, in files beside the schema, one for each combination of its lifecycle states. Its rules carry no examples of their own, and a new document starts from a skeleton that holds only what is true of it. This page explains why, and what the engine does with the examples.

## Why a rule carries no example

An example written beside a rule is a fragment of a document. A writer, an agent most of all, reads each fragment as one more rule to obey, and fragments written on different rules never show how the parts of a document read together: which part comes first, how long each one runs, and how one part leads to the next. A complete example shows all of that at once, in the order and the wording of a real document. Writers who learn a type from a whole document write documents that read as if a person wrote them, and still pass the schema.

A complete example is also easier to keep right. The fragments of a schema had to agree with each other, because the engine joined them into one document and checked it, so a change to one rule's example could break another. A complete example is written once, as a document, and the command checks it as it checks any document.

A line format is the exception. A format, such as a `caption` that several schemas share, is a syntax rather than a part of one document, so it keeps an example of its own, and a line that fails the format's shape shows that example. [Share line formats][sokf:how-to-share-line-formats] shows how to write one.

## What the check of the examples proves

`tramlines validate` checks each complete example against the schema at the states in the example's own frontmatter, before it checks any document, and reports each failure on the example's own file. A combination of states that no example has is an error on the schema. So once the examples pass, every combination of states has a document that satisfies the schema, which proves that the schema can be satisfied at all of them: no two rules ask for what no document can give.

In this schema, the list is optional, and the example shows it, as a typical note does. The example then runs longer than the `line-limit` allows:

**`note.yaml`**

```yaml
line-limit: 3
sections:
  - heading: Note
    level: 1
    blocks:
      - kind: prose
        each: { pattern: '^[A-Z].*\.$' }
      - kind: bullet-list
        optional: true
```

**`note.example.md`**

```markdown
# Note

Buy milk.

- From the corner shop
```

**`note.md`**

```markdown
# Note

Buy milk.
```

```console
$ tramlines validate --schema note.yaml note.md
note.example.md: error[TL_21]: the document has 5 lines; the limit is 3 (schema note)
1 error, 0 warnings
[exit 1]
```

The error is the schema's as much as the example's: every note that holds the list breaks the limit. Raise the limit, and the example passes:

**`note.yaml`**

```yaml
line-limit: 5
sections:
  - heading: Note
    level: 1
    blocks:
      - kind: prose
        each: { pattern: '^[A-Z].*\.$' }
      - kind: bullet-list
        optional: true
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

The check proves only what the examples show. An optional part that no example holds is never tried, so write the examples as the documents of the type usually are, with the parts that a typical document has.

## Where an error finds its example

An error on a line that fails its rule shows a line of the same kind that passes: the line that the same rule took in a complete example. It takes the line from the example at the document's own states, because that example has the same parts as the document, and otherwise from the first example that has one. Where no example shows the rule, the error shows the example of the format that the rule binds, and where there is none either, it shows no example. The engine takes a line only from an example that passes, and only where its check reported nothing on the line, so an error never quotes a line that is itself wrong. [Read an error and fix the document][sokf:how-to-read-a-finding] shows such an error.

## A new document starts from its skeleton

A writer who starts from a copy of an example has every line of it in front of them as the text of its part. A writer who leaves a line in place, an agent most of all, leaves a document that passes the check and says nothing true. So a new document starts from the skeleton, which holds only what is true of it:

- The values that the command or the host program gives the document, such as its id and its title, the `const` of a key, an `id` that its template makes from the states alone, and the states
- Each frontmatter key that the schema requires, with no value where none of these gives one
- Each heading that the schema fixes, a heading that repeats a value that the skeleton holds, such as the title, and each `text` that a rule fixes

It holds no example, no marker, and no optional part. A section whose heading comes from a template or a pattern is left out, and so is every section inside it, because none of them stands without its heading. A block is left out where no unit of it has a fixed `text`, and a thematic break, which has no text, stays. A fixed paragraph or list that would follow a block of its kind with only left-out blocks between them is left out too, because Markdown would read the two as one block. So is a fixed block of the kind of a required block left out under the same heading, or in the same list item, in a later repetition of a group, inside a later group, or after it too, because the check would read it in the place of the block left out. A unit of a part that carries labels takes one where its rule requires one: the label that the host program names for a new document, else the label that the rule's `text` carries, else the first label of the schema, in the words that the host gives for the schema's language. [Label the units of a part][sokf:how-to-label-units] shows how to declare labels.

The check of a skeleton that nobody has touched reports each part that the writer has still to write as missing, and nothing else: a required key with no value ([TL_143][sokf:errors-frontmatter#tl_143]), a block that a section lacks, and a section that the document lacks. `tramlines new` relies on this: it checks the new document before it prints it, and any other error shows that no document with its id and its title can pass. It also refuses a title or an id that a heading, a paragraph, or an item bound to it reads back otherwise, such as `<div>`, which a paragraph without a label reads back as an HTML block, wherever the schema binds it in the parts of the document's states, even in a part that the skeleton leaves out ([TLMD_277][sokf:errors-scaffolds#tlmd_277]), and a title or an id that such a paragraph or item refuses, for inline HTML that its block doesn't accept or a ban of its rule, as the check of a finished document would ([TLMD_324][sokf:errors-scaffolds#tlmd_324]). The skeleton doesn't guess from a value how Markdown will read it: it writes each part with the value, reads it as the check reads a document, and compares the two.

The writer learns what each part holds from the guide, which `tramlines new` prints on stderr after the document: the guidance of the schema, as one piece of writing, and the path of the complete example for the document's states. The guide gives nothing for each part, because a writer reads advice cut into parts as a list of rules, while a whole document shows how the parts read together. The cost is that the example is no longer beside the place where the writer writes. The guide is printed by the command that makes the document, so a writer can't miss it, and a writer who opens the example before writing sees each part in the document that it belongs to.

## Markers from an earlier version

An earlier version of tramlines started a new document from a scaffold, which joined the examples of the rules into one document and marked its parts: an `only` marker before a part that applied in some states only, an `optional` region around a part that the schema didn't require, and a `guidance` line before a part that had advice. A document started from such a scaffold can still hold them. In a document that a schema checks, an `only` marker and a `guidance` line are errors, and an `optional` region is a warning, so that the writer settles each part and deletes its markers. [Errors: markers][sokf:errors-keys-markers-scaffolds] lists these errors.

## See also

- [TL_144][sokf:tramlines:tramlines-spec#tl_144] and [TL_145][sokf:tramlines:tramlines-spec#tl_145]: each complete example is checked as a document, and each combination of states has one.
- [TL_150][sokf:tramlines:tramlines-spec#tl_150]: the example that an error shows.
- [TLMD_303][sokf:tramlines:tramlines-md-spec#tlmd_303] to [TLMD_309][sokf:tramlines:tramlines-md-spec#tlmd_309]: what a skeleton holds, and what its check reports.
- [TLMD_322][sokf:tramlines:tramlines-md-spec#tlmd_322] and [TLMD_323][sokf:tramlines:tramlines-md-spec#tlmd_323]: the fixed blocks that a skeleton leaves out beside a block that it leaves out.
- [TLMD_277][sokf:tramlines:tramlines-md-spec#tlmd_277]: a text or a value that the heading or the unit bound to it reads back otherwise.
- [TLMD_324][sokf:tramlines:tramlines-md-spec#tlmd_324]: a value that a paragraph or an item bound to it refuses.
- [TLMD_320][sokf:tramlines:tramlines-md-spec#tlmd_320]: the guidance and the complete examples in the guide.
- [TLMD_10][sokf:tramlines:tramlines-md-spec#tlmd_10] to [TLMD_12][sokf:tramlines:tramlines-md-spec#tlmd_12]: the markers that a document keeps from an earlier scaffold.
- [Write examples and guidance][sokf:how-to-write-examples-and-guidance]
- [Embed the engine in a Rust program][sokf:how-to-embed-the-engine]

<!-- sokf:links -->

[sokf:errors-frontmatter#tl_143]: /docs/reference/errors-frontmatter.md#tl_143
[sokf:errors-keys-markers-scaffolds]: /docs/reference/errors-keys-markers-scaffolds.md
[sokf:errors-scaffolds#tlmd_277]: /docs/reference/errors-texts.md#tlmd_277
[sokf:errors-scaffolds#tlmd_324]: /docs/reference/errors-texts.md#tlmd_324
[sokf:how-to-embed-the-engine]: /docs/how-to/embed-the-engine.md
[sokf:how-to-label-units]: /docs/how-to/label-units.md
[sokf:how-to-read-a-finding]: /docs/how-to/read-a-finding.md
[sokf:how-to-share-line-formats]: /docs/how-to/share-line-formats.md
[sokf:how-to-write-examples-and-guidance]: /docs/how-to/write-examples-and-guidance.md
[sokf:tramlines:tramlines-md-spec#tlmd_10]: /knowledge/spec/tramlines-md-spec.md#tlmd_10
[sokf:tramlines:tramlines-md-spec#tlmd_12]: /knowledge/spec/tramlines-md-spec.md#tlmd_12
[sokf:tramlines:tramlines-md-spec#tlmd_277]: /knowledge/spec/tramlines-md-spec.md#tlmd_277
[sokf:tramlines:tramlines-md-spec#tlmd_303]: /knowledge/spec/tramlines-md-spec.md#tlmd_303
[sokf:tramlines:tramlines-md-spec#tlmd_309]: /knowledge/spec/tramlines-md-spec.md#tlmd_309
[sokf:tramlines:tramlines-md-spec#tlmd_320]: /knowledge/spec/tramlines-md-spec.md#tlmd_320
[sokf:tramlines:tramlines-md-spec#tlmd_322]: /knowledge/spec/tramlines-md-spec.md#tlmd_322
[sokf:tramlines:tramlines-md-spec#tlmd_323]: /knowledge/spec/tramlines-md-spec.md#tlmd_323
[sokf:tramlines:tramlines-md-spec#tlmd_324]: /knowledge/spec/tramlines-md-spec.md#tlmd_324
[sokf:tramlines:tramlines-spec#tl_144]: /knowledge/spec/tramlines-spec.md#tl_144
[sokf:tramlines:tramlines-spec#tl_145]: /knowledge/spec/tramlines-spec.md#tl_145
[sokf:tramlines:tramlines-spec#tl_150]: /knowledge/spec/tramlines-spec.md#tl_150
