---
type: Schema
id: schema-reference
title: Reference schema
description: A page where a reader looks up facts, such as the keys of a schema or the options of the command.
---

```yaml
line-limit: 800

frontmatter:
  type:
    const: Reference
  id:
    template: "reference-${:slug}"
  title: {}
  description: {}
  order:
    pattern: "^[1-9][0-9]*$"
  generator:
    optional: true
    enum: [schema-keys]

sections:
  - heading: { from: title }
    level: 1
    subheadings-open: true
    blocks:
      - kind: prose
```

A reference page holds facts that a reader looks up, such as the keys of a schema or the options of the command. It is complete, it follows a fixed order that the reader can predict, and it tells no story: a reader who wants the reasons goes to an explanation, and one who wants the steps goes to a how-to guide. The errors have pages of their own type.

A test writes some reference pages, such as the schema keys from the grammars. Such a page names its test in `generator`, and a change to it goes into the input of the test, because the next run of the test writes the page again.

The `description` says, in one sentence, what the reader looks up on the page, and `order` places the page in the reference, smallest first.

# ${title}

Say what the page lists, and in what order. The facts then follow under headings of your own, as lists or tables, with an example where a fact is easier to show than to state.
