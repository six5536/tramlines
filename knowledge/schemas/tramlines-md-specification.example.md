---
type: TramlinesMdSpecification
id: tramlines-md-spec
title: tramlines-md markdown format specification
description: "The first version of the markdown format: how the engine reads a markdown document, and what a schema says about its headings, blocks, units, keys, and labels."
version: "0.1"
status: draft
---

# tramlines-md markdown format specification

This specification defines tramlines-md: the markdown format of tramlines, what a schema specifies about the body of a markdown document, and how the engine checks it.

The [core specification][sokf:tramlines-spec] defines the grammar, the shapes, the formats, the findings, and the command that every format shares. This specification adds what only a markdown document has: headings and the sections under them, blocks and their units, anchors, and markers in HTML comments.

## About this specification

Each normative rule of this specification is an EARS criterion, keyed `TLMD_n`.

## 1. Terminology

- <a id="document"></a>`document` - A UTF-8 markdown text, with an optional block of YAML frontmatter and a body.
- <a id="section"></a>`section` - One heading of a body and the blocks under it, up to the next heading of any level.
- <a id="block"></a>`block` - One part of a section, of one kind: prose, a list, a table, a code block, or a quote.
- <a id="unit"></a>`unit` - The part of a block that one rule checks: a paragraph, an item, a row, or a line of a code block.
- <a id="position"></a>`position` - One entry of the blocks that a section declares, which claims the blocks of its kind in turn.

## 2. Documents

A document opens with frontmatter when its first line is `---`, and the frontmatter runs to the next line that is `---`. The body is CommonMark, with the tables and the task lists of GitHub.

- <a id="tlmd_1"></a>TLMD_1 [event]: WHEN the first line of a document is `---`, the engine SHALL read the lines up to the next `---` as its frontmatter.
- <a id="tlmd_2"></a>TLMD_2 [unwanted]: IF the frontmatter of a document has no closing line, THEN the engine SHALL report an error on the first line.
- <a id="tlmd_3"></a>TLMD_3 [ubiquitous]: the engine SHALL read every line ending, LF or CRLF, as the end of one line.

## 3. Dialect and markers

A host spells its markers in its own namespace, `<ns>`, such as `sokf`. The engine reads two markers of its own:

- `<!-- <ns>:ignore -->` - A line that the check skips, together with the line after it.
- `<!-- <ns>:only k=v -->` - A mark that an earlier version wrote before a part that belongs to some states alone.

A host can add one marker of its own, a region that it fills itself, such as an include of a file.

- <a id="tlmd_4"></a>TLMD_4 [ubiquitous]: the engine SHALL read a marker only in the namespace that the dialect of the host names.
- <a id="tlmd_5"></a>TLMD_5 [unwanted]: IF a document holds an `only` marker, THEN the engine SHALL report a warning on the line of the marker.
- <a id="tlmd_6"></a>TLMD_6 [optional]: WHERE the dialect of a host declares a region, the host SHALL give the engine the text of each region before the check.

## 4. Sections and headings

A schema lists the headings of a document under `sections`, in the order of the document. A heading is matched by its text, by its template, or by a frontmatter key, such as the title.

- <a id="tlmd_7"></a>TLMD_7 [ubiquitous]: the engine SHALL match each heading of a document to the first section of the schema, after the section of the heading before it, that takes its text and its level.
- <a id="tlmd_8"></a>TLMD_8 [unwanted]: IF a document lacks the heading of a section that the schema requires, THEN the engine SHALL report an error that names the section.
- <a id="tlmd_9"></a>TLMD_9 [optional]: WHERE a section declares `repeat`, the engine SHALL accept each further heading that the section takes.

## 5. Blocks

A section declares its body as a list of positions, each of one kind of block. The positions claim the blocks under the heading in their order, and a block that one position refuses goes to the next.

- <a id="tlmd_10"></a>TLMD_10 [ubiquitous]: the engine SHALL offer each block of a section to its positions in the order that the schema declares them.
- <a id="tlmd_11"></a>TLMD_11 [unwanted]: IF no position of a section claims a block, THEN the engine SHALL report an error on the first line of the block.
- <a id="tlmd_12"></a>TLMD_12 [state]: WHILE a section declares `blocks-ordered: false`, the engine SHALL accept its blocks in any order.

## 6. Units and lines

A unit rule gives the shape of one unit, as the core specification defines shapes. A code block also takes `lines`, the rules of its lines, and the engine checks each line without its indent.

- <a id="tlmd_13"></a>TLMD_13 [event]: WHEN a unit rule of a block declares `each`, the engine SHALL check every unit of the block against it.
- <a id="tlmd_14"></a>TLMD_14 [ubiquitous]: the engine SHALL read a blank line of a code block as layout rather than as a line.
- <a id="tlmd_15"></a>TLMD_15 [unwanted]: IF a code block holds more lines than the `max` of a line rule allows, THEN the engine SHALL report an error on the first line past the limit.

## 7. Keys and anchors

A rule captures a key from the hole of its template, and the engine writes an anchor before each key, so that a link to the key opens the page at its place:

```markdown
- <a id="tlmd_1"></a>TLMD_1 [event]: WHEN …
```

- <a id="tlmd_16"></a>TLMD_16 [ubiquitous]: the engine SHALL write the anchor of a key at the start of the unit that captures it.
- <a id="tlmd_17"></a>TLMD_17 [unwanted]: IF two units of a document capture the same key, THEN the engine SHALL report an error on the second unit.
- <a id="tlmd_18"></a>TLMD_18 [idempotent]: FOR ANY document, the engine SHALL write the same anchors on a second run of a repair.

## 8. Checking

The engine checks a document at its states, in a fixed order: the frontmatter first, then the headings, then the blocks of each section and their units. A finding on a unit names the section and the position of its rule.

- <a id="tlmd_19"></a>TLMD_19 [ubiquitous]: the engine SHALL check the frontmatter of a document before its body.
- <a id="tlmd_20"></a>TLMD_20 [state]: WHILE the schema declares a `line-limit` above zero, the engine SHALL report a finding on a document that holds more lines than the limit.

## 9. Examples and the skeleton

A markdown schema shows its type through complete examples, as section 7 of the core specification describes, and gives a new document a skeleton: the headings and the fixed texts that the schema prescribes at the new document's states, with every other part left for the writer.

- <a id="tlmd_21"></a>TLMD_21 [event]: WHEN a host asks for the skeleton of a new document, the engine SHALL write each section that the schema requires at the states that the host names.
- <a id="tlmd_22"></a>TLMD_22 [unwanted]: IF a skeleton can't hold a value that the host gives, THEN the engine SHALL refuse the value.

## 10. Repairs

The engine repairs what the frontmatter and the schema decide: the text of a heading that the title gives, a fixed text, and the anchors of the keys. It never edits a region that belongs to the host.

- <a id="tlmd_23"></a>TLMD_23 [event]: WHEN the title of a document differs from the text of its first heading, the engine SHALL rewrite the heading from the title.
- <a id="tlmd_24"></a>TLMD_24 [unwanted]: IF a repair would edit a line inside a region of the host, THEN the engine SHALL leave the line as it is.

## 11. Labels

A label marks a unit with one of the labels that its schema declares, such as who wrote the unit. A label is its words in square brackets, after the key of the unit:

```markdown
- D-1 [agent] The parser reads a tab as four spaces.
```

- <a id="tlmd_25"></a>TLMD_25 [optional]: WHERE a block declares `label: required`, the engine SHALL report an error on each unit of the block that carries no label.
- <a id="tlmd_26"></a>TLMD_26 [unwanted]: IF a unit carries a label that its schema doesn't declare, THEN the engine SHALL report an error that names the labels of the schema.

<!-- sokf:links -->

[sokf:tramlines-spec]: /knowledge/spec/tramlines-spec.md
