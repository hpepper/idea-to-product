---
name: readable-ids
description: Name example IDs and labels with self-explaining prefixes, never letter codes. Use when writing test data, examples, documentation, running notes, reports, or findings that label stories, tasks, requirements, increments, criteria, questions, defects, or review findings.
---

# Readable IDs

A reader must see what an ID refers to without guessing.

## Prefixes

| Item | Prefix | Example |
| --- | --- | --- |
| Acceptance criterion | `Criterion-` | `Criterion-1` |
| Blocking review finding | `Blocker-` | `Blocker-1` |
| Change request | `Change-request-` | `Change-request-1` |
| Defect | `Defect-` | `Defect-1` |
| Increment | `Inc-` | `Inc-2` |
| Major review finding | `Major-` | `Major-1` |
| Minor review finding | `Minor-` | `Minor-1` |
| Nit review finding | `Nit-` | `Nit-1` |
| Other finding | `Finding-` | `Finding-1` |
| Question | `Q-` | `Q-1` |
| Requirement | `Req-` | `Req-1` |
| Story | `Story-` | `Story-1` |
| Task | `Task-` | `Task-1` |
| Voice entry | `Voice-<Voice>-` | `Voice-Customer-1` |

- Use the plain prefix of the table, for example `Defect-4`, not `Command-line-defect-1`; say the area in the text instead.
- In project documents, criteria and voice entries carry their owner's prefix in front, for example `AREA-STORY-00002-Criterion-1` and `AREA-Voice-Customer-7`; the bare `Criterion-` and `Voice-` forms are for examples and test data.
- Review and test labels such as `Blocker-1`, `Defect-1`, and `Change-request-1` are used as they are, in reports and running notes.
- Number each kind once across a project, in the order found, so a label is never reused.

## Rules

- Never use a letter-code prefix, whether one letter or an abbreviation of several, for example `S-1`, `T-1`, `R-1`, `I-1`, `F-1`, `AC-1`, `TU-1`, `RCR-1`, `B-1`, or `M-1`.
- Spell the prefix out as a word, for example `Defect-10`, not `TU-1`.
- `Q-` for questions is the only allowed short prefix.
- Keep real IDs from existing documents as they are, for example `T-53` in an existing plan.
- Keep the product owner's own documents as they are; propose a change instead of making one.
- When a report from another agent holds a letter-code label, translate the label before passing the report on.
