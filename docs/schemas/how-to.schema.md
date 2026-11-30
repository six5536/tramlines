---
type: Schema
id: schema-how-to
title: How-to guide schema
description: One task with tramlines, shown from start to finish, for a reader who knows what they want to do.
---

```yaml
line-limit: 400

frontmatter:
  type:
    const: HowTo
  id:
    template: "how-to-${:slug}"
  title:
    pattern: "^[A-Z][a-z]+ [^.]+$"
  description: {}
  order:
    pattern: "^[1-9][0-9]*$"

sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        max:
          {
            soft: 2,
            when-at-limit: "Name each thing that the reader needs first in the section Before you begin.",
          }
  - heading: Before you begin
    level: 2
    optional: true
    blocks:
      - kind: bullet-list
  - heading: Steps
    level: 2
    blocks-ordered: false
    blocks:
      - kind: numbered-list
        repeat: true
        each:
          blocks:
            - kind: prose
              optional: true
              repeat: true
              each:
                pattern: ":$"
            - kind: bullet-list
              optional: true
              repeat: true
            - kind: prose
              optional: true
              repeat: true
            - kind: code
              optional: true
              repeat: true
              lang: any
      - kind: prose
        optional: true
        repeat: true
      - kind: code
        optional: true
        repeat: true
        lang: [console]
      - kind: include
        optional: true
        repeat: true
        source-pattern: "^/crates/"
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: Troubleshooting
    level: 2
    optional: true
    blocks:
      - kind: bullet-list
  - heading: See also
    level: 2
    blocks:
      - kind: bullet-list
```

A how-to guide shows one task from start to finish, for a reader who already knows what they want to do, such as sharing a line format between two schemas. State only the rules that the task needs, and link to the reference and the explanations for the rest, because the reader wants the task done, not the whole of the grammar.

Every example runs. The test suite writes each file that sits under a caption, a line that holds only the file's name in bold code, and runs each command of a `console` block, comparing the output with the page. Write the command and let `UPDATE_DOCS=1` write its output for you. A guide to a task with the command shows at least one run, while a guide for a program that embeds the engine includes the program's Rust code from a test of the repository, so that the code it shows compiles and runs.

The title names the task, starting with a verb, in the words that a reader would search for. The `description` says, in one sentence, what the reader achieves, and `order` places the guide among the how-to guides, smallest first.

# ${title}

Say when the reader needs to do this task, and what they have when they finish.

## Before you begin

List what the reader needs before the first step, each with a link to the page that explains it. Leave the section out where the reader needs nothing beyond tramlines.

## Steps

Give each action an item of its own in a numbered list. A file or a run that belongs to a step follows the item, or sits inside it, indented to the item's text, and a paragraph that introduces it ends with a colon. Between the steps, a caption names a file in bold code, or says in a sentence what a run shows.

## Troubleshooting

List the errors that the reader might meet during the task, each with its key and its fix, and a link to its entry in the error reference.

## See also

Link the reference pages and the explanations that relate to the task, one in each item.
