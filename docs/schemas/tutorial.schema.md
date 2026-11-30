---
type: Schema
id: schema-tutorial
title: Tutorial schema
description: A step-by-step lesson in which a reader who is new to tramlines builds one thing that works.
---

```yaml
line-limit: 600

frontmatter:
  type:
    const: Tutorial
  id:
    template: "tutorial-${:slug}"
  title: {}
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
    blocks:
      - kind: bullet-list
  - heading:
      template: "Step ${n:int}: ${}"
    level: 2
    repeat: true
    blocks-ordered: false
    blocks:
      - kind: prose
        repeat: true
      - kind: code
        repeat: true
        lang: [console]
      - kind: code
        optional: true
        repeat: true
        lang: any
      - kind: bullet-list
        optional: true
        repeat: true
  - heading: What's next
    level: 2
    blocks:
      - kind: bullet-list
```

A tutorial is a lesson for a reader who is new to tramlines. They follow it from the first step to the last, and finish with one thing that works. Each step builds on the one before and ends with a run that the reader can compare with their own, so that they know they are on track. Explain only what each step needs, and link to the explanations for the rest, because a lesson that stops to explain everything loses its reader.

Every example runs. The test suite writes each file that sits under a caption, a line that holds only the file's name in bold code, and runs each command of a `console` block, comparing the output with the page. Write the command and let `UPDATE_DOCS=1` write its output for you.

The `description` says, in one sentence, what the reader builds, and `order` places the tutorial among the tutorials, smallest first.

# ${title}

Say what the reader builds, and what they can do at the end. Name anything that they need first in Before you begin.

## Before you begin

List what the reader needs before the first step, such as tramlines installed.

## Step ${n:int}: ${}

Say what the reader does in the step, and why. Put each file under its caption, and end the step with the run that shows the result and its output. A list after the run can point out what the reader sees in the output.

## What's next

Say where the reader can go next, with one link in each item.
