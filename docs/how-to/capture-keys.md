---
type: HowTo
id: how-to-capture-keys
title: Capture keys and anchor them
description: Capture an id from a heading, an item, or a line, keep it unique, derive it from another key, and write its anchor.
order: 90
---

# Capture keys and anchor them

When the parts of a document have ids, such as requirements named `CART-1` and `CART-2`, capture each id as a key. At the end, every key is unique and has an anchor that a link can open. [Require a part for each key][sokf:how-to-pair-with-keys] shows how to pair a section or an item with each key.

## Before you begin

- A schema with sections and blocks. [Describe blocks and their units][sokf:how-to-describe-blocks] shows how to write one.
- A template with a named hole, as in [Write the shape of a line][sokf:how-to-write-line-shapes].

## Steps

1. Set `key` on the rule that matches the id, beside its shape. The value of `key` names a hole of the template, or a named group of the pattern. A heading rule captures the key from the heading. A unit rule captures the key from each item, row, or line that it matches. A unit can match the shape without a key, as with a format whose variants don't all capture one. To accept such a unit as plain text, set `key-optional: true`.

2. Give the block a `rule-id`, so that other rules can refer to the keys that it captures. Each key must be unique within the document. A second capture of a key is an error. The `unique` schema key names the scope. Its default, `document`, is the only scope that the command checks. A program that embeds the engine can add wider scopes and check them itself.

3. To require that each key starts with a known prefix, add `key-derives-from` beside `key`. `{ from: code, separator: "-" }` requires each key to start with the frontmatter value of `code` followed by `-`. `{ rule: reqs, separator: "_" }` requires each key to start with a key that the rule `reqs` captured followed by `_`. With it, `CART-1_AC-1` derives from `CART-1`. A prefix can contain the separator, so the code `CE-BUG` gives the key `CE-BUG-1`. A key of a line of a fence, which reads as written, and a key of prose are compared by the text that each shows as prose, so the key `a*b*-1` of an item derives from the key `a*b*` of a line of a fence. This schema describes the list of requirements of one area:

**`requirements.yaml`**

```yaml
line-limit: 80
frontmatter:
  code: {}
sections:
  - heading: Requirements
    level: 1
    blocks:
      - kind: bullet-list
        rule-id: reqs
        each:
          template: "${id}: ${}"
          key: id
          key-derives-from: { from: code, separator: "-" }
```

**`requirements.example.md`**

```markdown
---
code: CART
---

# Requirements

- <a id="cart-1"></a>CART-1: The cart keeps its items for a week.
- <a id="cart-2"></a>CART-2: The cart shows the total price.
- <a id="cart-3"></a>CART-3: The cart opens at nine.
```

4. Check a document. Every key needs an anchor, `<a id="slug"></a>`. The error for a missing anchor shows the anchor to write. In this document, the first item has its anchor, the second has none, the third has the wrong prefix, and the fourth repeats the key of the second:

**`cart.md`**

```markdown
---
code: CART
---

# Requirements

- <a id="cart-1"></a>CART-1: The cart keeps its items for a week.
- CART-2: The cart shows the total price.
- SHOP-1: The shop opens at nine.
- CART-2: The cart shows the tax.
```

```console
$ tramlines validate --schema requirements.yaml cart.md
cart.md:8: error[TLMD_109]: key `CART-2` has no anchor `<a id="cart-2"></a>`
cart.md:9: error[TL_33]: key `SHOP-1` derives from `SHOP`, which is not `CART`, the value of the frontmatter `code` (schema requirements, rule `reqs`)
cart.md:9: error[TLMD_109]: key `SHOP-1` has no anchor `<a id="shop-1"></a>`
cart.md:10: error[TLMD_148]: key `CART-2` is captured more than once; it was first captured at line 8 (schema requirements, rule `reqs`)
4 errors, 0 warnings
2 fixable with `--fix`
[exit 1]
```

5. Write each anchor that the messages name. The command `tramlines validate --fix` writes every anchor that a key needs, then reports what is left. To write an anchor by hand, give it the slug of the key as its id. The slug is the text that the key shows on the rendered page, without its markup, in lowercase, with letters, digits, `-`, and `_` kept, spaces changed to `-`, and every other character dropped. So `a*b*-1`, which shows as `ab-1`, has the slug `ab-1`. A key that a paragraph, an item, a row, or a heading captures holds the fixed spelling of its markup, as [Write the shape of a line][sokf:how-to-write-line-shapes] describes, so a key written `*Short*` is captured as `_Short_`, with the slug `short`. A key that a line of a code block captures reads as written, so `__init__` there has the slug `__init__`. A key that starts or ends inside a piece of markup, such as `*a-1` in `*a-1 b*`, takes its slug from the markup's fixed spelling instead, `_a-1`, which the message of a missing anchor names. Put the anchor in the place that fits its key:

   - In an item, a row, or a paragraph: directly before the text that the rule matches, or before the code span or link that contains the key. The anchor goes before a backslash that would otherwise stand directly before it, one that escapes the first character of the text or would escape the anchor's `<`. Where the match starts in an empty first cell of a row, on the `|` between two cells, or on the space between two lines, the anchor goes before the next text. In a task item, the anchor goes after the box, as in `- [ ] <a id="a-1"></a>a-1`.
   - In a heading: at the start of the text of the heading, after the `#` marks. A heading whose own slug is the slug of the key needs no anchor.
   - For a line of a code or `html` block: on a line of its own before the block, one line for each key in the order of the lines, then a blank line.

   No rule matches an anchor, because tramlines removes each anchor before it matches the text.

6. Fix the document: add the anchor of `CART-2`, give the third requirement its own id, and remove the duplicate.

**`cart.md`**

```markdown
---
code: CART
---

# Requirements

- <a id="cart-1"></a>CART-1: The cart keeps its items for a week.
- <a id="cart-2"></a>CART-2: The cart shows the total price.
- <a id="cart-3"></a>CART-3: The cart opens at nine.
```

```console
$ tramlines validate --schema requirements.yaml cart.md
0 errors, 0 warnings
```

## Troubleshooting

- `TLMD_109`: a key has no anchor, an anchor isn't where its key is, an anchor names no key, or an anchor is written twice. Run `tramlines validate --fix`, which writes, moves, or removes each anchor, or write the anchor that the message names before the key yourself. See [TLMD_109][sokf:errors-keys-and-repairs#tlmd_109].
- `TLMD_101`: two keys, or a key and a heading, have the same slug and would share one anchor. Change one of them. See [TLMD_101][sokf:errors-keys-and-repairs#tlmd_101].
- `TLMD_148`: a rule captures one key twice. See [TLMD_148][sokf:errors-keys-and-repairs#tlmd_148].
- `TL_33`: a key doesn't start with a prefix that its `key-derives-from` allows, followed by the separator. See [TL_33][sokf:errors-schema-types-keys-lifecycle#tl_33].
- `TL_44`: a line has the shape of its rule but no key. Add the key, or set `key-optional` on the rule. See [TL_44][sokf:errors-formats-and-examples#tl_44].
- `TL_31`: the `key` names no hole or named group of the shape. See [TL_31][sokf:errors-schema-types-keys-lifecycle#tl_31].

## See also

- [Schema keys: `unit`][sokf:reference-schema-keys#unit]
- [Schema keys: `heading`][sokf:reference-schema-keys#heading]
- [Schema keys: `key-derivation`][sokf:reference-schema-keys#key-derivation]
- [Require a part for each key][sokf:how-to-pair-with-keys]
- [Errors: markers][sokf:errors-keys-markers-scaffolds]
- [Section 7 of the markdown specification][sokf:tramlines:tramlines-md-spec#7-keys-and-anchors]

<!-- sokf:links -->

[sokf:errors-formats-and-examples#tl_44]: /docs/reference/errors-formats-and-examples.md#tl_44
[sokf:errors-keys-and-repairs#tlmd_101]: /docs/reference/errors-keys-and-repairs.md#tlmd_101
[sokf:errors-keys-and-repairs#tlmd_109]: /docs/reference/errors-keys-and-repairs.md#tlmd_109
[sokf:errors-keys-and-repairs#tlmd_148]: /docs/reference/errors-keys-and-repairs.md#tlmd_148
[sokf:errors-keys-markers-scaffolds]: /docs/reference/errors-keys-markers-scaffolds.md
[sokf:errors-schema-types-keys-lifecycle#tl_31]: /docs/reference/errors-schema-types-keys-lifecycle.md#tl_31
[sokf:errors-schema-types-keys-lifecycle#tl_33]: /docs/reference/errors-schema-types-keys-lifecycle.md#tl_33
[sokf:how-to-describe-blocks]: /docs/how-to/describe-blocks.md
[sokf:how-to-pair-with-keys]: /docs/how-to/pair-with-keys.md
[sokf:how-to-write-line-shapes]: /docs/how-to/write-line-shapes.md
[sokf:reference-schema-keys#heading]: /docs/reference/schema-keys.md#heading
[sokf:reference-schema-keys#key-derivation]: /docs/reference/schema-keys.md#key-derivation
[sokf:reference-schema-keys#unit]: /docs/reference/schema-keys.md#unit
[sokf:tramlines:tramlines-md-spec#7-keys-and-anchors]: /knowledge/spec/tramlines-md-spec.md#7-keys-and-anchors
