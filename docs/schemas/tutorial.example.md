---
type: Tutorial
id: tutorial-reading-list
title: Check a reading list
description: Write a schema for a reading list that names the author of every book, and check a list against it.
order: 30
---

# Check a reading list

In this tutorial you write a schema for a reading list, give each book on it a fixed form, and check a list of your own. At the end you can describe any list that has to follow a pattern, and read the errors that tramlines reports for it.

## Before you begin

- tramlines is installed, as the [README](https://github.com/six5536/tramlines#installation) shows.
- A terminal open in an empty directory, where you write each file of the tutorial.

## Step 1: describe the list

A reading list has a heading and a list of books. The schema says just that: one section, headed `Reading list`, that holds a bullet list.

**`reading-list.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Reading list
    level: 1
    blocks:
      - kind: bullet-list
```

tramlines learns what a good document looks like from a complete example beside the schema, so write one:

**`reading-list.example.md`**

```markdown
# Reading list

- Middlemarch by George Eliot
```

Now write your own list, and check it:

**`books.md`**

```markdown
# Reading list

- The Remains of the Day by Kazuo Ishiguro
- Possession
```

```console
$ tramlines validate --schema reading-list.yaml books.md
0 errors, 0 warnings
```

The list passes, because the schema asks only for a heading and a list.

## Step 2: give each book a form

A reading list is more useful when every book names its author. Give each item of the list a template, in which each `${}` is a hole that any text fills:

**`reading-list.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Reading list
    level: 1
    blocks:
      - kind: bullet-list
        each:
          template: "${} by ${}"
```

Check the same list again:

```console
$ tramlines validate --schema reading-list.yaml books.md
books.md:4: error[TL_74]: `Possession` fails at column 1: expected a `text` (`.+`) then ` by `, found `Possession`; an item of this kind reads `Middlemarch by George Eliot` (schema reading-list, section "Reading list" block 1)
1 error, 0 warnings
[exit 1]
```

- The error names the line of the item that has no author.
- It quotes an item of the same kind from your example, so that you can see what the template expects.

## Step 3: fix the list

Give the second book its author, and check the list once more:

**`books.md`**

```markdown
# Reading list

- The Remains of the Day by Kazuo Ishiguro
- Possession by A. S. Byatt
```

```console
$ tramlines validate --schema reading-list.yaml books.md
0 errors, 0 warnings
```

## What's next

- [Your first schema][sokf:tutorial-first-schema], which adds frontmatter and more sections to a schema.
- [Write the shape of a line][sokf:how-to-write-line-shapes], for typed holes and patterns.
- [Read a finding][sokf:how-to-read-a-finding], for every part of an error.

<!-- sokf:links -->

[sokf:how-to-read-a-finding]: /docs/how-to/read-a-finding.md
[sokf:how-to-write-line-shapes]: /docs/how-to/write-line-shapes.md
[sokf:tutorial-first-schema]: /docs/tutorials/first-schema.md
