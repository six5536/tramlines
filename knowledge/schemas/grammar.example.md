---
type: Grammar
id: tramlines-csv-grammar
title: tramlines-csv grammar usage guide
description: Where to learn the keys that a schema of comma-separated files adds to the core grammar, and how a schema names the columns of a file.
resource: /knowledge/spec/tramlines-csv.grammar.yaml
version: "0.2"
---

# tramlines-csv grammar usage guide

The CSV grammar, `tramlines-csv.grammar.yaml`, is the vocabulary of a schema for comma-separated files, such as the price lists that a shop exports. It names the core grammar as its base, and adds the columns and the rows of a file. This guide is for the authors of such schemas: the [CSV specification][sokf:tramlines-csv-spec] defines every key, and the pages below teach them with examples that run.

## <a id="1"></a>1. Where to read

- [Schema keys][sokf:tramlines-docs:reference-schema-keys]: every key of the core grammar and of this one.
- [Check the columns of a file][sokf:tramlines-docs:how-to-check-columns]: `columns`, `header`, and the shape of each cell.
- [Count the rows of a file][sokf:tramlines-docs:how-to-count-rows]: `min` and `max` on `rows`.

## <a id="2"></a>2. Columns

A schema names each column of a file in the order of the header, and gives each cell of the column a shape, as any rule of the core grammar does:

```yaml
columns:
  - name: sku
    template: "${:slug}"
  - name: price
    pattern: '^\d+\.\d{2}$'
```

> The grammar matches a column by its position, not by its name, so a header that renames a column still passes. Set `header: exact` where the names matter too.

## <a id="3"></a>3. What the grammar leaves out

The grammar reads one file at a time. It has no key that compares two files, such as the prices of one export with those of the last, because the host, not the engine, reads the files on disk.

<!-- sokf:links -->

[sokf:tramlines-csv-spec]: /knowledge/spec/tramlines-csv-spec.md
[sokf:tramlines-docs:how-to-check-columns]: /docs/how-to/check-columns.md
[sokf:tramlines-docs:how-to-count-rows]: /docs/how-to/count-rows.md
[sokf:tramlines-docs:reference-schema-keys]: /docs/reference/schema-keys.md
