---
type: Schema
id: schema-error-reference
title: Error reference schema
description: The errors that tramlines reports for one part of a schema or a document, each under the key that tramlines prints.
---

```yaml
line-limit: 800

frontmatter:
  type:
    const: ErrorReference
  id:
    template: "errors-${:slug}"
  title:
    template: "Errors: ${}"
  description: {}
  order:
    pattern: "^[1-9][0-9]*$"

types:
  criterion: "TL(?:MD)?_[1-9][0-9]*"

sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        max:
          {
            soft: 2,
            when-at-limit: "Give each further detail in the entry of the error that it concerns.",
          }
  - heading:
      template: "${key:criterion}"
      key: key
    level: 2
    repeat: true
    rule-id: entry
    blocks:
      - kind: prose
        max: { soft: 1, when-at-limit: "Give the further detail in the section Cause." }
  - heading: Message
    level: 3
    parent: entry
    blocks:
      - kind: code
        lang: [text]
  - heading: Cause
    level: 3
    parent: entry
    blocks:
      - kind: prose
  - heading: Fix
    level: 3
    parent: entry
    blocks:
      - kind: prose
  - heading: Example
    level: 3
    parent: entry
    optional: true
    blocks-ordered: false
    blocks:
      - kind: prose
        repeat: true
      - kind: code
        repeat: true
        lang: [console]
      - kind: code
        repeat: true
        lang: any
  - heading: Example in a program
    level: 3
    parent: entry
    optional: true
    blocks-ordered: false
    blocks:
      - kind: prose
        repeat: true
      - kind: code
        repeat: true
        lang: any
```

An error reference page explains the errors that tramlines reports for one part of a schema or a document, such as its frontmatter or its labels. A reader usually arrives from a finding, with its key in hand, and wants to know what the error means and how to clear it, so each entry answers both before it shows anything.

The page has one entry for each key that `tramlines` can print for its part, in the order of the specification. A test fails when a key that the engine or the command can print has no entry on any error page, and when an entry has both an Example and an Example in a program, or neither.

Title the page `Errors: <part>`, and write a `description` of one sentence that says which errors it lists. `order` places the page among the other error pages, smallest first.

Every example on the page runs. The test suite writes each captioned file into a directory of its own for the page, runs each command of a `console` block there, and compares the output with the page, so write the command and let `UPDATE_DOCS=1` write its output for you.

# ${title}

Say which errors the page lists, and which section of the specification defines them. Keep this to a paragraph or two, because each detail belongs in the entry of its error.

## ${key:criterion}

The heading is the key alone, as the finding prints it. Open the entry with one sentence that says what the error means, with a link to its criterion.

### Message

Show the message as the command prints it, in a `text` block, with each part that changes from one finding to the next in angle brackets, such as `<file>` and `<key>`.

### Cause

Say what in the schema or the document causes the error.

### Fix

Say what to change, in the document or in the schema, to clear the error.

### Example

Show the error at work: the files, then a run that reports the error, then the fixed file and a run that reports no errors. Put each file under a caption that holds only its name in bold code, and put a sentence before each run that says what it shows. A later file of the same name replaces the earlier one, so the fixed file takes the name of the file that it fixes.

### Example in a program

Use this section in place of Example for an error that only a program that embeds tramlines can report, because the command has no run that shows it. Show the files that the program reads, each under its caption, then the program's output after a sentence that introduces it, and end with the fix.
