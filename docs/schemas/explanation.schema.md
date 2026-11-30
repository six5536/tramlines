---
type: Schema
id: schema-explanation
title: Explanation schema
description: Why tramlines works the way it does, for a reader who wants to understand one part of tramlines.
---

```yaml
line-limit: 400

frontmatter:
  type:
    const: Explanation
  id:
    template: "explanation-${:slug}"
  title: {}
  description: {}
  order:
    pattern: "^[1-9][0-9]*$"

sections:
  - heading: { from: title }
    level: 1
    subheadings-open: true
    blocks:
      - kind: prose
  - heading: See also
    level: 2
    blocks:
      - kind: bullet-list
        rules:
          - pattern: '\[TL(MD)?_[0-9]+\]\[sokf:tramlines:tramlines(-md)?-spec#'
            min: 1
          - pattern: '^\['
            min: 0
```

An explanation says why tramlines works the way it does. It takes one part of tramlines, sets out the idea behind it and the choices of its design, and shows what those choices mean for the reader, so that the rules stop looking arbitrary. It teaches no task: link to the how-to guides for the steps.

The specification is the authority on every rule, so an explanation links each criterion that it discusses rather than restating it, and words the rule only as far as the argument needs. Examples run, as on every page: each file under a caption of its name in bold code, and each run of `tramlines` in a `console` block with its output.

The `description` says, in one sentence, what the explanation clarifies, and `order` places it among the explanations, smallest first.

# ${title}

Open with the question that the explanation answers, and a short answer to it. The subsections then make the argument, one idea each, under headings of your own.

## See also

Link at least one criterion of the specification that the page explains, with a few words on what it states, then the guides that apply those criteria. Each item is a link.
