# reference

- [The command][sokf:reference-cli] - The subcommands of `tramlines` and their options, the forms of the report, and the exit codes.
- [Errors: kinds of block][sokf:errors-block-kinds] - The errors that tramlines reports for what a block of each kind declares and contains, such as the tag of a code block or the header of a table, and how to fix each one.
- [Errors: blocks][sokf:errors-blocks] - The errors that tramlines reports for the blocks of a section, their order, and the number of units in each block, and how to fix each one.
- [Errors: the command][sokf:errors-command] - The errors that stop `tramlines validate` before it checks a document, and how to fix each one.
- [Errors: conditions][sokf:errors-conditions] - The errors that tramlines reports for the condition of a rule, in `only` or in `optional`, and how to fix each one.
- [Errors: complete examples][sokf:errors-example-files] - The errors that tramlines reports for the complete examples beside a schema, one for each combination of its states, and for the deprecated `examples` key.
- [Errors: examples][sokf:errors-examples] - The errors that tramlines reports for the example of a format of a schema, and for a document under the deprecated `examples`.
- [Errors: formats][sokf:errors-formats-and-examples] - The errors that tramlines reports for the line formats of a schema, and how to fix each one.
- [Errors: frontmatter][sokf:errors-frontmatter] - The errors that tramlines reports for the frontmatter of a document, and how to fix each one.
- [Errors: guidance][sokf:errors-guidance] - The errors that tramlines reports for the guidance beside a schema, whose headings name the sections of the schema, each once, in order and at its level.
- [Errors: keys and repairs][sokf:errors-keys-and-repairs] - The errors that tramlines reports for keys and their anchors, and for the text that a repair rewrites to match the frontmatter or the schema.
- [Errors: markers][sokf:errors-keys-markers-scaffolds] - The errors that tramlines reports for a marker that a document keeps from the scaffold of an earlier version of tramlines.
- [Errors: labels][sokf:errors-labels] - The errors that tramlines reports for the labels that a schema declares and that the units of a document carry.
- [Errors: ids][sokf:errors-lifecycle-and-ids] - The errors that tramlines reports for the template of the `id` key, and for an `id` that holds a lifecycle state other than the state of its document.
- [Errors: lifecycle][sokf:errors-lifecycle] - The errors that tramlines reports for the lifecycle of a schema and for the lifecycle keys of a document, and how to fix each one.
- [Errors: limits][sokf:errors-limits] - The errors that tramlines reports for the form of a limit in a schema, and for a `min` above the count of its `max`, and how to fix each one.
- [Errors: lines and pairings][sokf:errors-lines-and-pairings] - The errors that tramlines reports for the lines of a code block and for rules that pair one unit with each key of another rule, and how to fix each one.
- [Errors: lines and length][sokf:errors-lines] - The errors that tramlines reports for a line that fails its shape or a ban, and for a document that is too long.
- [Errors: sections inside sections][sokf:errors-nested-sections] - The errors that tramlines reports for a section that declares a parent section, and how to fix each one.
- [Errors: shapes and templates][sokf:errors-schema-shapes] - The errors that tramlines reports for the shapes of the rules of a schema and for the holes of its templates, and the warning on a pattern that names a spelling of markup that the engine never reads.
- [Errors: schema types and keys][sokf:errors-schema-types-keys-lifecycle] - The errors that tramlines reports for the types, the keys, and the key derivations of a schema, and how to fix each one.
- [Errors: the schema][sokf:errors-schema] - The errors that tramlines reports for the YAML, the keys, the values and the regular expressions of a schema file, and how to fix each one.
- [Errors: headings and sections][sokf:errors-sections] - The errors that tramlines reports for the headings of a document and the sections they open, and how to fix each one.
- [Errors: texts that no unit holds][sokf:errors-scaffolds] - The errors that tramlines new reports for a title or an id that a new document takes, or a text that a rule fixes, where the heading or the unit bound to it reads it back otherwise or refuses it.
- [Errors: units][sokf:errors-units] - The errors that tramlines reports for the paragraphs, items, and rows that the rules of a block select and count, and how to fix each one.
- [Errors][sokf:reference-errors] - How to read an error from tramlines, and where each error is explained.
- [Schema keys][sokf:reference-schema-keys] - Every key that a markdown schema can use, by the part of the schema that it belongs to.
- [Built-in types][sokf:reference-types] - The types that a hole of a template can have, how a schema or a formats file defines its own, and the order in which a name is looked up.

<!-- sokf:links -->

[sokf:errors-block-kinds]: /docs/reference/errors-block-kinds.md
[sokf:errors-blocks]: /docs/reference/errors-blocks.md
[sokf:errors-command]: /docs/reference/errors-command.md
[sokf:errors-conditions]: /docs/reference/errors-conditions.md
[sokf:errors-example-files]: /docs/reference/errors-example-files.md
[sokf:errors-examples]: /docs/reference/errors-examples.md
[sokf:errors-formats-and-examples]: /docs/reference/errors-formats-and-examples.md
[sokf:errors-frontmatter]: /docs/reference/errors-frontmatter.md
[sokf:errors-guidance]: /docs/reference/errors-guidance.md
[sokf:errors-keys-and-repairs]: /docs/reference/errors-keys-and-repairs.md
[sokf:errors-keys-markers-scaffolds]: /docs/reference/errors-keys-markers-scaffolds.md
[sokf:errors-labels]: /docs/reference/errors-labels.md
[sokf:errors-lifecycle]: /docs/reference/errors-lifecycle.md
[sokf:errors-lifecycle-and-ids]: /docs/reference/errors-lifecycle-and-ids.md
[sokf:errors-limits]: /docs/reference/errors-limits.md
[sokf:errors-lines]: /docs/reference/errors-lines.md
[sokf:errors-lines-and-pairings]: /docs/reference/errors-lines-and-pairings.md
[sokf:errors-nested-sections]: /docs/reference/errors-nested-sections.md
[sokf:errors-scaffolds]: /docs/reference/errors-texts.md
[sokf:errors-schema]: /docs/reference/errors-schema.md
[sokf:errors-schema-shapes]: /docs/reference/errors-schema-shapes.md
[sokf:errors-schema-types-keys-lifecycle]: /docs/reference/errors-schema-types-keys-lifecycle.md
[sokf:errors-sections]: /docs/reference/errors-sections.md
[sokf:errors-units]: /docs/reference/errors-units.md
[sokf:reference-cli]: /docs/reference/cli.md
[sokf:reference-errors]: /docs/reference/errors.md
[sokf:reference-schema-keys]: /docs/reference/schema-keys.md
[sokf:reference-types]: /docs/reference/types.md
