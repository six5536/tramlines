---
type: Reference
id: reference-cli
title: The command
description: The subcommands of `tramlines` and their options, the forms of the report, and the exit codes.
order: 10
---

# The command

This page lists the subcommands of `tramlines`, then the options of `tramlines validate`, how it picks the format of a document, the forms of its report, and its exit codes. It ends with `tramlines new`, `tramlines info`, `tramlines completions`, and the JSON Schema of a schema.

## Commands

```console
$ tramlines --help
Checks documents against a tramlines schema

Usage: tramlines <COMMAND>

Commands:
  validate     Check a schema, then each document against it, repairing with --fix
  new          Print a new document from a schema, and its guide on stderr
  info         Print the schema language, or the formats and types a schema sees
  completions  Print a shell completion script to stdout
  help         Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version

Exit codes: 0 no error, 1 errors found, 2 usage error or a file that cannot be read.
Docs: https://six5536.github.io/tramlines/
```

## tramlines validate

`tramlines validate` checks the schema first, then its guidance and the complete examples beside it, then each document against the schema, so that an error in a document can quote a correct line from an example. With no document, it checks the schema alone: its keys, the examples of its formats, the texts that its rules fix, the guidance, and the complete examples.

```console
$ tramlines validate --help
Check a schema, then each document against it, repairing with --fix

Usage: tramlines validate [OPTIONS] --schema <FILE> [DOC]...

Arguments:
  [DOC]...  The documents to check; `-` reads one from standard input. Without a document, the command checks the schema alone

Options:
      --schema <FILE>   The schema file, in YAML
      --formats <FILE>  A file of line formats and types that the schema can use
      --format <NAME>   Read every document in this format, whatever its extension: `md`
      --texts <FILE>    A file of the words of each label, by language
      --fix             Repair the headings and anchors that the schema derives, then check
      --json            One JSON object on stdout instead of text
      --query <EXPR>    A JMESPath expression applied to the JSON object. Requires --json
      --github          GitHub workflow commands on stdout instead of text
      --warnings        List each warning. Default: their count
  -h, --help            Print help
```

- `--schema <FILE>`: the schema. The filename without its extension is the schema id, which each error message includes.
- `--formats <FILE>`: a file with a `registry` map of line formats and an optional `types` map. A format or type that the schema defines replaces one of the same name in this file.
- `--format <NAME>`: the format of every document. Without it, the command picks the format of each document from its extension.
- `--texts <FILE>`: a file of texts, which gives the words of each label, as [The words of a label](#the-words-of-a-label) describes. Pass the file that `tramlines new` takes, so that a document that it starts passes.
- `<DOC>`: a document to check. `-` reads one document from standard input. It needs `--format`, and the report names the document `-`. The command reads standard input once, so `-` can appear only once.
- `--fix`: the command repairs the parts that the schema derives before it checks a document. These parts are a heading that repeats a frontmatter value, a heading listed in `renamed-from`, a paragraph or item bound to a frontmatter key, the anchor of each key, and a label written as its key where the file of texts gives other words for it. The command writes a file only when the repairs change it. It keeps the file's line endings and its byte order mark. It reads every document before it writes any, so a file that can't be read stops the run with no file changed. With `-`, the command prints the repaired document on stdout and the report on stderr. It refuses `--json` and `--github` with `-`.
- `--warnings`: list each warning in the report. Without it, the count line counts the warnings, and no line lists them.
- `--json`, `--query <EXPR>`, `--github`: the form of the report, which [Report forms](#report-forms) describes.

### The examples beside the schema

A schema has a complete example of its document for each combination of its states, each in a file of its own beside the schema. For the schema `<dir>/<stem>.yaml`, the command reads as its examples the files in `<dir>` named `<stem>.example.md` and `<stem>.<states>.example.md`, and checks each one as a document at the states in its frontmatter. The name of an example spells those states, joined by hyphens in the order of the lifecycle, such as `issue.open-bug.example.md` for the states `state: open` and `kind: bug`. A schema with no lifecycle has one example, `<stem>.example.md`. Two schemas beside each other can fit one name, as `note.yaml` and `note.v2.yaml` both fit `note.v2.example.md`. The schema whose combination of states the name spells takes the file, or else the schema with the longer stem, so `note.v2.example.md` is an example of `note.v2.yaml`, and the command reads the lifecycle of a schema of `.yaml`, `.yml`, or `.json` beside the schema to tell.

- A combination of states that no example has is an error on the schema, at the line of the lifecycle ([TL_145][sokf:tramlines:tramlines-spec#tl_145]).
- A second example at the states of another is an error on the later of the two, where the examples whose names spell their states come first, each in the order of their names ([TL_146][sokf:tramlines:tramlines-spec#tl_146]).
- A name that spells other states than the frontmatter of its file is an error on the example ([TL_149][sokf:tramlines:tramlines-spec#tl_149]).
- The schema key `examples`, which held complete documents inside the schema, is deprecated: the command warns of it, and counts none of its documents as an example ([TL_147][sokf:tramlines:tramlines-spec#tl_147]).

The command writes no example unless the command line also names it as a document. `--fix` then repairs the example, such as the anchors of its keys, and the command checks the examples again as the repairs leave them, so the report names each finding of the example once, after its repairs.

### The guidance beside the schema

The guidance of the schema `<dir>/<stem>.yaml` is the file `<dir>/<stem>.guidance.md`, where it exists: one Markdown document of the schema's advice to the writer. The text before its first heading is about the type as a whole, and each heading after it names one section of the schema, in the schema's order and at the section's level, as [Write examples and guidance][sokf:how-to-write-examples-and-guidance] shows. The command reports each fault of a heading on the guidance, at its line, and no error on a document prints the guidance. A schema with no such file has no guidance, which is no error. The guidance is no document of the schema's type, so leave it out of the documents that the command line names, such as with a glob that matches only the documents: the command checks each file that it names as a document. [Errors: guidance][sokf:errors-guidance] lists the errors.

## Formats

| Format | Extensions         |
| ------ | ------------------ |
| `md`   | `.md`, `.markdown` |

If a document's extension matches no format, the command stops with error [TL_90][sokf:tramlines:tramlines-spec#tl_90], unless `--format` names one. Standard input has no extension. The command reads a file that starts with a UTF-8 byte order mark as the text after the mark. If `--format` names an unknown format, the command stops with error [TL_91][sokf:tramlines:tramlines-spec#tl_91].

## Output

The command prints a `rewrote <path>` line for each file that `--fix` changed, one line for each error and listed warning, then a count, and, after a run without `--fix`, the count of the listed findings that `--fix` repairs, where there are any:

```text
rewrote <path>
<path>:<line>: <severity>[<KEY>]: <message>
<n> errors, <m> warnings
<k> fixable with `--fix`
```

- `<path>` is the document path as you gave it on the command line, the schema path, or the path of an example: the directory of the schema as you gave it, joined with the name of the example.
- `<line>` is the line number in the file. A finding with no line number has no `<line>:` part.
- `<severity>` is `error` or `warning`. A rule with `severity: warn` raises a warning instead of an error.
- `<KEY>` is the key of the criterion that the document or the schema breaks, such as `TL_54`. The error reference explains each one.
- When a schema rule raised the finding, `<message>` ends with the place of the rule in the schema, such as `(schema list, section "<title>" block 1)`.

The command sorts the findings by path, then by line number. The findings on one line follow the order of their rules in the schema, where each rule starts on a line of its own, so a section that lacks its first two blocks reports block 1 before block 2, and a finding that records no rule of the schema, such as a missing anchor, comes first. A finding on a key stands at the place of the rule that it names: the rule that captured the key for a key with a wrong prefix, a key captured twice, or a key whose slug clashes, and the rule that pairs the keys for a key with no pair. Findings whose rules share a line of the schema, such as the blocks of a flow list, follow the order of their messages. When an error stops the command, the command prints one line on stderr for each fault, in the form `error[<KEY>]: <message>`. A fault that no criterion covers, such as a file that the command can't read, prints `error: <message>`. A fault inside the `--formats` file keeps the key that it has in the `formats` of a schema.

## Report forms

- `--json` prints one JSON object on stdout: `errors` and `warnings`, each a list of findings, and `fixes`, the files that `--fix` changed. A finding has `path`, `line` when it has a line, `key`, and `message`. A fix is `{ "op": "rewrote", "path": <path> }`. The object lists every warning, with or without `--warnings`.
- `--query <EXPR>` prints the result of a [JMESPath](https://jmespath.org/) expression over the JSON object, as one line of JSON. It requires `--json`. An expression that doesn't compile stops the command.
- `--github` prints each error and listed warning as a GitHub Actions workflow command: `::error file=<path>,line=<line>,title=<KEY>::<message>`. GitHub shows each command on the line of the file in a pull request. The `rewrote` lines and the count line follow as plain lines of the log. `--github` can't be combined with `--json`.

**`list.yaml`**

```yaml
line-limit: 50
frontmatter:
  title: {}
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: bullet-list
        each: { template: "${item:word} x${n:int}" }
```

**`list.example.md`**

```markdown
---
title: Groceries
---

# Groceries

- Milk x2
```

**`shopping.md`**

```markdown
---
title: Groceries
---

# Shopping

- Milk x2
- Bread
```

```console
$ tramlines validate --schema list.yaml shopping.md --github
::error file=shopping.md,line=5,title=TLMD_165::heading `Shopping` must equal the frontmatter `title`: `Groceries` (schema list, section "<title>")
::error file=shopping.md,line=8,title=TL_74::`Bread` fails at column 6: expected ` x`, found the end; an item of this kind reads `Milk x2` (schema list, section "<title>" block 1)
2 errors, 0 warnings
[exit 1]
$ tramlines validate --schema list.yaml shopping.md --json
{"errors":[{"path":"shopping.md","line":5,"key":"TLMD_165","message":"heading `Shopping` must equal the frontmatter `title`: `Groceries` (schema list, section \"<title>\")"},{"path":"shopping.md","line":8,"key":"TL_74","message":"`Bread` fails at column 6: expected ` x`, found the end; an item of this kind reads `Milk x2` (schema list, section \"<title>\" block 1)"}],"warnings":[],"fixes":[]}
[exit 1]
$ tramlines validate --schema list.yaml shopping.md --json --query 'errors[].key'
["TLMD_165","TL_74"]
[exit 1]
```

## Exit codes

| Code | Meaning                                                                                                              |
| ---- | -------------------------------------------------------------------------------------------------------------------- |
| `0`  | No errors. Warnings don't change the code.                                                                           |
| `1`  | At least one error.                                                                                                  |
| `2`  | The command line is wrong, a file is unreadable, or the command stopped on an error before it checked the documents. |

## tramlines new

`tramlines new` prints a new document of a schema, its skeleton, which holds only what is true of it: its id and its title, the values that the schema fixes, its states, each required frontmatter key with no value where nothing gives one, and the headings and the texts that the schema fixes. It holds no example and no guidance. After it, on stderr, the command prints the guide of the document: the guidance of the schema, from the file `<stem>.guidance.md` beside it, as written, and then the path of the complete example for the document's states, which you can open to see a whole document of the kind. [Repair a document and start a new one][sokf:how-to-repair-and-start-documents] shows it at work, and [Complete examples and the skeleton][sokf:explanation-scaffolds] says why a new document holds no example.

Before it writes anything, the command checks the schema, and the guidance and the complete examples beside it, as `tramlines validate` checks them. Where any of these checks reports an error, such as a combination of states with no example, the command prints no document, sends you to `tramlines validate` with the same `--schema`, `--formats`, and `--texts`, which lists the errors, and stops with exit code 2.

```console
$ tramlines new --help
Print a new document from a schema, and its guide on stderr

Usage: tramlines new [OPTIONS] --schema <FILE>

Options:
      --schema <FILE>      The schema file, in YAML
      --formats <FILE>     A file of line formats and types that the schema can use
      --texts <FILE>       A file of the words of each label, by language
      --slug <SLUG>        Fills the `slug` hole of the id template
      --id <ID>            The id, for a template with a `seq` hole or for no template
      --title <TEXT>       The title. Default: the words of the slug, or of the id
      --state <KEY=STATE>  A lifecycle key at a state, as KEY=STATE. Default: each dimension's first state
      --json               One object with the id, the document, and its guide instead of them
  -h, --help               Print help
```

- `--texts <FILE>`: a file of the words of each label, as [The words of a label](#the-words-of-a-label) describes.
- `--state <KEY>=<STATE>`: the state of one lifecycle dimension, repeated for each dimension that you name. A dimension that you don't name takes its first state. The new document contains the parts that the states need, and no `only` marker.
- `--slug <SLUG>`: fills the `slug` hole of the `id` template. A template with a `seq` hole needs the whole id from `--id`, because the number depends on the documents around the new one.
- `--id <ID>`: the id, which must match the `id` template when the schema has one. An empty `--id` names no id.
- `--title <TEXT>`: the title. Without it, the title is the words of the slug, or of the id, when the schema declares `title`.
- `--json`: one JSON object, with the `id`, the `document`, and the `guide`, instead of the document and the guide. The `guide` holds the `guidance`, or `null` where the schema has none, and the `examples`, each with its `path`, as stderr names it, and its `text`. The object holds no `id` while the id is empty.

Without `--id`, `--slug`, and `--title`, the new document leaves the `id` and the `title` empty where the schema declares them, unless the `id` template renders the id from the states alone. The check of the new document reports [TL_143][sokf:errors-frontmatter#tl_143] on each empty required key until its writer fills it in.

The command writes each heading, paragraph, and item that the schema binds to the id or the title from them. Before it prints the new document, it checks the document against the schema. The errors on the parts that the document still lacks, such as a missing section or a key with no value, are for its writer to settle. Any other error, such as a title that fails its template, or a title `<div>` for a paragraph that the schema binds to it, which the paragraph reads back as an HTML block, shows that no document with that id and that title can pass, so the command prints no document, writes the first such error to stderr after `the new document fails the schema`, and stops with exit code 2. It refuses a title that a heading, a paragraph, or an item bound to it reads back otherwise, or that such a unit refuses with an error for inline HTML that its block doesn't accept or for a ban of its rule, wherever the schema binds one to it at the document's states, even in a part that the new document leaves out, such as a section whose heading varies. It also stops where `--title` names a title other than the `const` that the schema fixes.

### The words of a label

A schema that declares `labels` marks units with labels, such as `[human]`, as [Label the units of a part][sokf:how-to-label-units] describes. The command has no words of its own, so each label has its key as its words, as in `[human]`. To write a label in the `language` of the schema, give its words in a file of texts, and name the file with `--texts` for `tramlines validate` and for `tramlines new` alike, so that a document that `tramlines new` starts passes.

The file is YAML: a map from each language tag to its texts. It has the shape of sokf's file of texts, so that one file can serve both tools. The command reads the entry `labels` of each language, a map from the key of each label to its words, and ignores every other entry, such as sokf's `description`, or the words of a limit that a file written for an earlier release of the command holds. It looks the words up by the schema's tag, ignoring case, then by the tag with its last subtags removed, one at a time, so a schema in `de-CH` takes the words of `de`. The words of another language serve that language alone, and a schema without `language` takes none. The command stops with exit code 2 on a file that isn't a map of language tags, on a language that the file gives twice or whose texts aren't a map, on an entry `labels` that isn't a map, and on words that aren't a string, hold a placeholder, are blank, hold a square bracket, or begin with `^`, and names the file and, where it can, the line.

The command names no label for a new document, so each unit of the new document that carries a label takes the label that the `text` of its rule carries, or else the first label of the schema.

This schema declares German, its complete example and its guidance are written in German, and the file of texts gives the German words of its labels. The command's own line before the guidance stays in English:

**`note.yaml`**

```yaml
line-limit: 0
language: de
labels: [human, agent]
sections:
  - heading: Notiz
    level: 1
    blocks:
      - kind: prose
        each:
          text: Der Wasserkocher muss entkalkt werden.
          label: required
      - kind: bullet-list
        each:
          template: "Aufgabe: ${}"
```

**`note.example.md`**

```markdown
# Notiz

[KI] Der Wasserkocher muss entkalkt werden.

- Aufgabe: den Wasserkocher entkalken.
```

**`note.guidance.md`**

```markdown
Eine Notiz hält fest, was an einem Gerät im Haushalt zu tun ist.

# Notiz

Der Absatz nennt das Gerät, und jede Aufgabe ist ein Punkt der Liste.
```

**`texts.yaml`**

```yaml
de:
  labels:
    human: Mensch
    agent: KI
```

```console
$ tramlines new --schema note.yaml --texts texts.yaml
# Notiz

[Mensch] Der Wasserkocher muss entkalkt werden.

The guidance of the new document:

Eine Notiz hält fest, was an einem Gerät im Haushalt zu tun ist.

# Notiz

Der Absatz nennt das Gerät, und jede Aufgabe ist ein Punkt der Liste.

Example: note.example.md
```

With this file, the German schema accepts `[Mensch]` and `[KI]`, and `tramlines validate --fix` writes `[Mensch]` in place of `[human]`.

## tramlines info

`tramlines info grammar` prints the schema language verbatim: the core grammar, then the markdown grammar, as two YAML documents.

`tramlines info formats` prints, as YAML, the line formats and types that a schema can use, after the layers resolve. Each entry has a `source`: `built-in`, the path of the formats file, or the id of the schema. With `--schema`, the command prints what that schema sees. Without it, the command prints the formats file with the built-in types.

## tramlines completions

`tramlines completions <SHELL>` prints a completion script for `bash`, `elvish`, `fish`, `powershell`, or `zsh`. For example, `tramlines completions bash > ~/.local/share/bash-completion/completions/tramlines` installs it for bash.

## The JSON Schema of a schema

[`tramlines-md.schema.json`](https://six5536.github.io/tramlines/tramlines-md.schema.json) is a JSON Schema of the YAML of a markdown schema. A test generates it from the grammar. An editor with YAML support reads it to complete and check the keys of a schema. To use it in an editor that runs the YAML language server, put the following line at the top of the schema:

```yaml
# yaml-language-server: $schema=https://six5536.github.io/tramlines/tramlines-md.schema.json
```

The JSON Schema checks the keys and the types of their values, and the syntax of a `language` tag subtag by subtag, as the command checks it. The command checks the rest, such as the regular expressions, the examples, and the references between rules.

<!-- sokf:links -->

[sokf:errors-frontmatter#tl_143]: /docs/reference/errors-frontmatter.md#tl_143
[sokf:errors-guidance]: /docs/reference/errors-guidance.md
[sokf:explanation-scaffolds]: /docs/explanation/examples.md
[sokf:how-to-label-units]: /docs/how-to/label-units.md
[sokf:how-to-repair-and-start-documents]: /docs/how-to/repair-and-start-documents.md
[sokf:how-to-write-examples-and-guidance]: /docs/how-to/write-examples-and-guidance.md
[sokf:tramlines:tramlines-spec#tl_145]: /knowledge/spec/tramlines-spec.md#tl_145
[sokf:tramlines:tramlines-spec#tl_146]: /knowledge/spec/tramlines-spec.md#tl_146
[sokf:tramlines:tramlines-spec#tl_147]: /knowledge/spec/tramlines-spec.md#tl_147
[sokf:tramlines:tramlines-spec#tl_149]: /knowledge/spec/tramlines-spec.md#tl_149
[sokf:tramlines:tramlines-spec#tl_90]: /knowledge/spec/tramlines-spec.md#tl_90
[sokf:tramlines:tramlines-spec#tl_91]: /knowledge/spec/tramlines-spec.md#tl_91
