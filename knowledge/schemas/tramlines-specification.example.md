---
type: TramlinesSpecification
id: tramlines-spec
title: tramlines core specification
description: The grammar of a schema, how the engine reads a schema, and how it checks a plain-text document against one and reports what it finds.
version: "0.1"
status: draft
---

# tramlines core specification

This specification defines tramlines: the grammar that a schema uses, and how the engine checks a document against a schema, whatever the format of the document.

This first version checks plain-text documents of one heading level, such as release notes and meeting minutes. The markdown specification adds the headings, lists, and tables of the first full format. The host, not the engine, finds the files on disk and decides which schema governs each one.

## About this specification

Each normative rule of this specification is an EARS criterion, keyed `TL_n`.

## 1. Terminology

- <a id="engine"></a>`engine` - The library that reads a grammar and a schema, and checks a document against the schema.
- <a id="grammar"></a>`grammar` - The vocabulary of a schema: the core grammar, with one format grammar and any host extensions laid on it.
- <a id="core-grammar"></a>`core grammar` - The grammar file that every format shares, which declares the keys of a schema that apply to any document.
- <a id="format-grammar"></a>`format grammar` - The grammar file of one format, which adds the keys that only the documents of that format need.
- <a id="host-extension"></a>`host extension` - A grammar file of a host, which adds keys to a format grammar and removes none.
- <a id="host"></a>`host` - The program that embeds the engine, chooses the schema of each document, and answers what lies outside the document.
- <a id="command"></a>`command` - The program `tramlines`, a host that checks the files named on its command line.
- <a id="finding"></a>`finding` - One failure of a rule, with its file, its line, its severity, and the key of the criterion that it breaks.

## 2. Grammars

The engine builds the grammar of a format in layers. The core grammar comes first, the format grammar lays its keys on top, and each host extension adds the keys of its host last. No layer takes a key away, so a schema that passes one host's grammar passes the grammar of every host of the same format.

- <a id="tl_1"></a>TL_1 [ubiquitous]: the engine SHALL read the core grammar before any format grammar.
- <a id="tl_2"></a>TL_2 [unwanted]: IF a format grammar declares a key that the core grammar already declares, THEN the engine SHALL report an error on the format grammar.
- <a id="tl_3"></a>TL_3 [unwanted]: IF a host extension removes a key of its format grammar, THEN the engine SHALL report an error on the host extension.
- <a id="tl_4"></a>TL_4 [invariant]: FOR ANY order in which a host passes its extensions, the grammar SHALL declare the same keys.

## 3. Schemas

A schema is a YAML map in the vocabulary of the grammar. It is strict: the engine requires what the schema declares and refuses what it leaves out, so a writer learns of a stray section at once rather than after a release.

- <a id="tl_5"></a>TL_5 [ubiquitous]: the engine SHALL check a schema against the grammar before any document that the schema governs.
- <a id="tl_6"></a>TL_6 [unwanted]: IF a schema holds a key that the grammar doesn't declare, THEN the engine SHALL report an error that names the key.
- <a id="tl_7"></a>TL_7 [unwanted]: IF a schema holds a YAML anchor, an alias, or a tag, THEN the engine SHALL report an error on the schema.

## 4. Shapes and types

A shape is the required form of the text of one unit, in one of three forms:

- `text` - The exact text of the unit.
- `template` - A text with typed holes, such as `${:int}`, where the unit can vary.
- `pattern` - A regular expression that the whole text of the unit matches.

A type names what a hole of a template matches: a regular expression, or a list of choices. The engine declares a few types of its own, such as `int` and `slug`, and a schema declares the rest.

- <a id="tl_8"></a>TL_8 [ubiquitous]: the engine SHALL compare a shape with the text of a unit in which each run of whitespace reads as one space.
- <a id="tl_9"></a>TL_9 [unwanted]: IF a template names a type that no registry declares, THEN the engine SHALL report an error on the schema.

## 5. Formats

A format gives a shape a name, so that the rules of many schemas can share it. Each format keeps one example of its own, a line of its shape, which a finding quotes when no complete example shows the rule.

- <a id="tl_10"></a>TL_10 [event]: WHEN a rule binds a format, the engine SHALL check the unit against the shape of the format.
- <a id="tl_11"></a>TL_11 [unwanted]: IF the example of a format doesn't match its shape, THEN the engine SHALL report an error on the format.
- <a id="tl_12"></a>TL_12 [optional]: WHERE a format declares variants, the engine SHALL accept a unit that matches any one of them.

## 6. Frontmatter and lifecycle

A lifecycle names the frontmatter keys whose values place a document in its states. Each key is one dimension, with the states that it can take:

```yaml
lifecycle:
  - key: state
    states: [draft, published]
```

- <a id="tl_13"></a>TL_13 [state]: WHILE a document has no frontmatter, the engine SHALL read each dimension of its lifecycle as unset.
- <a id="tl_14"></a>TL_14 [unwanted]: IF a document gives a lifecycle key a state that the key doesn't list, THEN the engine SHALL report an error on the key.
- <a id="tl_15"></a>TL_15 [optional]: WHERE a rule declares `only`, the engine SHALL apply the rule at the states that `only` names alone.

## 7. Examples and guidance

A schema shows its type through complete examples, one for each combination of its states, and gives its advice in one document of guidance. The host reads both from files beside the schema and passes their texts to the engine, which reads no files of its own.

- <a id="tl_16"></a>TL_16 [event]: WHEN a host passes the examples of a schema, the engine SHALL check each one as a document at the states in its frontmatter.
- <a id="tl_17"></a>TL_17 [unwanted]: IF a combination of states has no example, THEN the engine SHALL report an error on the schema that names the combination.
- <a id="tl_18"></a>TL_18 [complex]: WHILE a schema has guidance, IF a section of the schema has no heading in the guidance, THEN the engine SHALL report an error on the guidance.

## 8. Findings

A finding names its file, its line, its severity, and the key of the criterion that it breaks, so that a reader can look the key up in the error reference. The findings on a schema come before those on the documents that it governs.

- <a id="tl_19"></a>TL_19 [ubiquitous]: the engine SHALL give each finding the key of the criterion that it breaks.
- <a id="tl_20"></a>TL_20 [complex]: WHILE a schema has errors, WHEN a host asks for the check of a document, the engine SHALL report the errors of the schema in place of the check.

## 9. Repairs

A repair is an edit of whole lines of a document as the engine read it. The engine repairs only what the schema and the frontmatter decide, such as a fixed text that a writer mistyped, and leaves everything else to the writer.

- <a id="tl_21"></a>TL_21 [idempotent]: FOR ANY document, the engine SHALL find nothing to repair in the text that its repair writes.
- <a id="tl_22"></a>TL_22 [unwanted]: IF two repairs edit the same line, THEN the engine SHALL apply neither repair.

## 10. The command

The command `tramlines validate` checks each document that its command line names against one schema, as a host that knows nothing beyond the files:

```sh
tramlines validate --schema minutes.yaml 2026-03-04.txt
```

- <a id="tl_23"></a>TL_23 [ubiquitous]: the command SHALL print each finding on a line of its own, then the count of the errors and the warnings.
- <a id="tl_24"></a>TL_24 [event]: WHEN a run finds an error, the command SHALL exit with the code 1.
- <a id="tl_25"></a>TL_25 [unwanted]: IF a file that the command line names doesn't exist, THEN the command SHALL exit with the code 2.
