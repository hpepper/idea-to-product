# Editor Requirements

## Introduction

### Purpose

Technical requirements for the editor, its GUI editor, its TUI editor, and its shared core, derived from the story cards in [USER_STORIES.md](USER_STORIES.md).
Readers are the planner, the developers, and the testers of the editor.
Each requirement ID and story ID starts with a scope prefix, see ID prefix in [Vocabulary](#vocabulary).

### Scope

- In scope: editing and viewing of SAD XML projects with the editor, built in one `editor/` Cargo workspace.
  - GUI editor: native Linux app, later local web app.
  - TUI editor: terminal app.
  - Core: UI-independent, shared by the GUI editor and the TUI editor.
- Out of scope: multi-user service, authentication of users, storage formats other than SAD XML, the `sad2md` release container script `devtools/scripts/release_sad2md_in_docker.sh`, the `tui_editor` proof of concept.
  - Product owner answer on 2026-11-25, quoted: "leave the root scripts alone".
  - No requirement covers the repository-root build scripts; ALL-AR-00025 and ALL-AR-00034 cover the `gui_editor` build only.
- Included files: the editor loads Component and Team elements and writes back Component elements only,
  see CORE-FR-00042, CORE-FR-00043, CORE-FR-00044, UI-FR-00045.
  The product owner states this scope may change in the future.
- Adopted defaults for the business-analyst open questions:
  - 2: Detect external file changes and ask before overwriting, see UI-FR-00009.
  - 3: Fixed autosave interval of 60 seconds, see CORE-FR-00007.
  - 4: No replica grouping in the first release, see UI-FR-00023.
  - 6: Fedora, current release, on Wayland and X11, see GUI-AR-00004.
  - 8: Answered on 2026-11-26: option a, `sad_xml_sql/tests/software_architecture_documentation.dtd` is the SAD DTD, see CORE-AR-00001 and the SAD DTD vocabulary entry.
    - Product owner answer, quoted: "a: adopt existing DTD".

# TODO are you insane do you even knwo what a scope section is for?it describes what is in scop and what is out of scope, you fucking do no put anotation in here about when something was decided. What needs to be changed in the agendt definitions to avoid this shit.

### Vocabulary

- Address: Element ID in the form `a.b.c.d`, each part a decimal number from 0 to 255.
- Build output directory: Directory in which the build writes the compiled artifacts of a crate.
- Build run: Build, test, or check run for the checked crates on a developer machine, including the build of the tool image.
- Checked crates: The `gui_editor`, `sad2md`, `sad_xml_sql`, and `tui_editor` crates.
- Checked dependency graph: Resolved dependency graph of a checked crate, with all features and dev-dependencies, for the target `x86_64-unknown-linux-gnu`.
- Committed: Tracked by git in the `idea-to-product` repository, in any top-level directory.
- Core: Project model, XML reader, XML writer, and in-memory project store.
- Dependency cache directory: Repository-local directory in which the build keeps the fetched dependency sources and the registry index.
- Dev account: Host account under which the developer works on the development machine, product owner term "devaccount".
- DTD rules: Element order, required elements, and required attributes of the SAD DTD, plus the field rules of CORE-AR-00013.
- Editor: The product: the GUI editor, the TUI editor, and the core that both front ends share.
- FileId: Number in `<Document><FileId>` that identifies a project.
- GUI editor: Front end of the editor with a graphical user interface, as a native app and as a web app.
- ID prefix: Scope of a requirement or story, the first part of its ID, for example `CORE-FR-00004`.
  - `ALL`: the GUI editor, the TUI editor, and the core, for example build, languages, and security.
  - `CORE`: the core only, for example storage, atomic save, and the project model.
  - `UI`: behaviour that both the GUI editor and the TUI editor show.
  - `GUI`: the GUI editor only.
  - `TUI`: the TUI editor only.
  - The number after the type is unique across all prefixes.
- Included file: SAD XML file named by an `<Include>` element of the including project file.
- Rootless container engine: Container engine whose daemon or process runs under a host user other than root, so that every container process maps to that user or to a subordinate uid of that user.
  - A container process may run as uid 0 inside the user namespace of the container; that uid holds no root privilege on the host.
- SAD: Software Architecture Documentation.
- SAD DTD: `sad_xml_sql/tests/software_architecture_documentation.dtd`, version 0.1.0.
- Session: One run of the editor, with one or more loaded projects.
- Supported platform: Operating system and processor architecture on which the project verifies the build or the run of an app, see ALL-AR-00060 and ALL-AR-00050.
  - The project gives no build or run commitment for any other platform.
- Skipped edit: Edit to a Component or Team element loaded from an included file,
  which no save writes to that file.
- SRS: Software Requirements Specification.
- STS: Software Testing Specification.
- Test output directory: Git-ignored directory of a crate that receives the files the tests of that crate write.
- Tool image: Build image of ALL-AR-00034.
- TUI editor: Front end of the editor with a text user interface in a terminal.

### References

- Story cards: [USER_STORIES.md](USER_STORIES.md)
- Design and implementation decisions, with the options and the reason for each choice: [DESIGN.md](DESIGN.md)
- Opportunity assessment: [02_opportunity_assesmemt.md](02_opportunity_assesmemt.md)
- SAD DTD: [software_architecture_documentation.dtd](../../sad_xml_sql/tests/software_architecture_documentation.dtd)
- SAD concepts: [SoftwareArchitectureDocumentationOverview.md](../../docs/SoftwareArchitectureDocumentationOverview.md)
- Shared model library: [sad_xml_sql](../../sad_xml_sql/src/lib.rs)
- Requirement format: [requirements-writing skill](../../.claude/skills/requirements-writing/SKILL.md)

### Overview

- [Traceability matrix](#traceability-matrix): story to requirement mapping.
- [Architecture and interface overview](#architecture-and-interface-overview): components and context.
- [Requirements](#requirements): functional and architectural requirements.
- [Interfaces](#interfaces): protocols, formats, and error handling.
- [Design decisions](#design-decisions): pointer to the decisions in DESIGN.md.
- [Risks](#risks): technical risks and mitigations.
- [Open questions](#open-questions): questions for the product owner.

## Traceability matrix

| Story | Requirements |
| --- | --- |
| UI-STORY-00001 | CORE-AR-00001, CORE-AR-00012, CORE-AR-00013, CORE-AR-00027, CORE-FR-00001, CORE-FR-00002, CORE-FR-00003, CORE-FR-00042 |
| UI-STORY-00002 | CORE-AR-00001, CORE-AR-00002, ALL-AR-00030, CORE-FR-00004, CORE-FR-00005, UI-FR-00006, UI-FR-00009, UI-FR-00045, CORE-FR-00046, UI-FR-00047, UI-FR-00048, UI-FR-00049 |
| CORE-STORY-00003 | CORE-AR-00007, UI-AR-00029, CORE-FR-00007, CORE-FR-00008, UI-FR-00009, UI-FR-00047, UI-FR-00048 |
| UI-STORY-00004 | UI-FR-00010, CORE-FR-00011, CORE-FR-00012, CORE-FR-00013 |
| UI-STORY-00005 | CORE-FR-00013, UI-FR-00014, CORE-FR-00015, UI-FR-00016, UI-FR-00045 |
| UI-STORY-00006 | CORE-FR-00011, CORE-FR-00017, UI-FR-00018, UI-FR-00019 |
| UI-STORY-00007 | CORE-FR-00011, UI-FR-00020, CORE-FR-00021, CORE-FR-00022 |
| UI-STORY-00008 | CORE-AR-00016, UI-AR-00028, UI-FR-00024 |
| UI-STORY-00009 | UI-FR-00023 |
| UI-STORY-00010 | UI-FR-00025, UI-FR-00026 |
| UI-STORY-00011 | UI-FR-00026, UI-FR-00027, UI-FR-00028 |
| UI-STORY-00012 | UI-FR-00029 |
| UI-STORY-00013 | UI-FR-00030 |
| UI-STORY-00014 | UI-FR-00026, UI-FR-00031 |
| GUI-STORY-00015 | GUI-FR-00032, GUI-FR-00033 |
| UI-STORY-00016 | CORE-FR-00034, CORE-FR-00035 |
| UI-STORY-00017 | CORE-FR-00036, CORE-FR-00037, UI-FR-00038 |
| UI-STORY-00018 | UI-FR-00039, UI-FR-00040 |
| GUI-STORY-00019 | GUI-AR-00004, GUI-AR-00062 |
| GUI-STORY-00020 | GUI-AR-00005, GUI-AR-00062, GUI-FR-00041 |
| CORE-STORY-00021 | CORE-AR-00010, CORE-AR-00011, CORE-AR-00012, CORE-AR-00013, CORE-AR-00014, ALL-AR-00015, CORE-AR-00016, UI-AR-00029, CORE-AR-00031, CORE-AR-00035 |
| CORE-STORY-00022 | CORE-AR-00007, CORE-AR-00008, CORE-AR-00009, UI-FR-00006 |
| GUI-STORY-00023 | GUI-AR-00017, GUI-AR-00018, GUI-AR-00019, GUI-AR-00020 |
| GUI-STORY-00024 | GUI-AR-00021 |
| ALL-STORY-00025 | CORE-AR-00009, ALL-AR-00015, ALL-AR-00023, ALL-AR-00058 |
| CORE-STORY-00026 | CORE-AR-00035, UI-FR-00009, CORE-FR-00043, CORE-FR-00044 |

CORE-STORY-00026 holds the included-file write split from UI-STORY-00002 on 2026-11-25, product owner answer, quoted: "go with the default".

Traceability gaps:

- Secondary: ALL-AR-00025, supply-chain hygiene.
  - No story asks for ALL-AR-00025; the repository security policy mandates the requirement.
- Secondary: ALL-AR-00032, committed program code in Rust.
  - No story asks for ALL-AR-00032; the product owner mandates the requirement as a process parameter.
- Secondary: ALL-AR-00033, committed scripts in Bash.
  - No story asks for ALL-AR-00033; the product owner mandates the requirement as a process parameter.
- Secondary: ALL-AR-00034, build image derived from the pinned official Rust image.
  - No story asks for ALL-AR-00034; the product owner mandates the requirement as a process parameter.
- Secondary: ALL-AR-00036, version bump on change.
  - No story asks for ALL-AR-00036; the product owner mandates the requirement as a process parameter.
- Secondary: ALL-AR-00037, zero lint warnings in the four crates.
  - No story asks for ALL-AR-00037; the product owner mandates the requirement as a process parameter.
- Secondary: ALL-AR-00038, standard formatting in the four crates.
  - No story asks for ALL-AR-00038; the product owner mandates the requirement as a process parameter.
- Secondary: ALL-AR-00039, GUI-AR-00040, ALL-AR-00041, GUI-AR-00042, ALL-AR-00043 to ALL-AR-00045, ALL-AR-00047, and ALL-AR-00059, build and supply-chain policy.
  - No story asks for ALL-AR-00039, GUI-AR-00040, ALL-AR-00041, GUI-AR-00042, ALL-AR-00043 to ALL-AR-00045, ALL-AR-00047, or ALL-AR-00059; product owner answers on 2026-11-24 and 2026-11-25 mandate the requirements, see [Build and supply chain](#build-and-supply-chain).
- Secondary: ALL-AR-00060 and ALL-AR-00050, x86_64 Linux as the only supported platform for build and run.
  - No story asks for ALL-AR-00060 or ALL-AR-00050; the product owner mandates the requirements as a process parameter on 2026-11-25.
  - GUI-STORY-00019 and the story Out of Scope entry "Native app on platforms other than Linux" agree, but cover the native `gui_editor` only, so neither is the trace source.
- Secondary: ALL-AR-00051, dev account access to rootless container engines only.
  - No story asks for ALL-AR-00051; the product owner mandates the requirement on 2026-11-25 and restates the requirement on 2026-11-26.
- Secondary: ALL-AR-00052, no `sudo` access for the dev account.
  - No story asks for ALL-AR-00052; the product owner mandates the requirement on 2026-11-26, answer to open question 22.
- Secondary: ALL-AR-00061, build scripts start containers on rootless Docker only.
  - No story asks for ALL-AR-00061; the product owner mandates the requirement on 2026-12-04, "Remove all attempts at using rootful docker, it must never be used. Please ensure that we never use rootful docker".
- Secondary: ALL-AR-00053, no committed code generated by the Rust toolchain.
  - No story asks for ALL-AR-00053; the product owner mandates the requirement on 2026-11-26, answer "c: never commit them".
- Secondary: ALL-AR-00054, script interpreter line limited to the three exact lines `#!/bin/bash`, `#!/usr/bin/bash`, and `#!/usr/bin/env bash`.
  - No story asks for ALL-AR-00054; the product owner mandates the requirement on 2026-11-26, answer "a: restrict paths", amended by the answers to open questions 24 and 25.
- Secondary: ALL-AR-00055, zero shellcheck findings in the scripts of the checked crates.
  - No story asks for ALL-AR-00055; the product owner mandates the requirement in the answer to open question 26, "b: checked crates only".
- Secondary: ALL-AR-00056, a same-line reason comment on every shellcheck `disable` directive in the scripts of the checked crates.
  - No story asks for ALL-AR-00056; the product owner mandates the requirement in the answer to open question 27, "c: only with a reason".
- Secondary: ALL-AR-00057, time-limited exemption of the `hashbrown` 0.12 duplicate in `sad2md`, `sad_xml_sql`, and `tui_editor`.
  - No story asks for ALL-AR-00057; the product owner mandates the requirement in the instruction of 2026-11-28, see [Build and supply chain](#build-and-supply-chain).
- Orphaned requirements: none.
- Stories without a requirement: none.
- Removed: GUI-AR-00006 and GUI-AR-00022, together with the web app architecture decision.
  - The IDs stay retired.

## Architecture and interface overview

The native GUI editor runs the egui UI and the core in one process.
The TUI editor runs the terminal UI and the core in one process.
The implementation of the core is in [DESIGN.md](DESIGN.md).
The web app architecture is not decided; the web app is outside the first release.

```mermaid
flowchart LR
  user[Maintainer or reader]
  tools[sad2md, aws2xml, git]
  files[(SAD XML project files)]
  subgraph editor
    gui[egui UI]
    tui[Terminal UI]
    core[Core]
  end
  user --> gui
  user --> tui
  gui --> core
  tui --> core
  core -->|read, atomic write| files
  tools -->|read, write| files
```

| Component | Status | Responsibility |
| --- | --- | --- |
| Core | Changed | UI-independent XML read and write, DTD rule check, project model, ID allocation, shared by both front ends. |
| egui UI | New | GUI editor front end: edit mode, view mode, panes, windows, diagrams, search, filters. |
| SAD XML project files | Existing | Source of truth, one file per project. |
| Terminal UI | New | TUI editor front end; the functions follow from TUI stories, none yet. |

## Requirements

Priority follows the highest priority among the traced stories.
Requirements traced only to GUI-STORY-00023 or GUI-STORY-00024 are Critical for the web release.

### Storage

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| CORE-AR-00001 | The core shall use SAD XML files that follow the SAD DTD as the only persistent project store. | UI-STORY-00001, UI-STORY-00002 | Critical | Inspection |
| CORE-AR-00002 | `sad2md` and `sad_xml_sql` shall process every file saved by the editor without error. | UI-STORY-00002 | Critical | Test |
| CORE-AR-00007 | When a save is interrupted at any point, the project file shall contain either the complete previous content or the complete new content. | CORE-STORY-00003, CORE-STORY-00022 | Critical | Test, kill during save |
| CORE-AR-00008 | A save shall keep the permission mode bits of the existing project file. | CORE-STORY-00022 | Critical | Test |
| CORE-AR-00009 | The editor shall write project data only to project files and to temporary files in the same directory, with permission mode bits no wider than the project file. | CORE-STORY-00022, ALL-STORY-00025 | Critical | Test, inspection |
| ALL-AR-00030 | Each commit that merges into `master` shall keep the `sad2md` and `tui_editor` test suites passing. | UI-STORY-00002 | Critical | Test |
| CORE-AR-00035 | The editor shall write an included file only when the resolved path, after symlink resolution at write time, is inside the directory of the including project file. | CORE-STORY-00021, CORE-STORY-00026 | Critical | Test, traversal and symlink swap fixtures |
| CORE-FR-00001 | When the user selects a SAD XML file, the editor shall load every Component, ViewPacket, ComponentRelation, Behavior, Team, Requirement, and Include element into the session. | UI-STORY-00001 | Critical | Test |
| CORE-FR-00002 | When a file fails XML parsing or the DTD rules, the editor shall reject the whole file with an error naming the file path, line, column, and failed rule. | UI-STORY-00001 | Critical | Test |
| CORE-FR-00003 | The editor shall open a project file without writing to the file. | UI-STORY-00001 | Critical | Test, compare hash and mtime |
| CORE-FR-00004 | On a save request, the editor shall write each modified project to the file the project was loaded from. | UI-STORY-00002 | Critical | Test |
| CORE-FR-00005 | A save without edits shall preserve every element, attribute, and text value that the SAD DTD defines in the loaded file. | UI-STORY-00002 | Critical | Test, canonical XML compare |
| UI-FR-00006 | Before writing, the editor shall check the project against the DTD rules and, on failure, keep the existing file and show the failing element ID. | UI-STORY-00002, CORE-STORY-00022 | Critical | Test |
| CORE-FR-00007 | With unsaved changes, the editor shall save the project within 60 seconds of the first unsaved change. | CORE-STORY-00003 | Value adding | Test |
| CORE-FR-00008 | Without unsaved changes, the editor shall not write the project file. | CORE-STORY-00003 | Value adding | Test |
| UI-FR-00009 | Before each save, including autosave, the editor shall ask the user before overwriting a file that changed on disk since the last load or save. | UI-STORY-00002, CORE-STORY-00003, CORE-STORY-00026 | Critical | Test |
| CORE-FR-00042 | From an included file, the editor shall load only the Component and Team elements into the editor session, with no change to the `sad2md` output for that file. | UI-STORY-00001 | Critical | Test, `sad2md` golden tests |
| CORE-FR-00043 | When a save writes an included file, the editor shall write to that file only the Component elements loaded from that file. | CORE-STORY-00026 | Critical | Test |
| CORE-FR-00044 | When a save writes an included file, the editor shall keep the Document, Include, Team, ViewPacket, ComponentRelation, Behavior, and Requirement elements of that file unchanged. | CORE-STORY-00026 | Critical | Test, canonical XML compare |
| UI-FR-00045 | When the user selects Save, directly or through exit, while the session holds a skipped edit, the editor shall show a warning that names the address and the source file of each element with a skipped edit. | UI-STORY-00002, UI-STORY-00005 | Critical | Test: direct Save shows a non-modal warning; exit shows a modal warning that lets the user cancel the exit; autosave shows no warning |
| CORE-FR-00046 | The core shall return every save failure as an error value that names the project file and the failure cause. | UI-STORY-00002 | Critical | Test, read-only directory and full disk fixtures |
| UI-FR-00047 | When a save fails, the editor shall show the user the error of CORE-FR-00046. | UI-STORY-00002, CORE-STORY-00003 | Critical | Test |
| UI-FR-00048 | After a failed save, the editor shall keep the project marked as modified. | UI-STORY-00002, CORE-STORY-00003 | Critical | Test |
| UI-FR-00049 | After a failed save request, the editor shall keep the edit view open with the unsaved changes. | UI-STORY-00002 | Value adding | Test: a save request that fails leaves the edit view open with the unsaved changes |

TOOD fix this AI generated shit show. Update the requirements skill to adhere to a correct req doc formatting, including where to put requirement notes.

Included files:

- Source: product owner decision, quoted: "only components and teams are read from an include file and only those are written back.
  This may change in the future."
- The product owner answer to open question 9 corrects the write-back part, quoted: "CORE-FR-00043 is wrong, it should state: When a save writes an included file, the editor shall write to that file only the Component loaded from that file."
  CORE-FR-00043 reads "Component" as "Component elements".
  The read part stays: CORE-FR-00042 loads Component and Team elements.
- No save writes Team elements to an included file.
  CORE-FR-00044 keeps the Team elements of an included file unchanged, including Team `Member`.
- Stability of CORE-FR-00042, CORE-FR-00043, CORE-FR-00044, UI-FR-00045: Low.
  The product owner states the scope may change.
- CORE-FR-00001 applies to the project file the user selects.
  CORE-FR-00042 limits the editor session to Component and Team elements of an included file.
- CORE-FR-00042 follows the product owner answer to open question 5.
  The implementation is [DD-008](DESIGN.md#dd-008-editor-only-reader-option-for-included-files).
- CORE-FR-00043 depends on CORE-AR-00014 and CORE-AR-00035.
- CORE-FR-00044 follows the product owner answer to open question 6.
  The SAD DTD requires `ViewPacket+` in every file, so a file with only Component elements fails the DTD rules.
- CORE-FR-00044 keeps Team elements as the included file defines them on disk, because the `sad_xml_sql` model does not hold Team `Member`.
- Product owner answer to open question 13 on 2026-11-25, option a of [DD-001](DESIGN.md#dd-001-external-change-of-an-included-file), quoted: "provide a prompt of file changed on disk with an option to overwrite".
  UI-FR-00009 applies to each included file before a save writes that file.
  The prompt names the included file.
  When the user declines, the save leaves that included file as the file is on disk.
  When the user confirms, CORE-FR-00044 keeps the other elements as the included file holds them on disk at write time.
  The save therefore overwrites only the Component elements of the included file.
- UI-FR-00045 follows the product owner answers to open questions 7 and 11.
  The editor allows edits to Component and Team elements of included files.
  Until a save writes included files, every save skips both.
  After that, every save still skips the Team edits, CORE-FR-00043.
- UI-FR-00045 covers Team edits of included files, so no edit is lost silently.
- Autosave, CORE-FR-00007, skips the skipped edits without a warning.
  The user gets the warning on the next explicit Save or exit.
- Product owner decision: a skipped edit does not count as an unsaved change for CORE-FR-00007 and CORE-FR-00008.
  Autosave therefore does not rewrite an unchanged file every 60 seconds.
- Product owner decision: UI-FR-00045 shows the warning on an explicit Save or exit, also when CORE-FR-00008 leaves every file unwritten.
- Product owner answer to open question 12: the warning of UI-FR-00045 is non-modal on a direct Save.
  On exit, the warning is modal and lets the user cancel the exit, because a non-modal warning closes with the window.
- Skipped edits stay in the session until the session ends, so each explicit Save or exit repeats the warning.
- A crash before the next explicit Save or exit loses the skipped edits without a warning, like every other unsaved change.
- CORE-AR-00035 repeats the CORE-AR-00014 check at write time, because a symlink can change between load and save.

Save failures:

- UI-FR-00006 covers a DTD rule failure before the write;
  CORE-FR-00046, UI-FR-00047, UI-FR-00048 cover every other save failure,
  for example a failed open, write, flush, or rename.
- CORE-FR-00046 applies to `tui_editor` through the shared core, [DD-003](DESIGN.md#dd-003-hardened-shared-library).
- UI-FR-00048 keeps the next autosave attempt,
  because CORE-FR-00008 writes only with unsaved changes.
- Source: tester finding in `tui_editor/src/work.rs` line 314.
- UI-FR-00049 follows a product owner answer on 2026-11-26.
  - Question, quoted: "After the failed save, should tui_editor go back to the previous pane, as it always has, or stay in the editor pane so you can press F7 again right away?"
  - Product owner answer, quoted: "b: stay in editor".
  - Option b, quoted: "A failed F7 keeps the editor pane open so you can retry at once; the developer changes the F7 handler and tests."
  - UI-FR-00049 traces to UI-STORY-00002 only, because a save request is explicit and CORE-STORY-00003 covers autosave.
  - Priority Value adding is the architect's choice, because the product owner gave none and the edits stay in the session after a failed save.
- After a successful F7 save, `tui_editor` returns to the previous pane.
  - The return is existing behaviour that the product owner answer leaves unchanged, not a requirement.

CORE-FR-00005 note:

- The product owner accepts the losses in [Known save limitations](#known-save-limitations) for the first release.
- CORE-FR-00005 stays the target; the accepted losses are known exceptions,
  and the round-trip tests exclude only those items.

#### Known save limitations

The `sad_xml_sql` reader reads none of the elements below from any file,
so a save of the including project file drops them.
Included files are not written yet, so included files lose nothing today.
The product owner accepts these losses as a known limitation,
in the answer to open question 8.

| Dropped item | Conflict with UI-STORY-00002 criterion | Conflict with requirements |
| --- | --- | --- |
| Team `Member` | None; the criterion names components, viewpackets, and relations only. | CORE-FR-00001, CORE-FR-00005; the including project file only, because CORE-FR-00044 keeps Team elements of an included file unchanged. |
| Top-level `Requirement` | None; the criterion names components, viewpackets, and relations only. | CORE-FR-00001, CORE-FR-00005. |
| ViewPacket `ChildViewPacketId`, `ParentViewPacketId`, `SiblingViewPacketId` | Yes: each viewpacket stays, but the viewpacket loses the links to other viewpackets. | CORE-FR-00005. |
| ViewPacket `DiagramKey` | Yes: each viewpacket and each ComponentRelation stays, but a relation whose `Key` matches only a dropped `DiagramKey` no longer belongs to any viewpacket diagram. | CORE-FR-00005. |
| XML comments, in any file | None. | None; the SAD DTD defines no comments, so CORE-FR-00005 does not cover comments. |

Behavior `DiagramKey` is not a loss: the save writes Behavior `DiagramKey` back exactly as in the source.
The accepted loss is ViewPacket `DiagramKey` only, which the `sad_xml_sql` reader never reads.

Consequences of the accepted losses:

- The UI-STORY-00002 criterion for a save without edits is knowingly not fully met.
  The criterion reads: "Opening, then saving without edits, keeps every component, viewpacket, and relation."
  The ViewPacket `DiagramKey` and viewpacket link losses cause the gap.
  The business analyst aligns the story criterion when the product owner asks.
- CORE-FR-00001 and CORE-FR-00005 keep the full target; the dropped items are accepted exceptions.
- Team `Member` in included files is not lost, because no save writes Team elements to an included file,
  product owner answer to open question 9.

### Components

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| UI-FR-00010 | In edit mode, the editor shall create a component from a form with Name and Summary. | UI-STORY-00004 | Critical | Demonstration |
| CORE-FR-00011 | The editor shall assign each new Component, ViewPacket, and ComponentRelation an address unused by any element of the same type in the loaded projects, with the project FileId as first part. | UI-STORY-00004, UI-STORY-00006, UI-STORY-00007 | Critical | Test |
| CORE-FR-00012 | The editor shall write Component elements in ascending case-insensitive order of Name, with ties ordered by address. | UI-STORY-00004 | Critical | Test |
| CORE-FR-00013 | The editor shall reject a create or rename that gives a component a Name already used in the same project, with an error naming the existing component. | UI-STORY-00004, UI-STORY-00005 | Critical | Test |
| UI-FR-00014 | In edit mode, the editor shall let the user change the Name attribute and every child element of a component defined by the SAD DTD. | UI-STORY-00005 | Critical | Demonstration |
| CORE-FR-00015 | The editor shall keep the component address unchanged when the user edits the component. | UI-STORY-00005 | Critical | Test |
| UI-FR-00016 | After a component rename, every view shall show the new Name within the same session. | UI-STORY-00005 | Critical | Test |

### Viewpackets

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| CORE-FR-00017 | The editor shall create a viewpacket only with a primary ComponentId that references a component in the loaded projects. | UI-STORY-00006 | Critical | Test |
| UI-FR-00018 | The editor shall offer only the ViewType and ViewStyle values that `sad2md` processes. | UI-STORY-00006 | Critical | Test |
| UI-FR-00019 | In edit mode, the editor shall let the user change every child element and attribute of a viewpacket defined by the SAD DTD, except the address. | UI-STORY-00006 | Critical | Demonstration |

Rationale for UI-FR-00018: the SAD DTD declares ViewType and ViewStyle as CDATA, so only `sad2md` bounds the useful values; see [DD-018](DESIGN.md#dd-018-source-of-viewtype-and-viewstyle-values).

### Diagrams

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| UI-FR-00020 | In edit mode, the editor shall add and remove ComponentRelation elements in the diagram of a viewpacket with style ClientServer, Decomposition, Deployment, Install, or Uses, and in context diagrams. | UI-STORY-00007 | Critical | Demonstration |
| CORE-FR-00021 | The editor shall accept a relation endpoint only when the endpoint references a component in the loaded projects. | UI-STORY-00007 | Critical | Test |
| CORE-FR-00022 | Removing a component from a diagram shall remove the relations of that diagram only, keeping the Component element. | UI-STORY-00007 | Critical | Test |
| UI-FR-00023 | The diagram editor shall draw each component address as a separate node with its own relations. | UI-STORY-00009 | Value adding | Test, ETCD1 to ETCD3 fixture |
| UI-FR-00024 | While adding components to a diagram, the editor shall list only components whose Name contains the search text, ignoring letter case and matching every character literally. | UI-STORY-00008 | Value adding | Test, includes `'`, `%`, `_` |
| UI-FR-00025 | With a filter text applied to a ClientServer primary diagram, the editor shall show only components whose Name contains the filter text, plus their direct relations. | UI-STORY-00010 | Value adding | Test |

### Viewing

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| UI-FR-00026 | Filters, selections, pane layout, and mode changes shall leave the project data and its modified flag unchanged. | UI-STORY-00010, UI-STORY-00011, UI-STORY-00014 | Value adding | Test |
| UI-FR-00027 | In view mode, the editor shall reject every request that changes project data. | UI-STORY-00011 | Value adding | Test, core level |
| UI-FR-00028 | Switching between view mode and edit mode shall keep the current selection. | UI-STORY-00011 | Value adding | Test |
| UI-FR-00029 | On component selection, the editor shall list every viewpacket with that component as primary ComponentId, and no other viewpacket. | UI-STORY-00012 | Value adding | Test |
| UI-FR-00030 | On component selection, the editor shall list, apart from the primary list, every viewpacket whose ComponentId list or diagram relations reference the component as non-primary. | UI-STORY-00013 | Nice to have | Test |
| UI-FR-00031 | The editor shall show at least two panes side by side in one window, each pane with its own view and selection. | UI-STORY-00014 | Value adding | Demonstration |
| GUI-FR-00032 | The editor shall open at least two windows on the same session. | GUI-STORY-00015 | Value adding | Demonstration |
| GUI-FR-00033 | A component selection in one window shall show the component in every other window within 1 second. | GUI-STORY-00015 | Value adding | Test |

### Multiple projects

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| CORE-FR-00034 | The editor shall load at least two project files in one session. | UI-STORY-00016 | Value adding | Test |
| CORE-FR-00035 | A save shall write the data of each project only to the file of that project. | UI-STORY-00016 | Value adding | Test |
| CORE-FR-00036 | The editor shall let a viewpacket or relation in one project reference a component of another loaded project. | UI-STORY-00017 | Value adding | Test |
| CORE-FR-00037 | The editor shall save a cross-project reference as the component address, whose first part is the FileId of the owning project. | UI-STORY-00017 | Value adding | Test |
| UI-FR-00038 | The editor shall mark a reference to a project that is not loaded as unresolved, and shall keep the reference on save. | UI-STORY-00017 | Value adding | Test |
| UI-FR-00039 | The editor shall show components of at least two loaded projects in one view. | UI-STORY-00018 | Value adding | Demonstration |
| UI-FR-00040 | Each component in a multi-project view shall show the Title of the owning project. | UI-STORY-00018 | Value adding | Demonstration |

### Platforms

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| GUI-AR-00062 | The GUI editor shall use the egui toolkit. | GUI-STORY-00019, GUI-STORY-00020; replaces GUI-AR-00003 | Critical | Inspection |
| GUI-AR-00004 | The native app shall open, edit, and save a project on the current Fedora release, on Wayland and on X11. | GUI-STORY-00019 | Critical | Demonstration |
| GUI-AR-00005 | The web app shall run in the current Firefox release and the current Chromium release. | GUI-STORY-00020 | Value adding | Demonstration |
| GUI-FR-00041 | The web app shall offer every edit and view function of the native app. | GUI-STORY-00020 | Value adding | Test, shared UI suite |
| ALL-AR-00032 | Every committed file of hand-written program code shall be written in Rust. | Secondary | Critical | Test, automated repository check |
| ALL-AR-00033 | Every committed hand-written script shall be written in Bash. | Secondary | Critical | Test, automated repository check |
| ALL-AR-00054 | The interpreter line of every committed hand-written script shall equal one of the three lines `#!/bin/bash`, `#!/usr/bin/bash`, and `#!/usr/bin/env bash`, with no further character before the line end. | Secondary | Critical | Test, automated repository check: planted tracked scripts with the interpreter lines `#!/bin/bash`, `#!/usr/bin/bash`, and `#!/usr/bin/env bash` pass; planted tracked scripts with the interpreter lines `#!./bash`, `#!/opt/x/bash`, `#!/usr/bin/env /opt/x/bash`, `#!/bin/bash -e`, `#!/usr/bin/env bash -e`, `#!/usr/bin/env -S bash`, `#!/usr/bin/env /bin/bash`, `#! /bin/bash`, `#!/bin/bash` with a trailing space, and `#!/bin/bash` with a CRLF line end fail the check |
| ALL-AR-00055 | Each commit that merges into `master` shall hold every committed hand-written script under the `devtools/scripts`, `gui_editor`, `sad2md`, `sad_xml_sql`, and `tui_editor` directories with zero findings from the shellcheck of the ALL-AR-00034 tool image at the default settings. | Secondary | Value adding | Inspection of the build gate; test: a commit with a planted script under one of the five directories that holds one shellcheck finding fails the gate |
| ALL-AR-00056 | Each commit that merges into `master` shall hold every `# shellcheck disable=` directive in a committed hand-written script under the `gui_editor`, `sad2md`, `sad_xml_sql`, and `tui_editor` directories with a reason comment after the directive on the same line. | Secondary | Value adding | Inspection of the build gate; test: a commit with a planted script under one of the five directories that holds a `# shellcheck disable=` directive with no reason comment on the same line fails the gate, and a planted `# shellcheck disable=SC2016 # Reason text.` line passes |
| ALL-AR-00053 | The repository shall hold no committed file of code generated by the Rust toolchain. | Secondary | Critical | Test, automated repository check: the ALL-AR-00032 and ALL-AR-00033 check, with no exception for generated code, fails a planted tracked `.js` file |
| ALL-AR-00034 | The build shall compile `gui_editor` in an image built from the Docker Official Image for Rust, pinned by version tag and digest, that adds to the base only the version-pinned tools that run the ALL-AR-00025, ALL-AR-00037, and ALL-AR-00038 checks, plus the shellcheck of ALL-AR-00055 and its runtime libraries at the versions that the package archive of the base provides, taken from that archive with the archive signature check on. | Secondary | Critical | Inspection of the image definition: the base reference carries a version tag and a digest; each added tool other than shellcheck carries a version pin; shellcheck and its runtime libraries come from the package archive of the base, with no version pin and with the signature check on; the image adds nothing else |
| ALL-AR-00036 | When a branch changes the program code or the package manifest of `gui_editor`, the branch shall set the `gui_editor` package version to a semantic version higher than the version on `master`. | Secondary | Critical | Inspection of the branch diff against `master` |
| ALL-AR-00037 | Each commit that merges into `master` shall produce zero warnings from the default lint set of the compiler and of the official Rust linter of the ALL-AR-00034 toolchain, in every library, binary, test, example, and benchmark target of the `gui_editor`, `sad2md`, `sad_xml_sql`, and `tui_editor` crates. | Secondary | Value adding | Inspection of the build gate; test: a commit with one lint warning fails the gate |
| ALL-AR-00038 | Each commit that merges into `master` shall hold the Rust source of the `gui_editor`, `sad2md`, `sad_xml_sql`, and `tui_editor` crates in the default style of the official Rust formatter of the ALL-AR-00034 toolchain. | Secondary | Value adding | Inspection of the build gate; test: a commit with one formatting deviation fails the gate |
| ALL-AR-00060 | Linux on the x86_64 processor architecture shall be the only supported platform of the build environment of the checked crates. | Secondary; replaces ALL-AR-00049 | Critical | Inspection: the tool image of ALL-AR-00034 is x86_64 Linux, and the build documentation names x86_64 Linux as the only supported build platform |
| ALL-AR-00050 | Linux on the x86_64 processor architecture shall be the only supported host platform for running the `gui_editor`, `sad2md`, and `tui_editor` apps. | Secondary | Critical | Inspection: every release demonstration and test run is on x86_64 Linux, and the user documentation of each app names x86_64 Linux as the only supported platform |

Source of GUI-AR-00062: the toolkit name is the stated need, voice of the developer in [02_opportunity_assesmemt.md](02_opportunity_assesmemt.md), quoted: "Use egui for development since it supports both native and web applications."
The product owner decision of 2026-12-07 limits the toolkit to the GUI editor.

Rationale for ALL-AR-00032 and ALL-AR-00033: the product owner limits the languages to reduce toolchains, reviewer skills, and supply-chain surface.
The product owner widened the scope on 2026-11-25 from `gui_editor` to every committed file, quoted: "the important part is that only Rust and Bash is what is committed as part of the committed product."
The scope therefore covers `aws2xml`, `gui_editor`, `sad2md`, `sad_xml_sql`, `tui_editor`, and the container files.
The IDs stay, because the need and the source stay the same; only the scope widens.
Two IDs stay, because each requirement names one language, per the Single quality rule.
Third-party sources fetched by cargo are not committed and not hand-written.
Data and configuration formats are not program code or scripts, for example TOML, YAML, XML, Markdown, Mermaid, and `Containerfile`.
Code generated by the Rust toolchain, for example `wasm-bindgen` JavaScript glue, is not hand-written.
# TODO what is all this running commentary shit??????????????? Five days and still no fucking working processssss.
ALL-AR-00053 keeps generated code out of the committed files, so the check of ALL-AR-00032 and ALL-AR-00033 needs no exception for generated code.

Rationale for ALL-AR-00053: no rule lets a check tell a generated file from a hand-written file that fakes a header marker or sits in a fixed folder such as `pkg/`.
The product owner first answered "b: add exception now" to a tester question about excepting code generated by the Rust toolchain.
The developer then found the gap, and the product owner answered the follow-up question on 2026-11-26, quoted: "c: never commit them".
The chosen option text, quoted: "Generated output is built at build time and git-ignored; the current check needs no exception."
The answer replaces the earlier "b: add exception now" answer.
- A new ID, not a change to ALL-AR-00032 or ALL-AR-00033, because the answer adds a constraint that neither requirement states.
  - ALL-AR-00032 and ALL-AR-00033 bound hand-written files only, so a committed generated file breaches neither.
  - A constraint in a rationale escapes traceability, per the Untagged constraints rule.
  - Folding the constraint into ALL-AR-00032 would combine two needs in one ID, per the Single quality rule.
- No crate builds WebAssembly on 2026-11-26, and no generated file is committed, so ALL-AR-00053 holds today.
- Priority Critical: ALL-AR-00053 supports the Critical ALL-AR-00032; reconsider ALL-AR-00053 if ALL-AR-00032 changes.

Rationale for ALL-AR-00054: a check that recognises Bash by program name passes an interpreter line that names an untracked program called `bash`.
The developer and the tester raised the gap, quoted: "the check recognises Bash by program name only, so '#!./bash' or '#!/opt/x/bash' passes even if that file is not Bash (needs an untracked program named bash)."
The product owner answered on 2026-11-26, quoted: "a: restrict paths".
The chosen option text, quoted: "Only /bin/bash, /usr/bin/bash and /usr/bin/env are accepted; any other path fails."
- A new ID, not a change to ALL-AR-00033, because the answer adds a constraint that ALL-AR-00033 does not state.
  - A Bash script whose interpreter line names `/usr/local/bin/bash` meets ALL-AR-00033 and breaches the answer.
  - A constraint in the ALL-AR-00033 verification or rationale escapes traceability, per the Untagged constraints rule.
  - Folding the interpreter location into ALL-AR-00033 would combine two needs in one ID, per the Single quality rule.
- The product owner amended the requirement on 2026-11-27 in the answer to open question 24, quoted: "Add to the AR that '#!/usr/bin/env bash' is the third option."
  - The third interpreter is therefore `/usr/bin/env bash`, not every command that `/usr/bin/env` runs, so `#!/usr/bin/env /opt/x/bash` breaches ALL-AR-00054.
  - The ID stays, because the need and the source stay the same, no other document cites the ID, and the amendment narrows the third interpreter only.
- The product owner asks for no further interpreter line hardening beyond the three interpreters, quoted: "And leave it at that. It would become very challenging to exaustively to verify that this is not circumvented at any of the steps".
  - `#!/usr/bin/env bash` finds `bash` through `PATH`, so an untracked program named `bash` early in `PATH` still runs; see [Risks](#risks).
- The product owner answered open question 25 on 2026-11-27, quoted: "a: three exact lines".
  - The chosen option text, quoted: "Only '#!/bin/bash', '#!/usr/bin/bash' or '#!/usr/bin/env bash', nothing after. Simplest check; the developer removes the flag, env-option and locale rules. Scripts set bash options in the body."
  - The interpreter line therefore equals one of the three lines, so a Bash option, an `env` option, `-S`, a locale assignment, and the `env` command paths `/bin/bash` and `/usr/bin/bash` each fail.
  - A trailing space, a tab, and the carriage return of a CRLF line end each count as a further character, per "nothing after".
  - The ID stays, because the need and the source stay the same, no other document cites the ID, and the amendment narrows the interpreter line only.
  - Every committed script uses `#!/usr/bin/env bash` or `#!/bin/bash` with nothing after, so no committed script changes.
- Priority Critical: ALL-AR-00054 supports the Critical ALL-AR-00033; reconsider ALL-AR-00054 if ALL-AR-00033 changes.

Rationale for ALL-AR-00055: shellcheck finds common defects in Bash scripts, for example unquoted expansions and unchecked `cd`, before review.

- Source: the product owner wrote in the answer to open question 24, quoted: "Oh maybe add a new requirement that bash must pass shellcheck".
  - The product owner confirmed the requirement in the answer to open question 26 on 2026-11-27, quoted: "b: checked crates only".
  - The chosen option text, quoted: "Zero shellcheck findings for scripts under gui_editor, sad2md, sad_xml_sql and tui_editor; root scripts and aws2xml stay unchecked."
- A new ID, not a change to ALL-AR-00033, because ALL-AR-00033 bounds the language of every committed script, and ALL-AR-00055 bounds the defects of a narrower script set, per the Single quality rule.
- The scope is the ALL-AR-00037 crate scope; the repository-root scripts and the `aws2xml` scripts stay outside, in line with "leave the root scripts alone" and open question 20.
- The committed scripts in scope on 2026-11-27 are `gui_editor/build.sh`, `gui_editor/check_advisory_ignores.sh`, `gui_editor/container/tool_image.sh`, `gui_editor/tests/pipeline/test_build_pipeline.sh`, `sad2md/release.sh`, and `tui_editor/build.sh`.
  - On 2026-12-06 the product owner moved the build, support, and release scripts into `devtools/scripts`, and added `devtools/scripts` to the scope, so the moved scripts stay checked.
  - No gate has run shellcheck on these scripts, so the count of current findings is unknown.
- Default settings: shellcheck runs with no command-line option that changes the checks or the severity, and with no `.shellcheckrc` file.
- `devtools/scripts/build_gui_editor.sh`, `devtools/scripts/check_dependencies.sh`, `devtools/scripts/test_build_pipeline.sh`, and `devtools/scripts/build_tui_editor.sh` hold `# shellcheck` directives.
  - `# shellcheck source=` directives tell shellcheck where a sourced file lives, and hide no finding.
  - `# shellcheck disable=SC2016` in all four scripts, and `# shellcheck disable=SC2086` in `test_build_pipeline.sh`, hide a finding.
  - ALL-AR-00056 bounds the `disable` directives, per the answer to open question 27.
- Shellcheck runs in the tool image, so ALL-AR-00034 lists shellcheck, and ALL-AR-00043 bounds the host paths that shellcheck can write.
- Priority Value adding: no story fails without the requirement, and code review is a workaround; same priority as ALL-AR-00037.

Rationale for ALL-AR-00056: a reason comment shows the reviewer why each hidden shellcheck finding is intended.

- Source: the product owner answered open question 27 on 2026-11-27, quoted: "c: only with a reason".
  - The chosen option text, quoted: "Allowed only with a reason comment on the same line; test_build_pipeline.sh:15 gains a reason and the gate checks it."
- A new ID, not a change to ALL-AR-00055, per the Single quality rule.
  - ALL-AR-00055 bounds the findings that shellcheck reports, and ALL-AR-00056 bounds the record of each finding that a directive hides.
  - The two needs fail on different planted scripts, so each ID keeps one fit criterion.
- Same line means the physical line of the directive; a comment on the line above does not count.
  - `devtools/scripts/build_gui_editor.sh` line 77, `devtools/scripts/build_tui_editor.sh` line 98, `devtools/scripts/check_dependencies.sh` line 29, and `devtools/scripts/test_build_pipeline.sh` line 897 hold the reason after the directive on the same line, and pass.
  - The `# shellcheck disable=SC2016` directive near the top of `devtools/scripts/test_build_pipeline.sh` held the directive alone when the product owner answered, and now holds the reason after the directive on the same line, as the answer states.
- `# shellcheck source=` directives hide no finding and fall outside ALL-AR-00056.
- Priority Value adding: ALL-AR-00056 supports ALL-AR-00055; reconsider ALL-AR-00056 if ALL-AR-00055 changes.

Rationale for ALL-AR-00034: one trusted upstream base and fixed tool versions reduce supply-chain surface; shellcheck follows the security updates of the base archive instead.

- Sources, each a product owner answer quoted verbatim:
  - Base and pinned tools: open question 14, product owner answer, quoted: "an image built from the Docker Official Image `docker.io/library/rust`, pinned by version tag and `sha256` digest, that adds to the base only the version-pinned build and check tools".
  - Shellcheck in the image: open question 26, "b: checked crates only".
  - Signature-checked archive of the base: open question 28, "a: pinned Debian pkg", option text "signature-checked by the archive the base already uses".
  - No version pin on shellcheck or its libraries: open question 29, "just use the fucking version the debian release provides".
- The product owner asked to state the need without the distribution, release, package manager, or tool names, so those moved to [DESIGN.md](DESIGN.md): base variant [DD-011](DESIGN.md#dd-011-tool-image-base-variant), check tools [DD-012](DESIGN.md#dd-012-supply-chain-check-tools) and [DD-013](DESIGN.md#dd-013-lint-and-format-tools), shellcheck install [DD-014](DESIGN.md#dd-014-shellcheck-source).
- The ID stays, because the need and the sources stay the same.

Rationale for ALL-AR-00037 and ALL-AR-00038: the product owner wants the four crates to follow the standard Rust lint and formatting conventions.
ALL-AR-00037 keeps defects that static analysis finds out of every release, for example a discarded `Result` like the silent `tui_editor` save failure that CORE-FR-00046 fixes.
ALL-AR-00038 keeps every change reviewable without style noise.
Two IDs, because lint and format serve two needs, per the Single quality rule.
Both requirements name the outcome; the implementation team picks the gate.
Priority Value adding: no story fails without the requirements, and code review is a workaround.
ALL-AR-00037 supports the Critical CORE-AR-00012 and CORE-FR-00046; reconsider ALL-AR-00037 if those change.
`aws2xml` is outside the scope, product owner answer to open question 16 on 2026-11-25, quoted: "no leave aws2xml out, it is still a proof-of-concept".

Rationale for ALL-AR-00060 and ALL-AR-00050:

- Source: product owner request on 2026-11-25, quoted: "If there is no AR please create an AR stating that linux is the only support platform for build and running the apps".
- Two IDs, because the build and the run are two needs, per the Single quality rule.
- ALL-AR-00060 names the checked crates, because the build gate builds and tests all four, including the `sad_xml_sql` library that every app compiles in.
- ALL-AR-00050 names the three apps with a binary that a user runs; `sad_xml_sql` is a library and never runs alone.
- `aws2xml` is outside both requirements, product owner answer to open question 20 on 2026-11-25, quoted: "q20 fucking forget about aws2xml until it is specifically requested".
- Both requirements name x86_64, product owner answer to open question 19 on 2026-11-25, quoted: "q19a".
  - The checked dependency graph covers `x86_64-unknown-linux-gnu`, so the supported platform and the checked platform match.
- The web app of GUI-STORY-00020 stays in scope.
  - A "host platform" is the system that runs the app process or the browser, so a browser target such as WebAssembly does not breach ALL-AR-00050.
  - GUI-AR-00017 binds the web server to the local machine, so GUI-AR-00005 applies to Firefox and Chromium on an x86_64 Linux host.
- Priority Critical: the requirements bound the platform that ALL-AR-00039 and ALL-AR-00041 check, and those support the Critical ALL-AR-00025.
  - A dependency used only on another operating system or processor architecture escapes the checked dependency graph, so the build gate gives no supply-chain assurance for that platform.
- GUI-AR-00004 stays, and narrows ALL-AR-00050 for `gui_editor` to the current Fedora release on Wayland and on X11.

The web app architecture is decided with the product owner when the web release starts.

### Security

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| CORE-AR-00010 | The XML reader shall resolve no external entity and load no external DTD subset. | CORE-STORY-00021 | Critical | Test, XXE fixtures |
| CORE-AR-00011 | The XML reader shall reject a file that declares an entity, with an error. | CORE-STORY-00021 | Critical | Test, billion laughs fixture |
| CORE-AR-00012 | The core shall report every malformed-input condition as an error value, without panic or process exit. | UI-STORY-00001, CORE-STORY-00021 | Critical | Test, fuzzing |
| CORE-AR-00013 | The core shall reject a file with an address outside `a.b.c.d` with parts 0 to 255, a non-integer SortOrder, or a FileId outside 1 to 255. | UI-STORY-00001, CORE-STORY-00021 | Critical | Test |
| CORE-AR-00014 | The core shall load an Include file only when the resolved path, after symlink resolution, is inside the directory of the including project file. | CORE-STORY-00021 | Critical | Test, traversal fixtures |
| ALL-AR-00015 | The editor shall open no outbound network connection, and shall never fetch an Include url attribute. | CORE-STORY-00021, ALL-STORY-00025 | Critical | Test, network namespace without route |
| CORE-AR-00016 | The core shall pass every value from files or user input to each database query as a bound parameter, never as query text. | UI-STORY-00008, CORE-STORY-00021 | Critical | Inspection, static check |
| GUI-AR-00017 | The web server shall listen only on 127.0.0.1 and ::1. | GUI-STORY-00023 | Critical, web release | Test |
| GUI-AR-00018 | The web server shall reject a request whose Host header is not `localhost`, `127.0.0.1`, or `[::1]` with the server port, with status 421. | GUI-STORY-00023 | Critical, web release | Test, DNS rebinding case |
| GUI-AR-00019 | The web server shall reject a state-changing request whose Origin header differs from the server origin, with status 403. | GUI-STORY-00023 | Critical, web release | Test |
| GUI-AR-00020 | The web server shall require, on every API request, a per-launch token of at least 128 bits from the OS random source, kept out of logs and request URLs. | GUI-STORY-00023 | Critical, web release | Test, inspection |
| GUI-AR-00021 | The web app shall render project text only as text, and every server response shall carry a Content-Security-Policy that allows scripts from the server origin only. | GUI-STORY-00024 | Critical, web release | Test, `<script>` fixture |
| ALL-AR-00023 | Diagnostic logs shall contain file paths, addresses, and error kinds only, without field text or tokens, and shall stay on the local machine. | ALL-STORY-00025 | Critical | Inspection, test |
| ALL-AR-00058 | The editor shall require and store no credentials, and the source shall contain no credentials. | ALL-STORY-00025; replaces ALL-AR-00024 | Critical | Inspection |
| ALL-AR-00025 | The build shall resolve dependencies only as the committed lock file of each checked crate states, and shall fail on any finding of the dependency advisory check or the dependency policy check that no committed ignore entry lists. | Secondary | Critical | Inspection of build; test: a lock file that needs a change fails the build, and an unignored advisory fails the build |
| CORE-AR-00031 | The XML reader shall reject a file larger than 64 MiB, or with element nesting deeper than 32 levels, with an error. | CORE-STORY-00021 | Critical | Test |

### Build and supply chain

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| ALL-AR-00039 | The build shall fail when the checked dependency graph of any checked crate holds two or more versions of one crate that neither GUI-AR-00040 nor ALL-AR-00057 exempts. | Secondary | Value adding | Inspection of the build gate; test: an unexempted duplicate fails the gate |
| GUI-AR-00040 | For the checked dependency graph of `gui_editor`, the ALL-AR-00039 check shall exempt only the duplicates `linux-raw-sys` 0.4, `rustix` 0.38, `syn` 2, `thiserror` 1, and `thiserror-impl` 1. | Secondary | Value adding | Test: the policy test fails on any other `gui_editor` exemption entry |
| ALL-AR-00041 | The build shall fail when the checked dependency graph of any checked crate holds a crate under a licence outside the list Apache-2.0, ISC, MIT, Unicode-3.0, and Zlib that GUI-AR-00042 does not exempt. | Secondary | Critical | Inspection of the build gate; test: a crate under another licence fails the gate |
| GUI-AR-00042 | The ALL-AR-00041 check shall accept the licences OFL-1.1 and Ubuntu-font-1.0 only for the `epaint_default_fonts` crate in the checked dependency graph of `gui_editor`. | Secondary | Critical | Test: the policy test fails on any other licence exception |
| ALL-AR-00043 | Code that runs in the tool image during a build, test, or check run shall have write access only to the host paths of the build output directory, the dependency cache directory, and the test output directory of each crate. | Secondary | Critical | Test: a write to any other mounted host path fails |
| ALL-AR-00044 | The build shall start a run in a directory that holds `.cargo/config.toml` or `.cargo/config` only when git tracks that file at the start of the run. | Secondary | Critical | Test: untracked file, tracked file, no git available |
| ALL-AR-00045 | The build shall refuse to start a run when the repository root holds `.cargo/config.toml`. | Secondary | Critical | Test |
| ALL-AR-00059 | Each dependency advisory check and each dependency policy check of ALL-AR-00025 shall read only advisory databases that the same build run fetched, from storage that no host path holds and that ends with the run. | Secondary; replaces ALL-AR-00046 | Critical | Inspection of build; test: a database left by an earlier run is not read |
| ALL-AR-00047 | The manifest of each of the `aws2xml`, `gui_editor`, `sad2md`, `sad_xml_sql`, and `tui_editor` crates shall state a version requirement on every path dependency. | Secondary | Value adding | Test, manifest check |
| ALL-AR-00051 | The dev account shall have access only to rootless container engines. | Secondary | Critical | Inspection of the development machine: every container engine that the dev account can reach runs under a host user other than root |
| ALL-AR-00052 | The dev account shall have no `sudo` access. | Secondary | Critical | Inspection of the development machine: the `sudo` configuration grants the dev account no right to run a command through `sudo` |
| ALL-AR-00061 | Every build script and container script in the repository shall start a container only on rootless Docker, and shall refuse to start one when Docker is rootful or when `docker info` cannot confirm rootless mode. | Secondary | Critical | Test: each script refuses a rootful engine and a failing `docker info`, and starts no container; inspection: no script passes a user argument for rootful Docker |
| ALL-AR-00057 | Through 2026-12-28 inclusive, the ALL-AR-00039 check shall exempt the `hashbrown` 0.12 duplicate in the checked dependency graphs of `sad2md`, `sad_xml_sql`, and `tui_editor`. | Secondary | Value adding | Inspection of the deny configuration; test: the policy test fails on a `hashbrown` exemption entry after 2026-12-28 |

Sources, each a product owner answer quoted verbatim:

- ALL-AR-00039 and GUI-AR-00040: question 20, "Upgrades only": remove duplicates only by upgrading crates, never by skipping them.
  - Question "Duplicates", "a: targets + own policy", revises question 20 for `gui_editor`: the `gui_editor` duplicates that eframe 0.37 forces stay exempt until eframe moves to a newer winit.
  - The `[graph] targets` part of the same answer sets the target of the checked dependency graph.
- ALL-AR-00041 and GUI-AR-00042: Zlib and Unicode-3.0 allowed; "Allow ISC"; "Exception, one crate" for OFL-1.1 and Ubuntu-font-1.0 in `epaint_default_fonts`.
  - Apache-2.0 and MIT come from the first committed policy.
- ALL-AR-00043: "1a", with the follow-up "Folder + change tests"; the directory names are [DD-015](DESIGN.md#dd-015-writable-host-paths).
- ALL-AR-00044: "2a": refuse the file when the file is untracked.
  - Question 22, "c": no extra check on tracked files; a change to a tracked file goes through review.
- ALL-AR-00045: option A of the cargo configuration check question.
- ALL-AR-00059, replacing ALL-AR-00046: "B: fresh DB per run"; the storage location is [DD-016](DESIGN.md#dd-016-advisory-database-location).
- ALL-AR-00047: "Add and fix".
- ALL-AR-00051: product owner request on 2026-11-25, "Please create an AR that the docker containers have to run rootless and the create a plan for how to implement it and make that the top priority".
  - Plan approval answer on 2026-11-26 replaces the build-run check: "That requirement is wrong, running a verification is useless and time wasting. The requirement is: The devaccount must only have access to rootles container engine."
- ALL-AR-00052: open question 22 answer on 2026-11-26, "Add a new AR stating the development account must not have sudo access."
- ALL-AR-00061: product owner request on 2026-12-04, "Remove all attempts at using rootful docker, it must never be used. Please ensure that we never use rootful docker".
  - The request reverses the 2026-11-26 decision against an engine-mode check in a build run.
- ALL-AR-00057: product owner instruction on 2026-11-28, "Do not replace simple-xml-builder there is a PR for it, that will update the hashbrown to the latest version. Accept the discrepensy for the next month".
  - The instruction revises question 20, "Upgrades only", for the `hashbrown` 0.12 duplicate until 2026-12-28.

Rationale and notes:

- ALL-AR-00039, GUI-AR-00040, ALL-AR-00041, GUI-AR-00042, ALL-AR-00043 to ALL-AR-00045, ALL-AR-00047, ALL-AR-00057, and ALL-AR-00059 support the Critical ALL-AR-00025; reconsider them if ALL-AR-00025 changes.
- GUI-AR-00040 has Stability Low: the architect retires GUI-AR-00040 when eframe moves to a newer winit.
- ALL-AR-00057 exempts `hashbrown` 0.12.3, which `simple-xml-builder` 1.1.0 pulls in, until 2026-12-28; the architect then retires ALL-AR-00057.
- ALL-AR-00043 keeps code in the container from rewriting host scripts.
- ALL-AR-00044 and ALL-AR-00045 keep an unreviewed cargo configuration from redirecting the build, for example to another registry or runner.
- ALL-AR-00059 keeps code under test from editing the advisory data of a later check.
- ALL-AR-00047 includes `aws2xml`; open question 16 keeps `aws2xml` out of ALL-AR-00037 and ALL-AR-00038 only.
- ALL-AR-00051 keeps the dev account, and every container the dev account starts, from holding root privileges on the host.
  - An account with access to a rootful engine holds root-equivalent access to the host, also with a non-root `--user` in the container.
  - ALL-AR-00051 bounds the account, not a script, so the requirement covers every container the dev account starts, `devtools/scripts/release_sad2md_in_docker.sh` included.
  - ALL-AR-00051 asks for no check of the engine mode in a build run; ALL-AR-00061 adds that check on 2026-12-04.
  - ALL-AR-00043 stays unchanged and applies inside the rootless engine.
  - Priority Critical: the product owner names the implementation as the top priority.
- ALL-AR-00052 keeps the dev account from gaining root privileges on the host through `sudo`.
  - A `sudo` right lets the dev account start a rootful container engine, which ALL-AR-00051 does not bound.
  - ALL-AR-00052 supports the Critical ALL-AR-00051, so ALL-AR-00052 is Critical; reconsider ALL-AR-00052 if ALL-AR-00051 changes.
- ALL-AR-00061 keeps a script from starting a rootful container when the dev account still reaches a rootful engine, against ALL-AR-00051.
  - ALL-AR-00061 covers `devtools/scripts/release_sad2md_in_docker.sh`, `devtools/scripts/build_tui_editor.sh`, and `devtools/scripts/tool_image.sh` with every script that calls `tool_image.sh`.
  - ALL-AR-00061 supports the Critical ALL-AR-00051, so ALL-AR-00061 is Critical.
- Implementation choices recorded in [DESIGN.md](DESIGN.md), not requirements: the two cargo-deny policy files, the `flate2` 1.1.9 lock, the `rfd` 0.18 `xdg-portal` feature, the `ADVISORY_DB_DIR` variable, and the tool image tag hash.
- Accepted risks without a requirement: cache poisoning, O-1, O-2, and the `zenity` fallback, see [Risks](#risks).

### Performance

| ID | Requirement | Traces to | Priority | Verification |
| --- | --- | --- | --- | --- |
| CORE-AR-00027 | The editor shall load a project with 2,000 components, 500 viewpackets, and 5,000 relations within 2 seconds on the reference workstation. | UI-STORY-00001 | Critical | Test, benchmark |
| UI-AR-00028 | The component search shall update the result list within 100 ms of a keystroke for 2,000 components. | UI-STORY-00008 | Value adding | Test, benchmark |
| UI-AR-00029 | During a load or a save, the editor shall keep each UI frame under 100 ms. | CORE-STORY-00003, CORE-STORY-00021 | Critical | Test |

Reference workstation: 4 CPU cores, 8 GiB RAM, SSD, current Fedora release.
The project size targets are assumptions; see [open questions](#open-questions).

### Quality attributes

| Attribute | Measurable target | Verification |
| --- | --- | --- |
| Availability | Malformed input never terminates the process, CORE-AR-00012. | Fuzzing of the XML reader, 1 hour without crash. |
| Compatibility | 100% of saved files pass an independent SAD DTD validator and `sad2md`. | Test on every fixture; validator in [DD-006](DESIGN.md#dd-006-dtd-rule-check-in-rust). |
# TODO what is this commentary shit doing here? what do ytou think the purpose of this section is??????
| Maintainability | `sad2md` and `tui_editor` test suites keep passing, ALL-AR-00030; zero lint warnings and zero formatting deviations, ALL-AR-00037 and ALL-AR-00038; zero shellcheck findings in the scripts of the checked crates, ALL-AR-00055; a same-line reason on every shellcheck `disable` directive, ALL-AR-00056. | The shellcheck gate of `devtools/scripts/build_gui_editor.sh`; the test suites, lint, and format checks run in the tool image. |
| Observability | Every error names the file, and the line and column or the address. | Test of each error path. |
| Performance | Load within 2 seconds, search within 100 ms, UI frame under 100 ms. | Benchmarks. |
| Portability | Build and run on x86_64 Linux only, ALL-AR-00060 and ALL-AR-00050; native on Fedora Wayland and X11; web in Firefox and Chromium. | Release demonstration; inspection of the tool image and user documentation. |
| Reliability | Zero corrupted files after 1,000 kills during save. | Kill-loop test. |
| Security | Zero outbound connections; all security tests pass; zero rootful container engines reachable by the dev account, ALL-AR-00051; zero containers started on rootful Docker, ALL-AR-00061; zero `sudo` access for the dev account, ALL-AR-00052. | Network namespace test, security fixtures, inspection of the development machine. |

### Superseded requirements

Superseded IDs are never reused.

| ID | Previous text | Replaced by | Date | Source |
| --- | --- | --- | --- | --- |
| GUI-AR-00003 | The editor shall use the egui toolkit. Verification: inspection. | GUI-AR-00062 | 2026-12-07 | Product owner decision of 2026-12-07 |
| ALL-AR-00024 | The editor shall require and store no credentials, and the source shall contain no credentials. Verification: inspection. | ALL-AR-00058 | 2026-12-04 | Product owner decision of 2026-12-04 |
| ALL-AR-00046 | Each dependency advisory check and each dependency policy check of ALL-AR-00025 shall read only advisory databases that the same build run fetched, from storage that no host path holds and that ends with the run. Verification: inspection of build; test: a database left by an earlier run is not read. | ALL-AR-00059 | 2026-12-04 | Product owner decision of 2026-12-04 |
| ALL-AR-00049 | Linux on the x86_64 processor architecture shall be the only supported platform of the build environment of the checked crates. Verification: inspection: the tool image of ALL-AR-00034 is x86_64 Linux, and the build documentation names x86_64 Linux as the only supported build platform. | ALL-AR-00060 | 2026-12-04 | Product owner decision of 2026-12-04 |

### Retired requirements

Retired IDs are never reused.

| ID | Previous text | Date | Source |
| --- | --- | --- | --- |
| ALL-AR-00048 | Text removed. | 2026-12-04 | Product owner decision of 2026-12-04 |

## Interfaces

| Interface | Protocol | Format | Direction | Error handling | Versioning |
| --- | --- | --- | --- | --- | --- |
| Include reference | Local file read, atomic write after CORE-AR-00035 | Relative path in `<Include>`; reads Component and Team elements, CORE-FR-00042; writes Component elements only, CORE-FR-00043 and CORE-FR-00044 | Core reads; core writes in a later save task | Path outside project directory or missing file: error, project loads without the include; write check fails: error, included file kept. | SAD DTD version |
| SAD XML project file | Local file read, atomic write | XML 1.0, UTF-8, SAD DTD | Core reads and writes | Parse or rule failure: error with path, line, column; write failure: previous file kept, error shown, project stays modified, CORE-FR-00046, UI-FR-00047, UI-FR-00048. | Root `Version` attribute, 0.1.0 |
| Selection events | In-process | Rust types, window and address | Core to all windows | A window that closed is dropped from the receivers. | Crate version |

Web app interfaces are defined with the web app architecture.

## Design decisions

Design and implementation decisions, each with the options considered and the reason for the choice, are in [DESIGN.md](DESIGN.md#decision-log).
A requirement in this document states the need only; DESIGN.md holds the product, tool, file, and command choices that meet the need.

## Risks

| Risk | Likelihood | Impact | Mitigation |
| --- | --- | --- | --- |
| Account on the development machine reaches a rootful container engine without being root, so every process of the account holds root-equivalent access to the host. | Medium | High | ALL-AR-00051 and ALL-AR-00061; every build script refuses rootful Docker; inspection confirms that no rootful engine stays reachable. |
| Account on the development machine starts a rootful container engine through `sudo`, so the account holds root access to the host despite ALL-AR-00051. | Medium | High | ALL-AR-00052; inspection of the development machine confirms that the dev account has no `sudo` access. |
| Address parts that are not numbers silently become 0 in `convert_from_address_to_id`. | High | High | CORE-AR-00013. |
| Autosave overwrites a file changed by `aws2xml` or a hand edit. | Medium | High | UI-FR-00009. |
| Cached crate sources in the writable `.cargo-home/registry/src` are poisoned by code under test and pass audit and deny in a later build. | Low | High | Accepted for the MVP by product owner answer "A: accept for MVP" on 2026-11-25. |
| Changes to `sad_xml_sql` break `sad2md` or `tui_editor`. | Medium | Medium | ALL-AR-00030. |
| Component reorder on first save produces large git diffs in existing files. | Medium | Low | One-time reorder commit before first use. |
| Dependencies used only by the web app escape the duplicate and licence checks, because the checked dependency graph covers `x86_64-unknown-linux-gnu` only. | Medium | Medium | Review the target of ALL-AR-00039 and ALL-AR-00041 when the web release starts. |
| Dump in `sad_xml_sql` drops DTD-defined items on save. | Certain | High | CORE-FR-00005 golden-file round-trip tests; the rest is in [Known save limitations](#known-save-limitations). |
| Dump in `sad_xml_sql` regresses to the root attribute `version="0.1.1"`; the DTD requires `Version`. | Low | High | UI-FR-00006; round-trip tests. |
| Dump in `sad_xml_sql` regresses to writing elements out of DTD order. | Low | High | UI-FR-00006; round-trip tests. |
| Duplicate `hashbrown` 0.12.3 and 0.17.2 in `sad2md`, `sad_xml_sql`, and `tui_editor` pass the duplicate-version check through 2026-12-28, so the three crates build two `hashbrown` versions and a further duplicate change in `hashbrown` gets no gate signal. | Certain | Low | Accepted by product owner instruction on 2026-11-28, quoted: "Accept the discrepensy for the next month"; ALL-AR-00057 limits the exemption to `hashbrown` 0.12 and to the end date; ALL-AR-00025 advisory checks still cover both versions. |
| Edits to components of an included file are lost, because no save writes included files yet. | High | Medium | UI-FR-00045 warns on each explicit Save or exit. |
| Edits to teams of an included file are lost, because no save writes Team elements to an included file. | High | Medium | UI-FR-00045 warns on each explicit Save or exit. |
| Exemption of ALL-AR-00057 ends before a `simple-xml-builder` release with the updated `hashbrown` reaches the three crates, so the `cargo deny check bans` gate of `sad2md`, `sad_xml_sql`, and `tui_editor` fails after 2026-12-28. | Medium | Medium | None; the failing gate is the ALL-AR-00039 behavior that the product owner accepted to suspend for one month only. |
| File dialog falls back to `zenity` from `PATH` when the xdg portal fails, so a planted `zenity` earlier in `PATH` runs. | Low | Medium | Accepted by product owner answer "Accept, documented"; documented in `gui_editor/README.md`. |
| Git config check of the build trusts the `PATH` and shell functions of the caller, O-1. | Low | Medium | Accepted by product owner answer "A: accept, document"; documented in `gui_editor/README.md`. |
| Host-side `cargo test` follows symlinks that a container planted in a test output directory, O-2. | Low | Medium | Accepted by product owner answer "A: accept, document"; documented in `gui_editor/README.md`. |
| Include path traversal, marked TODO in `db_populate_from_xml.rs`. | High | High | CORE-AR-00014 before first release. |
| Included file written with only Component elements fails the SAD DTD rule `ViewPacket+` and loses content. | Medium | High | CORE-FR-00044. |
| Interpreter line `#!/usr/bin/env bash` of a committed script finds `bash` through `PATH`, so an untracked program named `bash` early in `PATH` runs instead of Bash. | Low | Medium | Accepted by product owner answer to open question 24 on 2026-11-27, quoted: "And leave it at that. It would become very challenging to exaustively to verify that this is not circumvented at any of the steps"; ALL-AR-00054 bounds the interpreter line only. |
| Linux build for an architecture other than x86_64, for example aarch64, pulls dependencies that the checked dependency graph does not check. | Low | Medium | ALL-AR-00060 and ALL-AR-00050 support x86_64 Linux only, which the checked dependency graph covers, product owner answer to open question 19. |
| Loader in `sad_xml_sql` panics or exits on malformed input, losing unsaved work. | Certain | High | CORE-AR-00012. |
| Multiple egui windows misbehave on Wayland. | Medium | Medium | Prototype GUI-FR-00032 early. |
| `devtools/scripts/release_sad2md_in_docker.sh` pins `rust:1.98` without a digest. | Medium | Medium | None; the product owner keeps the script unchanged; the script does not build `gui_editor`. The repository-root `build.sh` with the unpinned `rust:latest` image is deleted on 2026-12-06. |
| Restricting the shared reader to Component and Team elements removes the external viewpacket links that `sad2md` writes for included files. | Low | Medium | CORE-FR-00042 with an editor-only reader option; ALL-AR-00030. |
| Shellcheck tool in the tool image comes from outside the cargo registry, so ALL-AR-00025 `cargo audit` and `cargo deny` do not check the tool, and a compromised shellcheck release or package runs in every build run with write access to the ALL-AR-00043 paths `target/`, `.cargo-home`, and the test output directories. | Low | High | ALL-AR-00034 takes shellcheck from the package archive of the base with the archive signature check on, see [DD-014](DESIGN.md#dd-014-shellcheck-source); ALL-AR-00043 bounds the writable host paths. |
| Shellcheck version inside the tool image can differ between two image builds with the same tag, because the tag of `devtools/scripts/tool_image.sh` is a sha256 over the Containerfile and the base reference, and ALL-AR-00034 takes shellcheck and its runtime libraries at the version that the package archive of the base holds at image build time. | Medium | Low | Accepted by the product owner answer to open question 29; a security update of `shellcheck` reaches the next image build. |
| Symlink swap between load and save redirects a write of an included file outside the project directory. | Low | High | CORE-AR-00035. |
| Template `template_sad.xml` uses IDs such as `1101`, which the loader rejects. | High | Medium | Open question 1; update the template. |
| Tool version check in `devtools/scripts/tool_image.sh` has no pinned `shellcheck` version to compare against, because ALL-AR-00034 sets no `shellcheck` version pin. | Certain | Low | Accepted by product owner answer "b: reduce" on 2026-11-28. |
| Web API reached by DNS rebinding or a cross-site page. | Medium | High | GUI-AR-00018, GUI-AR-00019, GUI-AR-00020. |

## Backwards compatibility

- Files saved by the editor stay readable by `sad2md`, `sad_xml_sql`, and `tui_editor`.
- Existing files gain alphabetical Component order on first save, CORE-FR-00012.
- The writer fix changes the root attribute from `version` to `Version`, as the DTD requires.
- Files that `sad_xml_sql` accepts today, but that break the DTD rules, fail to open in the editor.
  The error names the failing rule, so the maintainer can fix the file.
- Viewpackets, relations, behaviors, and requirements of an included file do not show in the editor,
  CORE-FR-00042.
  `sad2md` keeps the viewpackets of included files,
  because the default read of the shared reader is unchanged.
- A save drops the items in [Known save limitations](#known-save-limitations);
  the product owner accepts the loss.

## Feature interaction

- `aws2xml` and hand edits can change a file during a session, see UI-FR-00009.
- `sad2md` shares the hardened parser, so `sad2md` gains the same input protection.
- Git provides history and audit, so the editor keeps no audit log.

## Requirements to be tested

- Fixture set: valid files, DTD-rule failures, XXE, entity expansion, deep nesting,
  path traversal, `<script>` text, special characters in names.
- Round trip: open and save each valid fixture, then compare canonical XML and run the independent SAD DTD validator of [DD-006](DESIGN.md#dd-006-dtd-rule-check-in-rust).
  The compare excludes only the items in [Known save limitations](#known-save-limitations).
- Save failure: save into a read-only directory and onto a full disk,
  then assert the error, the kept file, and the modified flag.
- Kill loop: kill the editor at random points during save, then validate the file.
- Network: run the editor in a network namespace without a route, and assert zero connection attempts.
- Web security: Host, Origin, token, and CSP tests against the local server.

## Legacy test case updates

- `sad_xml_sql` tests that expect a panic, for example on a malformed address,
  change to expect an error value.
- `db_dump_to_xml` tests add checks for the `Version` attribute and DTD element order.

## Open questions

No open question blocks the first release.
No open question blocks the ALL-AR-00055 and ALL-AR-00056 shellcheck gate or the shellcheck install in the tool image of ALL-AR-00034.

- 1: Address scheme.
  `sad_xml_sql` assumes the first address part is the FileId; `template_sad.xml` uses IDs such as `1101`.
  Options: `a.b.c.d` with FileId first, or a new scheme with a DTD change.
  Proposed default: `a.b.c.d` with FileId first, and update `template_sad.xml`.
- 2: Client-server filter criteria, UI-STORY-00010.
  The business-analyst default is component type, but the SAD DTD has no component type.
  Options: Name substring, a new `Type` element in the DTD, or the component Title.
  Proposed default: Name substring; a DTD change also touches `sad2md`.
- 3: Diagram styles in UI-STORY-00007.
  The story names context and installation; the DTD values are ContextModelKey and Install.
  Proposed default: installation means Install; context means the ContextModelKey diagram.
- 4: Project size and reference workstation for CORE-AR-00027 and UI-AR-00028.
  Proposed default: 2,000 components, 500 viewpackets, 5,000 relations, 4 cores, 8 GiB RAM.
- 5: Answered: editor-only reader option, see CORE-FR-00042.
- 6: Answered: keep the other elements of an included file unchanged, see CORE-FR-00044.
- 7: Answered: allow edits and warn on save, see UI-FR-00045.
- 8: Answered: accept the losses, see [Known save limitations](#known-save-limitations).
- 9: Answered: a save writes only Component elements to an included file, see CORE-FR-00043.
- 10: Answered: `tui_editor` keeps `tui_out.xml`; moot, because the `tui_editor` proof of concept is removed.
- 11: Answered: warn when the user selects Save, directly or through exit, see UI-FR-00045.
- 12: Answered: a non-modal warning on direct Save; on exit, a modal warning that lets the user cancel the exit, see UI-FR-00045.
- 13: Answered on 2026-11-25: option a, a prompt for each changed included file with an option to overwrite; no requirement changes, see [DD-001](DESIGN.md#dd-001-external-change-of-an-included-file).
- 14: Answered on 2026-11-25: the build may run in a tool image derived from the digest-pinned `docker.io/library/rust` base, see ALL-AR-00034.
- 15: Answered on 2026-11-25, product owner decision: a `Containerfile` is a configuration format, not a script, for ALL-AR-00032 and ALL-AR-00033.
- 16: Answered on 2026-11-25: `aws2xml` stays out of ALL-AR-00037 and ALL-AR-00038, because `aws2xml` is still a proof of concept.
- 17: Answered on 2026-11-25: option a; ALL-AR-00039 and GUI-AR-00040 are unchanged.
  - Product owner answer, quoted: "Q26a".
- 18: Answered on 2026-11-25: option a, CORE-AR-00035 traces to CORE-STORY-00021 and CORE-STORY-00026; no requirement or trace changes.
  - Product owner answer, quoted: "q27a."
- 19: Answered on 2026-11-25: option a, ALL-AR-00049 and ALL-AR-00050 name x86_64; ALL-AR-00039 and ALL-AR-00041 are unchanged.
  - Product owner answer, quoted: "q19a".
- 20: Answered on 2026-11-25: option a, `aws2xml` stays out of ALL-AR-00049 and ALL-AR-00050.
  - Product owner answer, quoted: "q20 fucking forget about aws2xml until it is specifically requested".
  - The answer reaches beyond open question 20; the other `aws2xml` scope statements in this document and in USER_STORIES.md wait for a product owner decision.
- 21: Closed on 2026-11-26 as moot: the question asked whether the repository-root `build.sh` and `build_in_docker.sh` fall under ALL-AR-00051.
  - The product owner restated ALL-AR-00051 on 2026-11-26 as a limit on the dev account, not on a script.
  - Every container the dev account starts runs on a rootless container engine, root script runs included, with no change to the root scripts.
  - The answer "leave the root scripts alone" stays intact.
- 22: Answered on 2026-11-26: the question asked whether the access limit of ALL-AR-00051 covers access through `sudo`.
  - Product owner answer, quoted: "Add a new AR stating the development account must not have sudo access."
  - The answer adds ALL-AR-00052 instead of choosing option a or option b; ALL-AR-00051 is unchanged.
- 23: Answered on 2026-11-27: the "git-ignored" part of the answer "c: never commit them" needs no own requirement; the ignore rule is one means to ALL-AR-00053.
  - Product owner answer, quoted: "a: no separate req".
  - No requirement changes.
- 24: Answered on 2026-11-27: the question asked whether the answer "a: restrict paths" also bounds a command path that `/usr/bin/env` runs, for example `#!/usr/bin/env /opt/x/bash`.
  - Product owner answer, quoted: "Add to the AR that '#!/usr/bin/env bash' is the third option. (And leave it at that. It would become very challenging to exaustively to verify that this is not circumvented at any of the steps) (Oh maybe add a new requirement that bash must pass shellcheck)"
  - The answer amends ALL-AR-00054 instead of choosing option a or option b: the third interpreter is `/usr/bin/env bash`.
  - The answer asks for no further interpreter line hardening; the accepted `PATH` risk is in [Risks](#risks).
  - Open question 25 holds the words after the three interpreters, which the answer leaves open.
  - Open question 26 holds the shellcheck request, which the answer states as "maybe".
- 25: Answered on 2026-11-27: the question asked whether an interpreter line may hold words after the three interpreters of ALL-AR-00054.
  - Product owner answer, quoted: "a: three exact lines".
  - Chosen option text, quoted: "Only '#!/bin/bash', '#!/usr/bin/bash' or '#!/usr/bin/env bash', nothing after. Simplest check; the developer removes the flag, env-option and locale rules. Scripts set bash options in the body."
  - ALL-AR-00054 now requires the interpreter line to equal one of the three lines, with no further character before the line end.
- 26: Answered on 2026-11-27: the question asked whether the product owner requests a requirement that committed Bash scripts pass shellcheck, and for which scripts.
  - Product owner answer, quoted: "b: checked crates only".
  - Chosen option text, quoted: "Zero shellcheck findings for scripts under gui_editor, sad2md, sad_xml_sql and tui_editor; root scripts and aws2xml stay unchecked."
  - The answer adds ALL-AR-00055 and adds `shellcheck` to the tool list of ALL-AR-00034.
  - Open question 27 holds the `disable` directives, and open question 28 holds the pin of the tool, which the answer leaves open.
- 27: Answered on 2026-11-27: the question asked whether a script in the ALL-AR-00055 scope may hide a shellcheck finding with a `# shellcheck disable=` directive.
  - Product owner answer, quoted: "c: only with a reason".
  - Chosen option text, quoted: "Allowed only with a reason comment on the same line; test_build_pipeline.sh:15 gains a reason and the gate checks it."
  - The answer adds ALL-AR-00056; ALL-AR-00055 is unchanged apart from the rationale.
  - Same line is literal: `gui_editor/build.sh` line 63, `tui_editor/build.sh` line 93, and `gui_editor/tests/pipeline/test_build_pipeline.sh` line 722 already hold the reason on the directive line, so the answer conflicts with no existing reason comment.
- 28: Answered on 2026-11-27: the question asked how the tool image of ALL-AR-00034 pins and verifies shellcheck.
  - Product owner answer, quoted: "a: pinned Debian pkg".
  - Chosen option text, quoted: "apt installs one exact trixie version, signature-checked by the archive the base already uses. Build breaks when that version leaves the archive; may pull extra runtime libraries."
  - ALL-AR-00034 took `shellcheck` from the signature-checked Debian trixie archive of the base, together with the runtime libraries that the package pulls.
  - The answer to open question 29 replaces the "one exact trixie version" part of this answer.
- 29: Answered on 2026-11-27: the question asked whether the tool image of ALL-AR-00034 pins the runtime libraries that the pinned `shellcheck` package pulls.
  - Offered options, quoted: "a: libraries unpinned", "b: libraries pinned".
  - Product owner answer, quoted: "Why the pick pin it when it is part of the debian std packages, just use the fucking version the debian release provides..."
  - The answer chooses neither option and removes the `shellcheck` version pin of the answer to open question 28.
  - ALL-AR-00034 takes shellcheck and its runtime libraries at the versions that the package archive of the base provides, from that archive with the signature check on, with no version pin.
  - The consequences for the image tag and the tool version check are in [Risks](#risks).
  - On the later product owner request to keep implementation details and indirect requirements out of requirements, the distribution, release, and package manager names left ALL-AR-00034 for [DD-011](DESIGN.md#dd-011-tool-image-base-variant) and [DD-014](DESIGN.md#dd-014-shellcheck-source).
