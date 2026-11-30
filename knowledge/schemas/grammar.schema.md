---
type: Schema
id: schema-grammar
title: Grammar schema
description: The sidecar of a grammar file, the usage guide to the grammar it describes.
---

```yaml
line-limit: 0

asset-files: /knowledge/spec/*.grammar.yaml

frontmatter:
  type:
    const: Grammar
  version:
    template: "${:int}.${:int}"

# A section body is free: any of these blocks, in any order, any number
# of times. Every fence has a tag.
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
  - heading: { template: "${n:int}. ${}", key: n }
    level: 2
    repeat: true
    subheadings-open: true
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
      - kind: bullet-list
        optional: true
        repeat: true
      - kind: numbered-list
        optional: true
        repeat: true
      - kind: blockquote
        optional: true
        repeat: true
      - { kind: table, optional: true, repeat: true, columns: [], columns-open: true }
      - kind: code
        optional: true
        repeat: true
        lang: any
```

A grammar's sidecar is the usage guide to one grammar file in `knowledge/spec/`, such as the core grammar or the markdown grammar. The grammar is YAML that the build embeds, and the specifications define what each of its keys means, so the guide restates neither. It tells a schema author where to learn each part of the grammar, and adds only what neither the specifications nor the user documentation says.

Set `resource` to the grammar file, and `version` to the version that the grammar file declares in its own `version` key, so that a reader can tell whether the guide is current.

# ${title}

The heading is the guide's name, which the title gives. Say in the opening who the guide is for and what it shows, and link the specification that defines the grammar.

## ${n:int}. ${}

Number the sections from 1, because the number is the section's key, and a link cites the section by it. A section takes any mix of paragraphs, lists, quotes, tables, and code blocks, in any order, and every code block names its language, such as `yaml`.
