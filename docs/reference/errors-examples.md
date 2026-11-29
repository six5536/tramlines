---
type: ErrorReference
id: errors-examples
title: "Errors: examples"
description: The errors that tramlines reports for the example of a format of a schema, and for a document under the deprecated `examples`.
order: 21
---

# Errors: examples

These errors come from the examples that a schema itself holds: the example of each format, and the documents under the deprecated key `examples`. Section 7 of the core specification defines them. A rule of a schema holds no example of its own, so a schema that still gives one fails with [TL_12][sokf:errors-schema#tl_12]. [Errors: complete examples][sokf:errors-example-files] lists the errors for the complete examples in the files beside a schema.

## TL_65

The `example` of a format fails the shape, the prohibited patterns, or the key of that format ([TL_65][sokf:tramlines:tramlines-spec#tl_65]).

### Message

```text
<file>:<line>: error[TL_65]: the example `<example>` of format `<name>` <reason>
<file>:<line>: error[TL_65]: the example `<example>` of variant `<variant>` of format `<name>` does not match its own variant: it <reason>
<file>:<line>: error[TL_65]: the example `<example>` of format `<name>` (<layer>) <reason>
```

### Cause

The command checks the example of each format that the schema can use against that format: its shape, its bans, and its key. An example that matches the shape of a format with a key, but captures none, fails too. The command checks the example of a variant against that variant. For a format of a formats file that you pass with `--formats`, the command reports the error on that file, at the line of the format. The message with `(<layer>)` names a format that a program adds when it uses tramlines as a library. The program reports that error on the first line of the schema.

### Fix

In the schema or the formats file that defines the format, change the example so that the format accepts it, or correct the format if the example shows what you meant.

### Example

The template of this format starts with `TODO`, and its example doesn't:

**`tasks.yaml`**

```yaml
line-limit: 0
formats:
  task:
    template: "TODO ${}"
    example: buy milk
sections:
  - heading: Tasks
    level: 1
    blocks:
      - kind: bullet-list
        each:
          format: task
```

**`tasks.example.md`**

```markdown
# Tasks

- TODO buy milk
```

**`tasks.md`**

```markdown
# Tasks

- TODO buy milk
```

```console
$ tramlines validate --schema tasks.yaml tasks.md
tasks.yaml:4: error[TL_65]: the example `buy milk` of format `task` fails at column 1: expected `TODO `, found `buy milk`
1 error, 0 warnings
[exit 1]
```

Make the example match the template:

**`tasks.yaml`**

```yaml
line-limit: 0
formats:
  task:
    template: "TODO ${}"
    example: TODO buy milk
sections:
  - heading: Tasks
    level: 1
    blocks:
      - kind: bullet-list
        each:
          format: task
```

```console
$ tramlines validate --schema tasks.yaml tasks.md
0 errors, 0 warnings
```

## TL_69

A document in the `examples` of the schema fails the schema ([TL_69][sokf:tramlines:tramlines-spec#tl_69]).

### Message

```text
<file>:<line>: error[TL_69]: example <n> fails: line <line>: [<KEY>] <message>
<file>:<line>: error[TL_69]: example <n> fails: [<KEY>] <message>
```

### Cause

The key `examples` is deprecated, and the command warns of it ([TL_147][sokf:errors-example-files#tl_147]), but it still checks each entry of `examples` as a complete document at its own states, with no markers. The message names the number of the example, and the key and message of the error that the document raises. When the error has a line, the message also names the line of the example document that fails. Look up that key to find the rule that the line breaks.

### Fix

Change the schema. Correct the example document so that the schema accepts it, or correct the schema if the example shows what you meant. Better still, move the document into a file of its own beside the schema, as [TL_147][sokf:errors-example-files#tl_147] shows.

### Example

The example document of this schema contains an item without `TODO`:

**`tasks.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Tasks
    level: 1
    blocks:
      - kind: bullet-list
        each:
          template: "TODO ${}"
examples:
  - document: |
      # Tasks

      - buy milk
```

**`tasks.md`**

```markdown
# Tasks

- TODO buy milk
```

```console
$ tramlines validate --schema tasks.yaml tasks.md
tasks.yaml:10: error[TL_69]: example 1 fails: line 3: [TL_74] `buy milk` fails at column 1: expected `TODO `, found `buy milk` (schema tasks, section "Tasks" block 1)
1 error, 1 warning
[exit 1]
```

Correct the example document:

**`tasks.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Tasks
    level: 1
    blocks:
      - kind: bullet-list
        each:
          template: "TODO ${}"
examples:
  - document: |
      # Tasks

      - TODO buy milk
```

```console
$ tramlines validate --schema tasks.yaml tasks.md
0 errors, 1 warning
```

<!-- sokf:links -->

[sokf:errors-example-files]: /docs/reference/errors-example-files.md
[sokf:errors-example-files#tl_147]: /docs/reference/errors-example-files.md#tl_147
[sokf:errors-schema#tl_12]: /docs/reference/errors-schema.md#tl_12
[sokf:tramlines:tramlines-spec#tl_65]: /knowledge/spec/tramlines-spec.md#tl_65
[sokf:tramlines:tramlines-spec#tl_69]: /knowledge/spec/tramlines-spec.md#tl_69
