---
type: Schema
id: schema-idea
title: Idea schema
description: An idea records something that the project might do and what it would be good for, before anyone has decided to do it, with whatever is known so far and (when closed) what became of it.
---

```yaml
line-limit: 0
root: /knowledge/ideas

guidance: >
  An idea records something that the project might do, which nobody has yet decided to do,
  or for which nobody can yet say when it is done. Ideas are in `/knowledge/ideas`. Each
  document holds one idea, and one paragraph is a complete idea, so that an idea costs
  little to record. Work that is wanted, and whose acceptance criteria can be written, is
  an issue, because an issue can be filed before it is planned. An idea holds no decision,
  no plan, and no criterion, and it promises nothing, so no other document relies on it.
  Its reader wasn't in the session that raised it. The issue or the story that takes an
  idea up states the need itself, and the idea then closes. An idea is history, as an
  issue is.

# An idea is history, so no code or test cites one.
markers: []

links:
  - rel: relates-to
    min: 0
    guidance: A relates-to link points to another idea or an issue that touches the same subject.

lifecycle:
  - key: state
    states: [open, closed]
    path: true
    archived: [closed]
    guidance: >
      An idea is open until an issue or a story takes it up, or the developers drop it. It
      then closes, and a closed idea doesn't change. The idea's folder has the name of its
      state, and `sokf graph` shows a closed idea only with `--archived`.

frontmatter:
  type:
    const: Idea
  id:
    template: "idea-${:seq}-${:slug}"
  title:
    guidance: The title names the idea in a few words.
    example: Rules for one directory
  description:
    example: A project keeps its own rule sets, which the plumber applies only to the messages that come from the project's directory.

sections:
  - heading: { from: title }
    level: 1
    guidance: >
      This section is the idea: what the project might do, and what that would be good
      for. It stands alone, because many ideas need no more. Each further reason is a
      sentence of its own.
    blocks:
      - kind: prose
        example: "This idea is to let a project keep its own rule sets, which the plumber applies only to the messages that come from the project's directory. A project whose compiler prints its errors in a form of its own then has a rule set for that form, and the rule set matches no text in another directory."
      - kind: bullet-list
        optional: true
        guidance: >
          An idea with further sections has a contents list, with one item for each
          level-2 section, in order. Each item links to the section's heading.
        each:
          template: "[${}](#${:slug})"
          example:
            - "[Details](#details)"
            - "[Open questions](#open-questions)"

  - heading: Details
    level: 2
    optional: true
    subheadings-open: true
    guidance: >
      This section holds what is known so far, in the form that fits it: what prompted the
      idea, how it might work, and the variants of it. Each of these has a paragraph, a
      list, or a subsection of its own. The section records what was thought, not what
      was decided, because the issue that takes the idea up holds the decisions.
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        example: "A user's rules are in one file, `lib/plumbing` in the home directory, and the plumber applies them to every message. The rules language can limit a rule set to one directory, with a pattern such as `wdir matches '/usr/rob/src'`, but each user of the project then copies the rule sets into `lib/plumbing` by hand."
      - kind: bullet-list
        optional: true
        repeat: true
        example:
          - "**A rules file in the directory**: The plumber reads a file `plumbing` in the working directory of each message, and tries its rule sets before the user's own."
          - "**An include in the user's rules**: The user's `lib/plumbing` includes the project's rules file with `include`, and each rule set of that file has a pattern on the working directory."
      - kind: numbered-list
        optional: true
        repeat: true
        example:
          - "The plumber reads the working directory from the header of the message."
          - "The plumber tries the rule sets of the file `plumbing` in that directory, and then the user's own."
      - kind: code
        lang: any
        optional: true
        repeat: true
        example: |
          type is text
          data matches '[a-zA-Z0-9_\-./]+\.err:[0-9]+'
          plumb to edit
      - kind: table
        optional: true
        repeat: true
        columns-open: true
        columns: []
        example-columns: [Variant, Who writes the rule sets]
        each:
          example:
            - "A rules file in the directory | The project, once"
            - "An include in the user's rules | The project, once, and each user adds the include"

  - heading: Open questions
    level: 2
    optional: true
    guidance: >
      This section lists what has to be answered before the idea can become an issue. An
      answer moves into the Details section, and its question leaves the list. A closed
      idea keeps the questions that were open when it closed.
    blocks:
      - kind: bullet-list
        guidance: Each item is one question, in one sentence.
        each:
          pattern: '^[A-Z`].*\?$'
          example:
            - "Does the plumber read the directory's file at each message, or only after the file changes?"
            - "Which rule set decides where a message goes when a rule set of the directory and a rule set of the user both match?"

  - heading: Outcome
    level: 2
    only: { state: [closed] }
    guidance: >
      This section says what became of the idea. Where issues or stories took it up, it
      links each of them and says which part of the idea each one holds. Where the
      developers dropped the idea, it gives the reason, and each further reason is a
      sentence of its own. A dropped idea that a developer would expect the system to do
      is also an item of the non-goals.
    blocks:
      - kind: prose
        example: "The issue on [the rules of one directory][sokf:issue-005-feature-directory-rules] took the idea up, with a rules file in the directory. The developers dropped the include in the user's rules, because its rule sets apply in every directory."
```
