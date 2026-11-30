---
type: HowTo
id: how-to-check-version-headings
title: Check the version headings of a changelog
description: Require each section of a changelog to open with a version and a date, so that a heading such as `## Latest` fails before the release.
order: 35
---

# Check the version headings of a changelog

When each release of a changelog has a section of its own, its heading has to name the version and the date, or a reader can't tell the releases apart. Give the heading a template with a typed hole for each, and a heading that lacks either fails the check.

## Before you begin

- A schema with a heading and a list, as in [Your first schema][sokf:tutorial-first-schema].

## Steps

1. Declare a type for the version and one for the date under `types`, each a regular expression.
2. Give the release section a heading with a template, `${:version} - ${:date}`, and set `repeat`, so that the changelog can hold any number of releases:

**`changelog.yaml`**

```yaml
line-limit: 0
types:
  version: '\d+\.\d+\.\d+'
  date: '\d{4}-\d{2}-\d{2}'
sections:
  - heading: Changelog
    level: 1
    blocks: []
  - heading: { template: "${:version} - ${:date}" }
    level: 2
    repeat: true
    blocks:
      - kind: bullet-list
```

3. Write a complete example of a changelog beside the schema, because the command checks the example before any document:

**`changelog.example.md`**

```markdown
# Changelog

## 1.4.0 - 2026-02-10

- Added the `--quiet` option.
```

4. Check a changelog whose newest release has no version yet:

**`CHANGELOG.md`**

```markdown
# Changelog

## Latest

- Fixed the order of the columns.

## 1.4.0 - 2026-02-10

- Added the `--quiet` option.
```

```console
$ tramlines validate --schema changelog.yaml CHANGELOG.md
CHANGELOG.md:3: error[TLMD_19]: heading `## Latest` is not declared (schema changelog)
1 error, 0 warnings
[exit 1]
```

The heading names no version and no date, so no section of the schema takes it.

5. Give the heading its version and date, and check the changelog again:

**`CHANGELOG.md`**

```markdown
# Changelog

## 1.4.1 - 2026-03-04

- Fixed the order of the columns.

## 1.4.0 - 2026-02-10

- Added the `--quiet` option.
```

```console
$ tramlines validate --schema changelog.yaml CHANGELOG.md
0 errors, 0 warnings
```

## Troubleshooting

- `TLMD_19`: a heading of the changelog matches no section, because it doesn't fit the template. Write the version and the date in the form that the types give, such as `1.4.1 - 2026-03-04`. See [TLMD_19][sokf:errors-sections#tlmd_19].
- `TL_145`: the schema has no complete example beside it. Write `changelog.example.md` in the directory of the schema. See [TL_145][sokf:errors-example-files#tl_145].

## See also

- [Describe the sections of a document][sokf:how-to-describe-sections]
- [Write the shape of a line][sokf:how-to-write-line-shapes]
- [Built-in types][sokf:reference-types]

<!-- sokf:links -->

[sokf:errors-example-files#tl_145]: /docs/reference/errors-example-files.md#tl_145
[sokf:errors-sections#tlmd_19]: /docs/reference/errors-sections.md#tlmd_19
[sokf:how-to-describe-sections]: /docs/how-to/describe-sections.md
[sokf:how-to-write-line-shapes]: /docs/how-to/write-line-shapes.md
[sokf:reference-types]: /docs/reference/types.md
[sokf:tutorial-first-schema]: /docs/tutorials/first-schema.md
