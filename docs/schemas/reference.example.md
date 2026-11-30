---
type: Reference
id: reference-block-kinds
title: Block kinds
description: The kinds of block that a section of a markdown schema can declare, what each one matches in a document, and what its units are.
order: 50
---

# Block kinds

This page lists the kinds of block that a section of a markdown schema declares under `blocks`, in the order of the grammar, then the keys that apply to one kind alone.

## Kinds

Each entry gives the value of `kind`, what the block matches in a document, and the units that its rules check:

| Kind             | Matches                                                            | Units                         |
| ---------------- | ------------------------------------------------------------------ | ----------------------------- |
| `prose`          | Consecutive paragraphs.                                            | Each paragraph.               |
| `bullet-list`    | A list whose items start with `-`, `*`, or `+`.                    | Each item.                    |
| `numbered-list`  | A list whose items start with a number.                            | Each item.                    |
| `table`          | A GitHub table.                                                    | Each row below the header.    |
| `code`           | A fenced code block with a language tag.                           | Each line, under `lines`.     |
| `blockquote`     | Quoted paragraphs.                                                 | Each paragraph of the quote.  |
| `image`          | A paragraph of images only.                                        | Each image.                   |
| `html`           | An HTML block.                                                     | Each line, under `lines`.     |
| `thematic-break` | A horizontal rule.                                                 | None.                         |
| `references`     | Link reference definitions at the top level of the body.           | Each definition.              |
| `group`          | A sequence of the blocks under its own `blocks`, which can repeat. | Each repetition of the group. |

## Keys of one kind

These keys of the grammar apply to one kind of block alone, and the check of the schema reports each one on a block of any other kind:

- `lang` - The tag or tags that the fence of a `code` block must have, or `any`. A `code` block requires it.
- `columns` - The header row of a `table` block, in order. A `table` block requires it.
- `columns-open` - Whether a `table` block accepts further columns after the declared ones.
- `source-pattern` - A regular expression that the path of each image of an `image` block must match.
- `blocks` - The blocks of one repetition of a `group`.

These blocks take a table of two columns, then one or more pairs of a paragraph and a `console` block:

```yaml
blocks:
  - kind: table
    columns: [Option, Meaning]
  - kind: group
    repeat: true
    blocks:
      - kind: prose
      - kind: code
        lang: [console]
```
