---
type: Schema
id: schema-tramlines-md-specification
title: tramlines-md specification schema
description: The one document that specifies the markdown format of tramlines, with its rules as EARS criteria keyed TLMD_n and its fixed texts in this schema.
---

```yaml
line-limit: 0
labels: [human, agent]

frontmatter:
  type:
    const: TramlinesMdSpecification
  id:
    const: tramlines-md-spec
  title:
    const: tramlines-md markdown format specification
  description: {}
  version:
    template: "${:int}.${:int}"
  status:
    enum: [draft, stable]

types:
  tlmd-rule-id: 'TLMD_\d+'
  tlmd-subject:
    - engine
    - host
  tlmd-property:
    - invariant
    - equivalent
    - idempotent

formats:
  tlmd-criterion:
    key: id
    variants:
      ubiquitous:
        template: "${id:tlmd-rule-id} [ubiquitous]: the ${:tlmd-subject} SHALL ${}."
        example: "TLMD_1 [ubiquitous]: the engine SHALL read a schema before any document that it governs."
      event:
        template: "${id:tlmd-rule-id} [event]: WHEN ${}, the ${:tlmd-subject} SHALL ${}."
        example: "TLMD_2 [event]: WHEN a schema names a format, the engine SHALL resolve the format through the registries."
      state:
        template: "${id:tlmd-rule-id} [state]: WHILE ${}, the ${:tlmd-subject} SHALL ${}."
        example: "TLMD_3 [state]: WHILE a document has no frontmatter, the engine SHALL read its states as empty."
      unwanted:
        template: "${id:tlmd-rule-id} [unwanted]: IF ${}, THEN the ${:tlmd-subject} SHALL ${}."
        example: "TLMD_4 [unwanted]: IF a schema contains a YAML tag, THEN the engine SHALL report a finding on the schema."
      optional:
        template: "${id:tlmd-rule-id} [optional]: WHERE ${}, the ${:tlmd-subject} SHALL ${}."
        example: "TLMD_5 [optional]: WHERE a rule declares `only`, the engine SHALL apply the rule only in those states."
      complex-event:
        template: "${id:tlmd-rule-id} [complex]: WHILE ${}, WHEN ${}, the ${:tlmd-subject} SHALL ${}."
        example: "TLMD_6 [complex]: WHILE a rule is gated, WHEN a document is at a state outside the gate, the engine SHALL skip the rule."
      complex-unwanted:
        template: "${id:tlmd-rule-id} [complex]: WHILE ${}, IF ${}, THEN the ${:tlmd-subject} SHALL ${}."
        example: "TLMD_7 [complex]: WHILE a document has frontmatter, IF a required key has no value, THEN the engine SHALL report a finding on the document."
      property:
        template: "${id:tlmd-rule-id} [${:tlmd-property}]: FOR ANY ${}, the ${:tlmd-subject} SHALL ${}."
        example: "TLMD_8 [invariant]: FOR ANY line, the engine SHALL report a span that is a substring of the line."
    prohibited-patterns:
      - pattern: '\bSHALL\b.*\b(and|or|but)\s+((it|then|also)\s+)?([Ss]hould|[Mm]ust|[Ww]ill|[Mm]ay|[Mm]ight|[Cc]an)\b'
        message: "A criterion joins no weaker requirement to its response, such as `and may` or `or should`: its one requirement is the SHALL."
      - pattern: '\bSHALL\b.*\bSHALL\b'
        message: "A criterion holds one SHALL."
      - pattern: '\b([Ff]ast|[Qq]uickly|[Ee]asy|[Ee]asily|[Uu]ser-friendly|[Aa]ppropriate|[Aa]s needed)\b'
        message: "A criterion uses no vague word, such as fast, easy, appropriate, or as needed."
      - pattern: '\betc\.'
        message: "A criterion ends no list with etc."
      - pattern: "and/or"
        message: "A criterion uses no and/or."
      - pattern: '\bSHALL (NOT )?be (\w+ed|\w+[^p\W]en|\w+wn|sent|kept|built|left|lost|made|read|set|put|held|told|found|sold|run|done|shut|meant|spent|paid|laid|said|brought|bought|caught|taught|thought)\b'
        message: "A criterion states its response in the active voice."

sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        rules:
          - text: "This specification defines tramlines-md: the markdown format of tramlines, what a schema specifies about the body of a markdown document, and how the engine checks it."
            rule-id: opening-sentence
            max:
              {
                hard: 1,
                when-at-limit: "Give each further sentence of the opening as a paragraph of its own after this one.",
              }
          - pattern: "."
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
  - heading: About this specification
    level: 2
    blocks:
      - kind: prose
        max:
          {
            hard: 1,
            when-at-limit: "Explain any further point of reading in the section Terminology.",
          }
        each:
          text: "Each normative rule of this specification is an EARS criterion, keyed `TLMD_n`."
  - heading: "1. Terminology"
    level: 2
    rule-id: section-1
    blocks:
      - kind: bullet-list
        each:
          template: "`${name}` - ${}"
          key: name
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
  - heading: "2. Documents"
    level: 2
    rule-id: section-2
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: tlmd-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "3. Dialect and markers"
    level: 2
    rule-id: section-3
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: tlmd-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "4. Sections and headings"
    level: 2
    rule-id: section-4
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: tlmd-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "5. Blocks"
    level: 2
    rule-id: section-5
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: tlmd-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "6. Units and lines"
    level: 2
    rule-id: section-6
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: tlmd-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "7. Keys and anchors"
    level: 2
    rule-id: section-7
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: tlmd-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "8. Checking"
    level: 2
    rule-id: section-8
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: tlmd-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "9. Examples and the skeleton"
    level: 2
    rule-id: section-9
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: tlmd-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "10. Repairs"
    level: 2
    rule-id: section-10
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: tlmd-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "11. Labels"
    level: 2
    rule-id: section-11
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: tlmd-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
```

The markdown specification is the one document of this type. It says what the engine does with a markdown document beyond what the core specification already defines for every format: how it reads the body, what a schema can say about headings, blocks, and units, and how the engine writes keys, anchors, skeletons, and repairs. People who change the markdown library read it to learn what the code has to do, the tests cite its criteria, and the error reference explains each finding by the criterion that it breaks.

Each rule is an EARS criterion in a list item, keyed `TLMD_n`. A new criterion takes the next free number, and a removed criterion's number is never used again, because the code, the tests, the error reference, and closed issues cite the keys. Every criterion has the engine or the host as its subject, the part that has to conform, so a rule about a document or a schema says what the engine does when it meets one. Give each criterion one SHALL, in the active voice, without vague words such as fast or appropriate; the schema refuses each of these, and its message says why.

Everything outside a criterion is informative. A paragraph explains why a rule exists or how several rules fit together, and uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement. Leave a rule that every format shares to the core specification, and link to it rather than restate it. The document has no tables: where you need one, write a named list instead, with each item giving a name in backticks, a hyphen, and what the name means.

Set `version` to the version of the format that the specification defines, and `status` to `draft` while that version is open to change, then to `stable` once it is fixed. The `description` says what the specification defines.

# ${title}

The opening sentence is fixed. Follow it with a paragraph that says what the core specification defines and what this one adds, with a link to the core specification.

## About this specification

The section holds its fixed sentence and nothing else. Explain any other point about reading the document in section 1.

## 1. Terminology

Define one term in each item: its name in backticks, a hyphen, and what it is. Define only the terms that a markdown document adds, such as section, block, unit, and position, and leave the terms of every format to the core specification.

## 2. Documents

Sections 2 to 11 all take the same blocks, in any order: criteria, informative paragraphs, named lists, and code blocks. Introduce each list with a sentence that says what it holds, and put a paragraph or a code block between two lists, because two lists in a row read as one. A code block shows a rule at work, such as a few lines of markdown and how the engine reads them, and adds no rule of its own.

This section covers how the engine splits a markdown text into its frontmatter and its body, and which dialect of markdown it reads.

## 3. Dialect and markers

This section covers the markers that the engine reads in HTML comments, and the markers that a host adds through its dialect.

## 4. Sections and headings

This section covers how a schema lists the headings of a document, how sections nest and repeat, and how the engine matches a heading to its section.

## 5. Blocks

This section covers the kinds of block, how the positions of a section claim the blocks under its heading, and the rules of each kind.

## 6. Units and lines

This section covers the unit rules that shape a paragraph, an item, or a row, and the line rules of a code or HTML block.

## 7. Keys and anchors

This section covers how a rule captures a key, how the engine derives and checks keys, and the anchor that it writes for each key.

## 8. Checking

This section covers the order in which the engine checks a document at its states, and how it limits and bans text.

## 9. Examples and the skeleton

This section covers how the engine checks the complete examples and the guidance of a markdown schema, and how it derives the skeleton of a new document.

## 10. Repairs

This section covers what the engine repairs in a markdown document, and how it writes a repair so that a second run finds nothing to repair.

## 11. Labels

This section covers the labels that mark a unit, such as who wrote it, and how the engine checks and rewrites their words.
