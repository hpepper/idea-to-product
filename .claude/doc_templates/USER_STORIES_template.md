# User Stories

## Introduction

### Purpose

<!-- 1-2 sentences: which product or feature these story cards capture, and who reads them. -->

### References

<!-- Bullet list of external links/references, for example the PRD, SRS, or FIP. -->

### Vocabulary

<!-- Bullet list of uncommon terms. Alphabetical. -->

- Acceptance criterion: Observable condition that shows the story is done, stated in the user's terms; identified by `FEAT-STORY-nnnnn-Criterion-n`.
- Active story: Story in scope for planning and implementation.
- Architecture story: As an architect I need to <change> to <quality goal>.
- Retired story: Story no longer wanted; kept so its requirements can be retired or reparented.
- Story card: Captured idea with its root reason, before requirements exist.
- Technical debt story: As a developer I need to <change> to <quality goal>.
- User story: As a <role>, I want <goal> so that <purpose>.
- VoC: Voice of customer; the source quote or request behind the story, with the ID of its voice entry, `FEAT-Voice-<Voice>-n`.

## Scope

<!-- Optional. In scope, out of scope, constraints, and assumptions; out of scope may also be its own section. -->
<!-- A bullet that covers a voice entry instead of a story ends with `(from FEAT-Voice-<Voice>-n)`. -->
<!-- Every voice entry is named by a story VoC field or by such a scope bullet. -->

## Story group XXX

### Story sub group YYY

#### FEAT-STORY-nnnnn - As a <role>, I want <goal> so that <purpose>

<!-- The business-analyst owns every field except Requirements. -->
<!-- The architect owns the Requirements field only. -->
<!-- Never delete a story or reuse its ID; set Status to retired instead. -->
<!-- Never renumber, delete, or reuse an acceptance criterion ID; retire a dropped criterion instead: -->
<!-- - FEAT-STORY-nnnnn-Criterion-3 (retired): <text> -->
<!-- A retired criterion is never planned, tested, or reported as a traceability gap. -->
<!-- Number new criteria after the highest number the story has used. -->

- Status: <!-- active | retired -->
- Priority: <!-- Critical | Value adding | Nice to have -->
- Description:
- VoC: <!-- FEAT-Voice-<Voice>-n: the quoted voice entry; several IDs separated by commas. A product owner request without a voice entry gives the date instead of an ID. -->
- Acceptance criteria:
  - FEAT-STORY-nnnnn-Criterion-1: <!-- One observable, testable condition per bullet, each with its own ID. -->
- Dependent on: <!-- FEAT-STORY-nnnnn IDs, or none. -->
- Change note: <!-- One line on what changed in the last revision, or empty for a new story. -->
- Requirements: <!-- Filled by the architect: FEAT-TYPE-nnnnn IDs this story maps to. Empty for a new story. -->
