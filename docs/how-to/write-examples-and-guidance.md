---
type: HowTo
id: how-to-write-examples-and-guidance
title: Write examples and guidance
description: Give a schema a complete example of its document for each combination of states, and a guidance document for the advice that no example can show.
order: 100
---

# Write examples and guidance

When you write a schema, write a complete example of its document beside it for each combination of its states, and put the advice that no example can show in a guidance document beside it. At the end, a writer can read a whole document of the kind before writing one, and the error for every failure of a rule shows a line that passed in an example.

The rules of a schema carry no examples of their own. A line written beside a rule reads as one more rule to a writer, an agent most of all, and lines written on different rules never show how the parts of a document read together. A complete example does both. The command checks each example as it checks any document, so an example can't drift from its schema, and the error for a failure of a rule quotes the line that the same rule took in the example, which fits the lines around it. Only a line format, which several schemas share, keeps an example of its own, as [Share line formats][sokf:how-to-share-line-formats] shows.

## Before you begin

- A schema with rules that have shapes, as in [Write the shape of a line][sokf:how-to-write-line-shapes].

## Steps

1. Write a whole document of the kind beside the schema, in a file named after it. Name the file `<stem>.example.md` for a schema with no lifecycle, as `minutes.example.md` beside `minutes.yaml`. For a schema with a lifecycle, add the states of the example, joined by hyphens in the order of the lifecycle, as `issue.open-bug.example.md` for an open bug of `issue.yaml`. The command requires an example for each combination of the lifecycle's states, because each combination has parts of its own.

   This schema has a draft and a final state, and only the draft has an example:

**`standup.yaml`**

```yaml
line-limit: 0
lifecycle:
  - { key: state, states: [draft, final] }
sections:
  - heading: Blockers
    level: 2
    blocks:
      - kind: bullet-list
```

**`standup.draft.example.md`**

```markdown
---
state: draft
---

## Blockers

- The test server is down.
- Nobody has reviewed the release notes yet.
```

```console
$ tramlines validate --schema standup.yaml
standup.yaml:2: error[TL_145]: no example has the states `state=final`
1 error, 0 warnings
[exit 1]
```

Write an example of the final state too, and the schema passes:

**`standup.final.example.md`**

```markdown
---
state: final
---

## Blockers

- The release waits for the security review.
```

```console
$ tramlines validate --schema standup.yaml
0 errors, 0 warnings
```

2. Write each example as carefully as the documents that it stands for, about a real subject, with no placeholder such as `<decision>`, no instruction such as `Describe the decision.`, and no filler such as `One item.` A writer imitates its wording as well as its parts, so a line written as a prompt comes back word for word. Show the optional parts that a typical document has, so that a writer sees how they read. Where the units of a part carry a label, as in [Label the units of a part][sokf:how-to-label-units], write the label too.

   The command checks each example against the schema and reports each failure on the example's own file. This example lacks the full stop that the template of its decisions requires:

**`minutes.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Decisions
    level: 2
    blocks:
      - kind: bullet-list
        each:
          template: "Decided: ${}."
```

**`minutes.example.md`**

```markdown
## Decisions

- Decided: the release moves to 3 November
```

```console
$ tramlines validate --schema minutes.yaml
minutes.example.md:3: error[TL_74]: `Decided: the release moves to 3 November` fails at column 41: expected `.`, found the end (schema minutes, section "Decisions" block 1)
1 error, 0 warnings
[exit 1]
```

An example is a document like any other, so give each key that a rule captures its anchor, or name the example as a document to `tramlines validate --fix`, which writes the anchors for you.

3. To name a rule in its failures, give it a `rule-id`. Without one, the error names the rule by its place in the schema, its key, or its pattern.

**`meeting.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Decisions
    level: 2
    blocks:
      - kind: bullet-list
        rule-id: decisions
        each:
          template: "Decided: ${}."
  - heading: Attendees
    level: 2
    blocks:
      - kind: bullet-list
        each:
          pattern: '^[A-Z]\w+ [A-Z]\w+$'
```

**`meeting.example.md`**

```markdown
## Decisions

- Decided: the release moves to 3 November.

## Attendees

- Ana Silva
```

4. Write the advice that no example can show, such as when a part is needed, what it leaves out, and why, in the guidance of the schema: a Markdown file beside it, named `<stem>.guidance.md`, such as `meeting.guidance.md` beside `meeting.yaml`. `tramlines new` prints the guidance whole after a new document, with the path of the complete example for its states, and a writer reads it as one piece of writing about the whole type, so write it as you would explain the type to a new colleague, not as a list of rules. Open with what the type is for, and with any notes on its frontmatter, before the first heading. Then give each section of the schema a heading of its own, in the schema's order and at the section's level, and put the advice on the section under it. A section needs its heading even where you have nothing to add.

   Name each section as the schema writes its heading: its text, its template, such as `## Item: ${name}`, its pattern between slashes, or `# ${title}` for a heading that the frontmatter key `title` gives. A heading can add the states of its section in parentheses, as `## Outcome (a closed issue)`. A heading inside a list item or a quote doesn't count, so a list can name sections freely. The command checks the headings against the sections, so the advice can't outlive a section that you rename or remove, and no error on a document prints the guidance. In this guidance, the heading of the attendees is a level too deep:

**`meeting.guidance.md`**

```markdown
Minutes record a meeting for the people who missed it. Write them on the day, while the decisions are fresh.

## Decisions

Record what the meeting settled, not what it discussed, so that someone who missed it can act on each decision.

### Attendees

List everyone who took part, by their full name.
```

```console
$ tramlines validate --schema meeting.yaml
meeting.guidance.md:7: error[TLMD_319]: heading `### Attendees` is level 3, and the section `Attendees` is level 2
1 error, 0 warnings
[exit 1]
```

With the heading at its level, the guidance passes:

**`meeting.guidance.md`**

```markdown
Minutes record a meeting for the people who missed it. Write them on the day, while the decisions are fresh.

## Decisions

Record what the meeting settled, not what it discussed, so that someone who missed it can act on each decision.

## Attendees

List everyone who took part, by their full name.
```

```console
$ tramlines validate --schema meeting.yaml
0 errors, 0 warnings
```

5. Give each `max` a `when-at-limit` text that tells the writer what to do with the content that doesn't fit within the limit, such as `Put each decision in the list that follows.`. Leave the count out of the text, because the limit holds the count. The text appears in an error on a hard limit, after the error's own words and `When at the limit:`, so that a writer who reads only the error learns where more content goes. tramlines adds no words of its own to the text, so write it in the language of the schema. The guide of a new document gives no limit, so where a writer needs to know a limit before writing, say so in the guidance. Use a `soft` limit for the usual length, which tramlines never checks, and a `hard` limit only where the structure needs the count, such as one list in a section.

6. Check a document, and read each failure. An error starts with the key of the criterion that the line breaks, such as `TL_74`, and ends with the rule that the line fails. The error for a shape quotes the text, then either the column where a template stops matching or the pattern that the text fails, then the line that the rule accepted in the complete example. The command doesn't print the guidance:

**`planning.md`**

```markdown
## Decisions

- Decided: the release moves to 3 November.
- We talked about the budget

## Attendees

- Ana Silva
- sam
```

```console
$ tramlines validate --schema meeting.yaml planning.md
planning.md:4: error[TL_74]: `We talked about the budget` fails at column 1: expected `Decided: `, found `We talked about the bud…`; an item of this kind reads `Decided: the release moves to 3 November.` (schema meeting, rule `decisions`)
planning.md:9: error[TL_74]: `sam` does not match `^[A-Z]\w+ [A-Z]\w+$`; an item of this kind reads `Ana Silva` (schema meeting, section "Attendees" block 1)
2 errors, 0 warnings
[exit 1]
```

7. To bring in a rule that existing documents don't follow yet, set `severity: warn` on it. Its failures are warnings, which don't change the exit code. Set it on the rule that fails: here, the unit rule under `each`. A `severity` on a block or a section reaches every rule inside it. On a section, it also covers the faults of the heading of the section, such as a heading that is missing, repeated, or out of place. For this reason, set it as close to the failing rule as you can. After the documents comply, set the severity to `error`, or remove the key.

**`meeting.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Decisions
    level: 2
    blocks:
      - kind: bullet-list
        rule-id: decisions
        each:
          template: "Decided: ${}."
  - heading: Attendees
    level: 2
    blocks:
      - kind: bullet-list
        each:
          severity: warn
          pattern: '^[A-Z]\w+ [A-Z]\w+$'
```

**`planning.md`**

```markdown
## Decisions

- Decided: the release moves to 3 November.

## Attendees

- Ana Silva
- sam
```

```console
$ tramlines validate --warnings --schema meeting.yaml planning.md
planning.md:8: warning[TL_74]: `sam` does not match `^[A-Z]\w+ [A-Z]\w+$`; an item of this kind reads `Ana Silva` (schema meeting, section "Attendees" block 1)
0 errors, 1 warning
```

8. When you rename a heading, list its former text under `renamed-from` on the section. A document with the old heading fails with an error that names the new one, and `tramlines validate --fix` rewrites the heading.

**`meeting.yaml`**

```yaml
line-limit: 0
sections:
  - heading: Decisions
    level: 2
    renamed-from: Outcomes
    blocks:
      - kind: bullet-list
        rule-id: decisions
        each:
          template: "Decided: ${}."
  - heading: Attendees
    level: 2
    blocks:
      - kind: bullet-list
        each:
          severity: warn
          pattern: '^[A-Z]\w+ [A-Z]\w+$'
```

9. Delete each marker that a document still holds from the scaffold of an earlier version of tramlines. That scaffold wrote the guidance of each part as a `<!-- tramlines:guidance … -->` line before it, or a `# tramlines:guidance …` comment before a frontmatter key, the states of a gated part as an `only` marker, and each optional part inside an `optional` region. Write the part that a guidance line guides, then delete the line; keep or delete the part that an `only` marker or a region holds, then delete the markers. A document that still contains one fails at that line:

**`review.md`**

```markdown
## Outcomes

<!-- tramlines:guidance Record what the meeting settled, not what it discussed. -->

- Decided: the venue is the town hall.

## Attendees

- Ana Silva
```

```console
$ tramlines validate --schema meeting.yaml review.md
review.md:1: error[TLMD_137]: heading `Outcomes` was renamed; it is now `Decisions` (schema meeting, section "Decisions")
review.md:3: error[TLMD_158]: a `tramlines:guidance` line is left here: write the part it guides, then delete the line
2 errors, 0 warnings
1 fixable with `--fix`
[exit 1]
```

## Troubleshooting

- `TL_74` on an example: a line of the complete example fails its rule. Fix the line, or the shape if the line is right. The error is on the example's own file.
- `TL_12` on `example`: a rule of the schema still carries an `example`, which no rule takes now. Delete it, and make sure that a complete example shows a line of the kind. See [TL_12][sokf:errors-schema#tl_12].
- `TL_65`: the example of a format fails the shape, the bans, or the key of the format. See [TL_65][sokf:errors-examples#tl_65].
- `TL_145`: a combination of states has no complete example. Write one beside the schema. See [TL_145][sokf:errors-example-files#tl_145].
- `TL_149`: the name of an example spells other states than its frontmatter. Rename the file, or correct its states. See [TL_149][sokf:errors-example-files#tl_149].
- `TL_137`: a `max` is a bare number. Write the map that the message shows, with a `when-at-limit` text. See [TL_137][sokf:errors-limits#tl_137].
- `TL_138`: the `when-at-limit` of a `max` is empty. Write the text that tells the writer what to do at the limit. See [TL_138][sokf:errors-limits#tl_138].
- `TLMD_316` to `TLMD_319`: a heading of the guidance is missing, names no section, is out of order, or stands at another level than its section. See [Errors: guidance][sokf:errors-guidance].
- `TLMD_158`, `TLMD_10`, and `TLMD_11`: a guidance line, an `only` marker, or an `optional` region is left in a document. See [Errors: markers][sokf:errors-keys-markers-scaffolds].
- `TLMD_137`: a heading still uses a former text, listed under `renamed-from`. Change it to the heading that the message names. See [TLMD_137][sokf:errors-keys-and-repairs#tlmd_137].

## See also

- [Schema keys][sokf:reference-schema-keys]
- [Errors][sokf:reference-errors]
- [Read an error and fix the document][sokf:how-to-read-a-finding]
- [Strict by default][sokf:explanation-strict-by-default]
- [Complete examples and the skeleton][sokf:explanation-scaffolds]
- [Section 7 of the core specification][sokf:tramlines:tramlines-spec#7-examples-and-guidance]

<!-- sokf:links -->

[sokf:errors-example-files#tl_145]: /docs/reference/errors-example-files.md#tl_145
[sokf:errors-example-files#tl_149]: /docs/reference/errors-example-files.md#tl_149
[sokf:errors-examples#tl_65]: /docs/reference/errors-examples.md#tl_65
[sokf:errors-guidance]: /docs/reference/errors-guidance.md
[sokf:errors-keys-and-repairs#tlmd_137]: /docs/reference/errors-keys-and-repairs.md#tlmd_137
[sokf:errors-keys-markers-scaffolds]: /docs/reference/errors-keys-markers-scaffolds.md
[sokf:errors-limits#tl_137]: /docs/reference/errors-limits.md#tl_137
[sokf:errors-limits#tl_138]: /docs/reference/errors-limits.md#tl_138
[sokf:errors-schema#tl_12]: /docs/reference/errors-schema.md#tl_12
[sokf:explanation-scaffolds]: /docs/explanation/examples.md
[sokf:explanation-strict-by-default]: /docs/explanation/strict-by-default.md
[sokf:how-to-label-units]: /docs/how-to/label-units.md
[sokf:how-to-read-a-finding]: /docs/how-to/read-a-finding.md
[sokf:how-to-share-line-formats]: /docs/how-to/share-line-formats.md
[sokf:how-to-write-line-shapes]: /docs/how-to/write-line-shapes.md
[sokf:reference-errors]: /docs/reference/errors.md
[sokf:reference-schema-keys]: /docs/reference/schema-keys.md
[sokf:tramlines:tramlines-spec#7-examples-and-guidance]: /knowledge/spec/tramlines-spec.md#7-examples-and-guidance
