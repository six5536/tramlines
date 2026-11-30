---
type: Schema
id: schema-tramlines-specification
title: tramlines specification schema
description: The one document that specifies tramlines, with its rules as EARS criteria keyed TL_n and its fixed texts in this schema.
---

```yaml
line-limit: 0
labels: [human, agent]

frontmatter:
  type:
    const: TramlinesSpecification
  id:
    const: tramlines-spec
  title:
    const: tramlines core specification
  description: {}
  version:
    template: "${:int}.${:int}"
  status:
    enum: [draft, stable]

types:
  tl-rule-id: 'TL_\d+'
  tl-subject:
    - engine
    - grammar
    - core grammar
    - format grammar
    - host extension
    - host
    - command
  tl-property:
    - invariant
    - equivalent
    - idempotent

formats:
  tl-criterion:
    key: id
    variants:
      ubiquitous:
        template: "${id:tl-rule-id} [ubiquitous]: the ${:tl-subject} SHALL ${}."
        example: "TL_1 [ubiquitous]: the engine SHALL read a schema before any document that it governs."
      event:
        template: "${id:tl-rule-id} [event]: WHEN ${}, the ${:tl-subject} SHALL ${}."
        example: "TL_2 [event]: WHEN a schema names a format, the engine SHALL resolve the format through the registries."
      state:
        template: "${id:tl-rule-id} [state]: WHILE ${}, the ${:tl-subject} SHALL ${}."
        example: "TL_3 [state]: WHILE a document has no frontmatter, the engine SHALL read its states as empty."
      unwanted:
        template: "${id:tl-rule-id} [unwanted]: IF ${}, THEN the ${:tl-subject} SHALL ${}."
        example: "TL_4 [unwanted]: IF a schema contains a YAML tag, THEN the engine SHALL report a finding on the schema."
      optional:
        template: "${id:tl-rule-id} [optional]: WHERE ${}, the ${:tl-subject} SHALL ${}."
        example: "TL_5 [optional]: WHERE a rule declares `only`, the engine SHALL apply the rule only in those states."
      complex-event:
        template: "${id:tl-rule-id} [complex]: WHILE ${}, WHEN ${}, the ${:tl-subject} SHALL ${}."
        example: "TL_6 [complex]: WHILE a rule is gated, WHEN a document is at a state outside the gate, the engine SHALL skip the rule."
      complex-unwanted:
        template: "${id:tl-rule-id} [complex]: WHILE ${}, IF ${}, THEN the ${:tl-subject} SHALL ${}."
        example: "TL_7 [complex]: WHILE a document has frontmatter, IF a required key has no value, THEN the engine SHALL report a finding on the document."
      property:
        template: "${id:tl-rule-id} [${:tl-property}]: FOR ANY ${}, the ${:tl-subject} SHALL ${}."
        example: "TL_8 [invariant]: FOR ANY line, the engine SHALL report a span that is a substring of the line."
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
          - text: "This specification defines tramlines: the grammar that a schema uses, and how the engine checks a document against a schema, whatever the format of the document."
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
          text: "Each normative rule of this specification is an EARS criterion, keyed `TL_n`."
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
  - heading: "2. Grammars"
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
          - format: tl-criterion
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
  - heading: "3. Schemas"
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
          - format: tl-criterion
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
  - heading: "4. Shapes and types"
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
          - format: tl-criterion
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
  - heading: "5. Formats"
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
          - format: tl-criterion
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
  - heading: "6. Frontmatter and lifecycle"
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
          - format: tl-criterion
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
  - heading: "7. Examples and guidance"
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
          - format: tl-criterion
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
  - heading: "8. Findings"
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
          - format: tl-criterion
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
  - heading: "9. Repairs"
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
          - format: tl-criterion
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
  - heading: "10. The command"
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
          - format: tl-criterion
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

The core specification is the one document of this type, and the authority on the schema language and on how the engine checks a document in any format. People who change the engine read it to learn what the code has to do, the tests cite its criteria, and the error reference explains each finding by the criterion that it breaks. Write every rule so that a test can check it, and every other sentence so that it helps the reader understand the rules.

Each rule is an EARS criterion in a list item, keyed `TL_n`. A new criterion takes the next free number, and a removed criterion's number is never used again, because markers in the code, the tests, the error reference, and closed issues all cite the keys. The subject of a criterion is the part that has to conform, which is one of the terms of section 1 that the schema lists as subjects, such as the engine, the host, or the command. Give the criterion one SHALL, state its response in the active voice, and leave out vague words such as fast or appropriate; the schema refuses each of these, and its message says why.

Everything outside a criterion is informative. A paragraph explains why a rule exists or how several rules fit together, and it uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement. The document has no tables: where you need one, write a named list instead, with each item giving a name in backticks, a hyphen, and what the name means.

Set `version` to the version of the format that the specification defines, and `status` to `draft` while that version is open to change, then to `stable` once it is fixed. The `description` says what the specification defines.

# ${title}

The opening sentence is fixed. Follow it with a paragraph or two that place this specification beside the markdown specification, which defines the first format, and say what the host does rather than the engine.

## About this specification

The section holds its fixed sentence and nothing else. Explain any other point about reading the document in section 1.

## 1. Terminology

Define one term in each item: its name in backticks, a hyphen, and what it is. Every subject of a criterion must be one of these terms, so a new subject needs an item here and an entry in the schema's list of subjects.

## 2. Grammars

Sections 2 to 10 all take the same blocks, in any order: criteria, informative paragraphs, named lists, and code blocks. Introduce each list with a sentence that says what it holds, and put a paragraph or a code block between two lists, because two lists in a row read as one. A code block shows a rule at work and adds no rule of its own.

This section covers the grammar files, from the core grammar to the format grammars and the host extensions, and how the engine lays one on another.

## 3. Schemas

This section covers how the engine reads a schema, what makes a schema strict, and how the engine checks a schema against its grammar before any document.

## 4. Shapes and types

This section covers the three shapes of a unit's text, the types that the holes of a template match, and how the engine compares a shape with a text.

## 5. Formats

This section covers the named formats of a line, their variants and examples, and the layers of the registries in which the engine finds them.

## 6. Frontmatter and lifecycle

This section covers the rules on frontmatter keys, the lifecycle and its states, and the gates that apply a rule in some states only.

## 7. Examples and guidance

This section covers the complete examples beside a schema, the line that a format keeps as its example, and the guidance that a host passes with the schema.

## 8. Findings

This section covers what a finding holds, how the engine words and orders its findings, and what the engine asks its host while it checks.

## 9. Repairs

This section covers the edits that a repair makes, and what the engine may and may not rewrite.

## 10. The command

This section covers `tramlines`, the command that hosts the engine for the files named on its command line: its options, the files it reads beside a schema, its output, and its exit codes.
