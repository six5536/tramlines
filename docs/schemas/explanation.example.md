---
type: Explanation
id: explanation-host-reads-files
title: Why the host reads the files
description: Why the engine opens no file of its own, and leaves it to each host to find a schema, its complete examples, its guidance, and the documents.
order: 60
---

# Why the host reads the files

The engine reads no files. A host, such as the `tramlines` command or sokf, finds the schema of a document, the complete examples and the guidance beside it, and the documents themselves, then hands the engine their texts. The engine checks what it receives and reports each finding on the path that the host gave, so where the files live, and what they are called, is the host's choice alone.

## The engine sees only texts

Each call of the library takes a text and the path to report it on: the schema as parsed YAML, each example as its path and its text, and the guidance as its path, the line on which it starts, and its text. Nothing in the engine opens a file, lists a directory, or knows the naming rule of a host, so the same check can run in a command, in an editor, or in a test that keeps its documents in memory.

That keeps the rules of a schema in one place. Whether an example is missing, or whether a heading of the guidance names no section, the engine decides from the texts that it receives, by the same criteria in every host. Only the way to find the files differs from one host to another.

## How the command finds the files

The command looks beside the schema. For the schema `note.yaml`, the complete example is `note.example.md`, or one file for each combination of states where the schema has a lifecycle, such as `note.open.example.md`, and the guidance is `note.guidance.md`:

**`note.yaml`**

```yaml
line-limit: 0
frontmatter:
  title: {}
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
  - heading: Actions
    level: 2
    blocks:
      - kind: bullet-list
```

**`note.example.md`**

```markdown
---
title: Weekly sync
---

# Weekly sync

The team agreed the date of the release.

## Actions

- Ana writes the notes of the release.
```

**`note.guidance.md`**

```markdown
A note records one meeting, for the people who missed it.

# ${title}

Say in a sentence what the meeting decided.

## Actions

List each action with the name of the person who takes it.
```

`tramlines new` passes all three to the engine, and prints the guidance that it found and the path of the example after the new document:

```console
$ tramlines new --schema note.yaml --title Planning
---
title: Planning
---

# Planning

## Actions

The guidance of the new document:

A note records one meeting, for the people who missed it.

# ${title}

Say in a sentence what the meeting decided.

## Actions

List each action with the name of the person who takes it.

Example: note.example.md
```

sokf finds the same parts by a rule of its own: a schema is `<name>.schema.md`, its guidance is the Markdown after its YAML fence, and its examples sit beside it, named as the command names them. Both hosts pass the engine the same texts, so a schema checks the same way in either.

## What a host gains

A host that stores its schemas in a form of its own, such as one Markdown file each, needs no change to the engine, and a host that keeps its documents in memory checks them without writing a file. The cost is that each host has to find the files itself, so two hosts that named them differently would see different examples of one schema. The command follows sokf's naming of the examples for that reason.

## See also

- [TL_144][sokf:tramlines:tramlines-spec#tl_144]: the engine checks each complete example that the host passes, and reports its findings on the example's path.
- [TL_148][sokf:tramlines:tramlines-spec#tl_148]: the command passes the files beside a schema as its complete examples.
- [TLMD_313][sokf:tramlines:tramlines-md-spec#tlmd_313]: the engine pairs each heading of the guidance that a host passes with a section of the schema.
- [Embed the engine in a Rust program][sokf:how-to-embed-the-engine]
- [Write examples and guidance][sokf:how-to-write-examples-and-guidance]

<!-- sokf:links -->

[sokf:how-to-embed-the-engine]: /docs/how-to/embed-the-engine.md
[sokf:how-to-write-examples-and-guidance]: /docs/how-to/write-examples-and-guidance.md
[sokf:tramlines:tramlines-md-spec#tlmd_313]: /knowledge/spec/tramlines-md-spec.md#tlmd_313
[sokf:tramlines:tramlines-spec#tl_144]: /knowledge/spec/tramlines-spec.md#tl_144
[sokf:tramlines:tramlines-spec#tl_148]: /knowledge/spec/tramlines-spec.md#tl_148
