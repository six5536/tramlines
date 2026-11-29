---
type: ErrorReference
id: errors-lines-and-pairings
title: "Errors: lines and pairings"
description: The errors that tramlines reports for the lines of a code block and for rules that pair one unit with each key of another rule, and how to fix each one.
order: 61
---

# Errors: lines and pairings

These errors come from two kinds of rule. The `lines` rules check each line of a code block. The pairing rules pair a unit, or a section, with each key of another rule. Sections 4 and 6 of the Markdown specification define them, with the other rules for sections, units, and lines.

## TLMD_87

A line of a code block matches none of the `lines` rules of its block ([TLMD_87][sokf:tramlines:tramlines-md-spec#tlmd_87]).

### Message

```text
<file>:<line>: error[TLMD_87]: `<line>` matches no rule of the fence; the nearest <failure>[; a line of this kind reads `<example>`] (schema <id>, <place of the rule>)
<file>:<line>: error[TLMD_87]: `<line>` matches no rule of the fence[; a line of this kind reads `<example>`, or reads `<example>`] (schema <id>, <place of the rule>)
<file>:<line>: error[TLMD_87]: `<line>` matches no rule of the fence (schema <id>, <place of the rule>)
```

### Cause

The unit rule of a code block declares `lines`, a grammar for the lines of the block. None of its rules with a shape matches this line, in whole or in part. The engine skips blank lines and ignores the indent of each line. When a line partly matches a rule, the engine reports `TLMD_57` instead. As for [TLMD_53][sokf:errors-units#tlmd_53], the message names the rule one of whose lines in the complete examples begins as the line does for longest, or else quotes a line of each rule that begins as it does for as long.

### Fix

Change the line in the document so that a rule matches it, or remove the line. If the block can contain lines of this kind, add a rule for them under `lines` in the schema, or set `lines-open: true` on the rule that declares `lines`.

### Example

This schema accepts lines of the form `name=value`, and the document contains a comment line:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Config
    level: 1
    blocks:
      - kind: code
        lang: text
        each:
          lines:
            - { template: "${:word}=${}" }
```

**`note.example.md`**

````markdown
# Config

```text
port=80
```
````

**`note.md`**

````markdown
# Config

```text
port=80
# the default
```
````

```console
$ tramlines validate --schema note.yaml note.md
note.md:5: error[TLMD_87]: `# the default` matches no rule of the fence; a line of this kind reads `port=80` (schema note, section "Config" block 1)
1 error, 0 warnings
[exit 1]
```

Remove the comment:

**`note.md`**

````markdown
# Config

```text
port=80
```
````

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TLMD_90

A unit rule declares `lines` under a block that isn't a code block or an HTML block, or a line rule declares `lines` of its own ([TLMD_90][sokf:tramlines:tramlines-md-spec#tlmd_90]).

### Message

```text
<file>:<line>: error[TLMD_90]: `lines` applies to a `code` or `html` block, not a `<kind>` block
<file>:<line>: error[TLMD_90]: `lines` on a rule under `lines`
```

### Cause

The error is on the schema. Only a code block or an HTML block contains raw lines for `lines` to check. The first message reports that a unit rule under a block of another kind declares `lines`. The second reports that a rule under `lines` declares `lines` again.

### Fix

In the schema, describe the units of the block with a shape, such as `template` or `pattern`, in place of `lines`. If the block contains raw lines, make it a `code` block with a `lang`. Under `lines`, remove the inner `lines`, and give the line rule a shape.

### Example

This schema declares `lines` on the paragraphs of a blockquote, so the run reports the error on the schema:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Config
    level: 1
    blocks:
      - kind: blockquote
        each:
          lines:
            - { template: "${:word}=${}" }
```

**`note.md`**

```markdown
# Config

> port=80
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:8: error[TLMD_90]: `lines` applies to a `code` or `html` block, not a `blockquote` block
1 error, 0 warnings
[exit 1]
```

Give each paragraph a template in place of `lines`:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Config
    level: 1
    blocks:
      - kind: blockquote
        each: { template: "${:word}=${}" }
```

**`note.example.md`**

```markdown
# Config

> port=80
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TLMD_95

A rule pairs a unit or a section with each key that another rule captures, and one of those keys has no unit or section ([TLMD_95][sokf:tramlines:tramlines-md-spec#tlmd_95]).

### Message

```text
<file>:<line>: error[TLMD_95]: no <unit> names key `<key>` of set `<set>` (schema <id>, <place of the rule>)
<file>:<line>: error[TLMD_95]: no `<section>` section for key `<key>` (schema <id>, <place of the rule>)
```

### Cause

A unit rule or a section declares `for-each-key-of`, which names a set of keys by the `rule-id` of a section or a block, or by a `key-of`. The engine expects one unit or section for each key of the set, and the document contains none for this key. A key of a line of a fence, which reads as written, and a key of prose are one key where they show the same text as prose, so the item `a*b* - One.` names the key `a*b*` of a line of a fence, and so does `ab - One.` ([TLMD_287][sokf:tramlines:tramlines-md-spec#tlmd_287]). The error is on the line that captures the key. Where the section declares a `parent`, the engine checks each occurrence of the parent on its own, and ends the message with ``under `<parent heading>` ``.

### Fix

Add to the document a unit or a section that names the key, or remove the key from the rule that captures it.

### Example

This schema pairs each item of the numbered list with a tool of the bullet list, and the document describes `hammer` but not `saw`:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Tools
    level: 1
    blocks:
      - kind: bullet-list
        rule-id: tools
        each: { template: "${name:word}", key: name }
      - kind: numbered-list
        each:
          template: "${name:word}: ${}"
          key: name
          for-each-key-of: tools
```

**`note.example.md`**

```markdown
# Tools

- <a id="hammer"></a>hammer
- <a id="saw"></a>saw

1. hammer: drives nails
2. saw: cuts wood
```

**`note.md`**

```markdown
# Tools

- <a id="hammer"></a>hammer
- <a id="saw"></a>saw

1. hammer: drives nails
```

```console
$ tramlines validate --schema note.yaml note.md
note.md:4: error[TLMD_95]: no item names key `saw` of set `tools` (schema note, section "Tools")
1 error, 0 warnings
[exit 1]
```

Describe `saw`:

**`note.md`**

```markdown
# Tools

- <a id="hammer"></a>hammer
- <a id="saw"></a>saw

1. hammer: drives nails
2. saw: cuts wood
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TLMD_96

A unit or a section names a key that its paired rule doesn't capture ([TLMD_96][sokf:tramlines:tramlines-md-spec#tlmd_96]).

### Message

```text
<file>:<line>: error[TLMD_96]: key `<key>` is not a key of set `<set>` (schema <id>, <place of the rule>)
<file>:<line>: error[TLMD_96]: section names key `<key>`, which is not a key of set `<set>` (schema <id>, <place of the rule>)
```

### Cause

A unit rule or a section declares `for-each-key-of`, which names a set of keys by the `rule-id` of a section or a block, or by a `key-of`. The unit or section captures a key that the set doesn't hold in the same scope. Where the section declares a `parent`, the scope is one occurrence of the parent, and the message ends with ``under `<parent heading>` ``.

### Fix

Change the key in the document to one that the named set holds, add the key to a rule that the set takes its keys from, or remove the unit or section.

### Example

The schema is the same as in the `TLMD_95` example. This document describes `drill`, which isn't in the list of tools. A paired item refers to a key, so `drill` needs no anchor:

**`note.md`**

```markdown
# Tools

- <a id="hammer"></a>hammer

1. hammer: drives nails
2. drill: makes holes
```

```console
$ tramlines validate --schema note.yaml note.md
note.md:6: error[TLMD_96]: key `drill` is not a key of set `tools` (schema note, section "Tools")
1 error, 0 warnings
[exit 1]
```

Remove `drill`:

**`note.md`**

```markdown
# Tools

- <a id="hammer"></a>hammer

1. hammer: drives nails
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TLMD_98

A section or a unit rule declares `for-each-key-of`, but it captures no key of its own ([TLMD_98][sokf:tramlines:tramlines-md-spec#tlmd_98]).

### Message

```text
<file>:<line>: error[TLMD_98]: `for-each-key-of` on a rule that captures no key: declare `key`, or bind a `format` that declares one
<file>:<line>: error[TLMD_98]: `for-each-key-of` on a section whose heading declares no `key`
```

### Cause

The error is on the schema. A pairing matches each key that the pairing rule captures with a key of the named rule. The pairing rule must therefore capture a key of its own. Here, the unit rule or the heading with `for-each-key-of` declares no `key`, and binds no `format` that declares one.

### Fix

In the schema, add `key` to the pairing unit rule or heading, with the name of the hole that holds the key. Or bind a `format` that declares a key.

### Example

This schema pairs the numbered list with the tools, but the rule of the numbered list declares no `key`, so the run reports the error on the schema:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Tools
    level: 1
    blocks:
      - kind: bullet-list
        rule-id: tools
        each: { template: "${name:word}", key: name }
      - kind: numbered-list
        each:
          template: "${name:word}: ${}"
          for-each-key-of: tools
```

The document is the fixed document from the `TLMD_96` example:

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:11: error[TLMD_98]: `for-each-key-of` on a rule that captures no key: declare `key`, or bind a `format` that declares one
1 error, 0 warnings
[exit 1]
```

Add `key`:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Tools
    level: 1
    blocks:
      - kind: bullet-list
        rule-id: tools
        each: { template: "${name:word}", key: name }
      - kind: numbered-list
        each:
          template: "${name:word}: ${}"
          key: name
          for-each-key-of: tools
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TLMD_167

The `for-each-key-of` of a section or a unit rule names no section, block, or `key-of` that holds a key, or names the `rule-id` of a unit rule, which holds none ([TLMD_167][sokf:tramlines:tramlines-md-spec#tlmd_167]).

### Message

```text
<file>:<line>: error[TLMD_167]: `for-each-key-of` names no set `<set>`
<file>:<line>: error[TLMD_167]: `for-each-key-of` names set `<set>`, which holds no key
<file>:<line>: error[TLMD_167]: `for-each-key-of` names `<rule-id>`, the `rule-id` of a unit rule, which holds no key: declare `key-of: <rule-id>` on each rule whose keys it means, or name the `key-of` that the rule declares
```

### Cause

The error is on the schema. A pairing matches its keys with the keys filed under the name that `for-each-key-of` holds: the `rule-id` of a section or a block, or the `key-of` of a unit rule. No section or block declares that `rule-id` and no rule declares that `key-of`, or no key is filed under the name. A unit rule's own `rule-id` only names the rule, so a pairing can't name it.

### Fix

In the schema, set `for-each-key-of` to the `rule-id` of a section or a block that holds a key, or add `key` to a rule whose keys are filed under the name. Where it names the `rule-id` of a unit rule, give that rule `key-of` with the same name.

### Example

This schema pairs the numbered list with `tool`, but the bullet list declares the `rule-id` `tools`:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Tools
    level: 1
    blocks:
      - kind: bullet-list
        rule-id: tools
        each: { template: "${name:word}", key: name }
      - kind: numbered-list
        each:
          template: "${name:word}: ${}"
          key: name
          for-each-key-of: tool
```

The document is the fixed document from the `TLMD_96` example:

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:11: error[TLMD_167]: `for-each-key-of` names no set `tool`
1 error, 0 warnings
[exit 1]
```

Name the rule by its `rule-id`:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Tools
    level: 1
    blocks:
      - kind: bullet-list
        rule-id: tools
        each: { template: "${name:word}", key: name }
      - kind: numbered-list
        each:
          template: "${name:word}: ${}"
          key: name
          for-each-key-of: tools
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TLMD_237

A unit rule or a line rule declares `key-of`, but it captures no key ([TLMD_237][sokf:tramlines:tramlines-md-spec#tlmd_237]).

### Message

```text
<file>:<line>: error[TLMD_237]: `key-of` on a rule that captures no key: declare `key`, or bind a `format` that declares one
```

### Cause

The error is on the schema. `key-of` names the set that the keys of the rule belong to, so a rule with `key-of` needs a key to file there.

### Fix

In the schema, add `key` to the rule, or bind a `format` that declares a key. If the rule needs no key, remove `key-of`.

### Example

This schema files the tools of a list under `tools`, but its rule captures no key:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Tools
    level: 1
    blocks:
      - kind: bullet-list
        each: { pattern: "^[a-z]+$", key-of: tools }
```

**`note.md`**

```markdown
# Tools

- hammer
```

```console
$ tramlines validate --schema note.yaml note.md
note.yaml:7: error[TLMD_237]: `key-of` on a rule that captures no key: declare `key`, or bind a `format` that declares one
1 error, 0 warnings
[exit 1]
```

Capture the tool as the key:

**`note.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Tools
    level: 1
    blocks:
      - kind: bullet-list
        each: { pattern: "^(?P<tool>[a-z]+)$", key: tool, key-of: tools }
```

**`note.example.md`**

```markdown
# Tools

- <a id="hammer"></a>hammer
```

**`note.md`**

```markdown
# Tools

- <a id="hammer"></a>hammer
```

```console
$ tramlines validate --schema note.yaml note.md
0 errors, 0 warnings
```

## TLMD_29

Two sections, or two units, paired with one rule share a key ([TLMD_29][sokf:tramlines:tramlines-md-spec#tlmd_29]).

### Message

```text
<file>:<line>: error[TLMD_29]: key `<key>` is captured more than once; it was first captured at line <line> (schema <id>, <place of the rule>)
```

### Cause

A section or a unit rule sets `for-each-key-of`, so the document must contain one section or unit for each key that the named rule captures. The document contains two with the same key, in one scope. A heading can repeat although its section doesn't declare `repeat`. If the body of the repeated heading captures a key that the first body captured, the command reports the key with the heading, as [TLMD_151][sokf:errors-sections#tlmd_151].

### Fix

Remove the second section from the document, or merge it into the first one.

### Example

In this schema, a notes section follows for each part in the list:

**`bike.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Parts
    level: 1
    blocks:
      - kind: bullet-list
        rule-id: parts
        each:
          template: "${name:slug}"
          key: name
  - heading: { template: "${name:slug} notes", key: name }
    level: 2
    repeat: true
    for-each-key-of: parts
    blocks: []
```

**`bike.example.md`**

```markdown
# Parts

- wheel
- brake

## <a id="wheel"></a>wheel notes

## <a id="brake"></a>brake notes
```

This document contains two sections for `wheel`:

**`bike.md`**

```markdown
# Parts

- wheel
- brake

## <a id="wheel"></a>wheel notes

## <a id="brake"></a>brake notes

## wheel notes
```

```console
$ tramlines validate --schema bike.yaml bike.md
bike.md:10: error[TLMD_29]: key `wheel` is captured more than once; it was first captured at line 6 (schema bike, section "${name:slug} notes")
1 error, 0 warnings
[exit 1]
```

Remove the second section:

**`bike.md`**

```markdown
# Parts

- wheel
- brake

## <a id="wheel"></a>wheel notes

## <a id="brake"></a>brake notes
```

```console
$ tramlines validate --schema bike.yaml bike.md
0 errors, 0 warnings
```

<!-- sokf:links -->

[sokf:errors-sections#tlmd_151]: /docs/reference/errors-sections.md#tlmd_151
[sokf:errors-units#tlmd_53]: /docs/reference/errors-units.md#tlmd_53
[sokf:tramlines:tramlines-md-spec#tlmd_167]: /knowledge/spec/tramlines-md-spec.md#tlmd_167
[sokf:tramlines:tramlines-md-spec#tlmd_237]: /knowledge/spec/tramlines-md-spec.md#tlmd_237
[sokf:tramlines:tramlines-md-spec#tlmd_287]: /knowledge/spec/tramlines-md-spec.md#tlmd_287
[sokf:tramlines:tramlines-md-spec#tlmd_29]: /knowledge/spec/tramlines-md-spec.md#tlmd_29
[sokf:tramlines:tramlines-md-spec#tlmd_87]: /knowledge/spec/tramlines-md-spec.md#tlmd_87
[sokf:tramlines:tramlines-md-spec#tlmd_90]: /knowledge/spec/tramlines-md-spec.md#tlmd_90
[sokf:tramlines:tramlines-md-spec#tlmd_95]: /knowledge/spec/tramlines-md-spec.md#tlmd_95
[sokf:tramlines:tramlines-md-spec#tlmd_96]: /knowledge/spec/tramlines-md-spec.md#tlmd_96
[sokf:tramlines:tramlines-md-spec#tlmd_98]: /knowledge/spec/tramlines-md-spec.md#tlmd_98
