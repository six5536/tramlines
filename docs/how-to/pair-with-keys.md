---
type: HowTo
id: how-to-pair-with-keys
title: Require a part for each key
description: Require a section or an item for each key that another rule captures, with `for-each-key-of`, within each occurrence of a parent or across the keys of several rules.
order: 95
---

# Require a part for each key

When each key of a document needs a part of its own, such as a section of tests for each requirement, pair the part with the rule that captures the keys. At the end, a key with no part is an error, and so is a part whose key no rule captured.

In this guide, requirements named `CART-1` and `CART-2` each need a section of tests, the services of a file each need an owner, and each group of a map needs a design.

## Before you begin

- A rule that captures keys, with their anchors, as in [Capture keys and anchor them][sokf:how-to-capture-keys].

## Steps

1. To require a section for each key, give the section three keys: a heading rule that captures a key, `repeat: true`, and `for-each-key-of`. The value of `for-each-key-of` is the `rule-id` of the rule that captured the keys. A key with no section is an error. A section whose key the rule didn't capture is an error too. When a heading captures a key, the anchor belongs on the heading instead of the item:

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
  - heading: { template: "${id} tests", key: id }
    level: 2
    repeat: true
    for-each-key-of: reqs
    blocks:
      - kind: bullet-list
```

**`requirements.example.md`**

```markdown
---
code: CART
---

# Requirements

- CART-1: The cart keeps its items for a week.

## <a id="cart-1"></a>CART-1 tests

- Add an item and reopen the cart a day later.
```

**`cart.md`**

```markdown
---
code: CART
---

# Requirements

- CART-1: The cart keeps its items for a week.
- CART-2: The cart shows the total price.

## <a id="cart-1"></a>CART-1 tests

- Add an item and reopen the cart a day later.

## <a id="cart-3"></a>CART-3 tests

- Check the total.
```

```console
$ tramlines validate --schema requirements.yaml cart.md
cart.md:8: error[TLMD_109]: key `CART-2` has no anchor `<a id="cart-2"></a>`
cart.md:8: error[TLMD_95]: no `${id} tests` section for key `CART-2` (schema requirements, section "${id} tests")
cart.md:14: error[TLMD_96]: section names key `CART-3`, which is not a key of set `reqs` (schema requirements, section "${id} tests")
3 errors, 0 warnings
1 fixable with `--fix`
[exit 1]
```

`CART-2` has no section, so its anchor still belongs on its item. The last section describes a test of the total, so it belongs to `CART-2`. Change its heading to `<a id="cart-2"></a>CART-2 tests`, and the document passes.

2. To require an item for each key, set `for-each-key-of` on the unit rule instead. The rule must capture a key itself. A key with no item is an error, even when the whole block is absent.

   When its line rule declares `key-of`, a key captured from a line of a code block belongs to the set that `key-of` names. Otherwise it belongs to the `rule-id` of the block, else of its group, else of its section. When two kinds of line in one block each pair with a different set, give the unit rule or the line rule a `key-of`. A `rule-id` on a unit rule or a line rule only names the rule, and holds no key. In this example, each service of a configuration file needs an owner:

**`services.yaml`**

```yaml
line-limit: 60
sections:
  - heading: Services
    level: 1
    blocks:
      - kind: code
        lang: yaml
        rule-id: services
        each:
          lines:
            - text: "services:"
            - template: "${name:slug}:"
              key: name
            - template: "image: ${}"
  - heading: Owners
    level: 2
    blocks:
      - kind: bullet-list
        each:
          template: "${name:slug}: ${}"
          key: name
          for-each-key-of: services
```

**`services.example.md`**

````markdown
# Services

<a id="web"></a>
<a id="db"></a>

```yaml
services:
  web:
    image: nginx
  db:
    image: postgres
```

## Owners

- web: Ana
- db: Ben
````

**`services.md`**

````markdown
# Services

<a id="web"></a>
<a id="db"></a>

```yaml
services:
  web:
    image: nginx
  db:
    image: postgres
```

## Owners

- web: Ana
- db: Ben
````

```console
$ tramlines validate --schema services.yaml services.md
0 errors, 0 warnings
```

3. In a section that declares a `parent`, a pairing uses only the keys captured in the same occurrence of the parent, so each occurrence pairs with its own keys. Elsewhere it uses the keys of the whole document. [Nest sections, and describe the preamble and renamed headings][sokf:how-to-nest-sections] shows `parent`.

4. To pair with the keys of several rules, give `for-each-key-of` a list of names, each the `rule-id` of a section or a block, or a `key-of`. Each distinct key that the names hold needs one section or item. A rule that names one key on several units, such as the owner of each item, declares `key-repeats: true`. None of its captures then counts as a second capture. In this map, each group needs a design, and so does each block that provides a contract. The guarded rule with `key-of: providers` reads the block from the line that the rule with `key-of: contracts` takes. `Loading` is both a group and a provider, and needs one design:

**`map.yaml`**

```yaml
line-limit: 60
sections:
  - heading: Map
    level: 1
    blocks:
      - kind: bullet-list
        rule-id: groups
        each:
          template: "Group ${name:word}"
          key: name
      - kind: numbered-list
        rules:
          - template: "${name:slug} (${:word})"
            key: name
            key-of: contracts
          - select-pattern: '\('
            pattern: '\((?P<block>[A-Z][a-z]+)\)$'
            key: block
            key-repeats: true
            key-of: providers
            min: 0
  - heading: Designs
    level: 2
    blocks:
      - kind: bullet-list
        each:
          template: "${name:word} design"
          key: name
          for-each-key-of: [groups, providers]
```

**`map.example.md`**

```markdown
# Map

- <a id="loading"></a>Group Loading

1. <a id="format"></a>format (Loading)
2. <a id="rows"></a>rows <a id="cache"></a>(Cache)
3. <a id="keys"></a>keys (Cache)

## Designs

- Loading design
- Cache design
```

**`map.md`**

```markdown
# Map

- <a id="loading"></a>Group Loading

1. <a id="format"></a>format (Loading)
2. <a id="rows"></a>rows <a id="cache"></a>(Cache)
3. <a id="keys"></a>keys (Cache)

## Designs

- Loading design
- Cache design
```

```console
$ tramlines validate --schema map.yaml map.md
0 errors, 0 warnings
```

The anchor of `Cache` sits on its first capture. The anchor of `Loading` sits on the group, because a rule without `key-repeats` defines a key at the place where it captures the key.

## Troubleshooting

- `TLMD_95`, `TLMD_96`: a key has no section or item that pairs with it, or a section or item names a key that the rule didn't capture. See [Errors: lines and pairings][sokf:errors-lines-and-pairings].
- `TLMD_98`: a rule with `for-each-key-of` captures no key. See [TLMD_98][sokf:errors-lines-and-pairings#tlmd_98].
- `TLMD_167`: a `for-each-key-of` names no section, block, or `key-of` that holds a key, or names the `rule-id` of a unit rule, which holds none. Give that rule a `key-of`. See [TLMD_167][sokf:errors-lines-and-pairings#tlmd_167].
- `TLMD_237`: a rule with `key-of` captures no key. See [TLMD_237][sokf:errors-lines-and-pairings#tlmd_237].

## See also

- [Schema keys: `unit`][sokf:reference-schema-keys#unit]
- [Schema keys: `section`][sokf:reference-schema-keys#section]
- [Errors: lines and pairings][sokf:errors-lines-and-pairings]
- [Capture keys and anchor them][sokf:how-to-capture-keys]

<!-- sokf:links -->

[sokf:errors-lines-and-pairings]: /docs/reference/errors-lines-and-pairings.md
[sokf:errors-lines-and-pairings#tlmd_167]: /docs/reference/errors-lines-and-pairings.md#tlmd_167
[sokf:errors-lines-and-pairings#tlmd_237]: /docs/reference/errors-lines-and-pairings.md#tlmd_237
[sokf:errors-lines-and-pairings#tlmd_98]: /docs/reference/errors-lines-and-pairings.md#tlmd_98
[sokf:how-to-capture-keys]: /docs/how-to/capture-keys.md
[sokf:how-to-nest-sections]: /docs/how-to/nest-sections.md
[sokf:reference-schema-keys#section]: /docs/reference/schema-keys.md#section
[sokf:reference-schema-keys#unit]: /docs/reference/schema-keys.md#unit
