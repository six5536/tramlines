---
type: HowTo
id: how-to-nest-sections
title: Nest sections, and describe the preamble and renamed headings
description: Nest a section inside each occurrence of a repeating one and number it from its parent, describe the text before the first heading, and keep the former text of a renamed heading.
order: 65
---

# Nest sections, and describe the preamble and renamed headings

When a section repeats and each occurrence has subsections of its own, nest those subsections under it in the schema. When a document opens with text before its first heading, or a heading changes its name, the schema can describe that too. At the end, each occurrence of a section holds its own subsections, numbered from it, and a document that keeps an old heading fails with an error that names the new one.

In this guide, you write a schema for a menu, with a date line before the heading, courses that repeat, and an optional list of allergens in each course.

## Before you begin

- A schema with sections, as in [Describe sections and headings][sokf:how-to-describe-sections].

## Steps

1. To nest a section inside each occurrence of a repeating one, give the outer section a `rule-id` and name that id as the `parent` of the inner section. The inner section must have a larger level and come after its parent, with only the other subsections of the parent between them. The `optional` and `repeat` of the inner section then apply within each occurrence of the parent.

   To require the inner heading to start with the number of the parent heading, a dot, and a further number, set `number-from-parent: true`. Under `2`, for example, the inner heading starts with `2.1`. The number of a heading is the text before its first space: digits separated by dots.

2. To describe text before the first heading, add a `preamble` with its own `blocks`. Without a `preamble`, any content before the first heading is an error.

3. When you rename a fixed heading, list its old text under `renamed-from`. A document that still contains the old heading fails with an error that names the new one. Change the heading in the document to the new text.

   This menu schema describes a date line before the heading, courses that repeat, and an optional allergen list in each course:

**`menu.yaml`**

```yaml
line-limit: 60
preamble:
  blocks:
    - kind: prose
      max:
        hard: 1
        when-at-limit: "Change the date rather than add a second line."
sections:
  - heading: Menu
    level: 1
    renamed-from: Dishes
    blocks: []
  - heading: { template: "${:int} ${}" }
    level: 2
    repeat: true
    rule-id: course
    blocks:
      - kind: bullet-list
  - heading: { template: "${:int}.${:int} Allergens" }
    level: 3
    parent: course
    number-from-parent: true
    optional: true
    blocks:
      - kind: bullet-list
```

**`menu.example.md`**

```markdown
Updated: 2026-09-30

# Menu

## 1 Starters

- Tomato soup

### 1.1 Allergens

- The soup contains celery.

## 2 Mains

- Fish pie

### 2.1 Allergens

- The pie contains milk.
```

The menu still uses its old heading, and the `Allergens` heading of the second course uses the number of the first course:

**`menu.md`**

```markdown
Updated: 2026-09-30

# Dishes

## 1 Starters

- Tomato soup

### 1.1 Allergens

- The soup contains celery.

## 2 Mains

- Fish pie

### 1.1 Allergens

- The pie contains milk.
```

```console
$ tramlines validate --schema menu.yaml menu.md
menu.md:3: error[TLMD_137]: heading `Dishes` was renamed; it is now `Menu` (schema menu, section "Menu")
menu.md:17: error[TLMD_35]: heading `### 1.1 Allergens` must be numbered `2.<n>`, under `## 2 Mains` (schema menu, section "${:int}.${:int} Allergens")
2 errors, 0 warnings
1 fixable with `--fix`
[exit 1]
```

4. Fix the document: rename `Dishes` to `Menu`, and renumber the second `Allergens` heading `2.1`.

**`menu.md`**

```markdown
Updated: 2026-09-30

# Menu

## 1 Starters

- Tomato soup

### 1.1 Allergens

- The soup contains celery.

## 2 Mains

- Fish pie

### 2.1 Allergens

- The pie contains milk.
```

```console
$ tramlines validate --schema menu.yaml menu.md
0 errors, 0 warnings
```

## Troubleshooting

- `TLMD_38`: content comes before the first heading of the document, and the schema declares no `preamble`. See [TLMD_38][sokf:errors-sections#tlmd_38].
- `TLMD_31`: a nested section isn't inside its parent. See [Sections inside sections][sokf:errors-nested-sections].
- `TLMD_35`: the number of a nested heading doesn't start with the number of its parent. See [TLMD_35][sokf:errors-nested-sections#tlmd_35].
- `TLMD_137`: a heading still uses a former text, listed under `renamed-from`. Change it to the heading that the message names, or run `tramlines validate --fix`. See [TLMD_137][sokf:errors-keys-and-repairs#tlmd_137].

## See also

- [Schema keys: `section`][sokf:reference-schema-keys#section]
- [Schema keys: `preamble`][sokf:reference-schema-keys#preamble]
- [Errors: sections inside sections][sokf:errors-nested-sections]
- [Describe sections and headings][sokf:how-to-describe-sections]

<!-- sokf:links -->

[sokf:errors-keys-and-repairs#tlmd_137]: /docs/reference/errors-keys-and-repairs.md#tlmd_137
[sokf:errors-nested-sections]: /docs/reference/errors-nested-sections.md
[sokf:errors-nested-sections#tlmd_35]: /docs/reference/errors-nested-sections.md#tlmd_35
[sokf:errors-sections#tlmd_38]: /docs/reference/errors-sections.md#tlmd_38
[sokf:how-to-describe-sections]: /docs/how-to/describe-sections.md
[sokf:reference-schema-keys#preamble]: /docs/reference/schema-keys.md#preamble
[sokf:reference-schema-keys#section]: /docs/reference/schema-keys.md#section
