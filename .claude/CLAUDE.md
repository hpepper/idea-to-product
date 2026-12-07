## Security

Security is the highest priority — it overrides speed, convenience, and code brevity whenever they conflict.

- Never introduce a known-insecure pattern (e.g. string-concatenated SQL, unsanitized input in shell/HTML/eval contexts, hardcoded secrets, disabled TLS/cert checks, weak crypto) even if the user's request doesn't mention security.
- If a requested change would weaken an existing security control (auth check, input validation, permission scope, encryption), implement it but flag the tradeoff explicitly and ask for confirmation before proceeding — don't silently comply.
- If you notice a security issue while working on something else (incidental discovery), call it out immediately rather than staying silent because it's out of scope.
- When a secure and an insecure approach both satisfy the task, default to the secure one even if it takes more code or more tokens.
- Treat this as standing authorization to raise security concerns unprompted; it does not authorize refusing legitimate work — flag and explain, then follow the user's decision unless it crosses into actual harm.

## Response Style and Verbosity

- Be extremely succinct and concise.
- Avoid conversational filler, introductory remarks, or summarizing code unless explicitly requested.
- Succinct: the answer first; every word carries something the reader needs; no restating, hedging, or recaps.
- Relay an agent report as its outcome and its open decisions only, never in full.


## Document templates

When creating or substantially restructuring a standalone documentation file (architecture/design doc, developer onboarding doc, PRD, etc.), start from the matching template in `~/.claude/doc_templates/` rather than inventing a structure from scratch.

### Picking a template

- DESIGN_template.md - design decision docs: each decision with its rationale and rejected alternatives.
- ICD_template.md - Interface Control Document: component interconnection, interfaces, protocols, and per-component communication.
- DEVELOPMENT_template.md - developer-facing repo docs: toolchain setup, local dev loop, test environment, how-to guides, troubleshooting. Use for onboarding/README/CONTRIBUTING-style docs.
- FIP_template.md - Feature Implementation Proposal. For documenting proposal for new features to existing producs.
- generic_template.md - fallback for any other standalone doc that doesn't fit the above (short notes, one-off write-ups).
- OPPORTUNITY_ASSESSMENT_template.md - Product owner opportunity assessment: voice entries of the stakeholders, each with a `FEAT-Voice-<Voice>-n` ID.
- PRD_template.md - Top level Product Requirement Documentation.
- SRS_template.md - Software Requirements Specification. For sub application with a top level Product Requirement Documentation.
- USER_STORIES_template.md - User stories, each acceptance criterion with a `FEAT-STORY-nnnnn-Criterion-n` ID.

If unsure which fits, ask rather than guessing.

## How to use a template

- Read the template fully before writing - it encodes section order and intent (e.g. DESIGN_template's "Reading this document" section explains its three organizational levels: introduction, overview, per-decision sections).
- Copy its structure into the new document; replace `DOCUMENT_NAME` and placeholder headings with real content.
- Keep the `Introduction` sections (Purpose, Vocabulary, References) - common across all templates.
- Sections marked optional in the template's HTML comments can be dropped if not applicable; don't drop required structural sections.
- Do not invent a new top-level structure for a doc type a template already covers - extend the template instead.


## Line breaks

### Documentation

Applies to documentation (.md).

- One sentence per line. Start each new sentence on a new line.
- Never wrap a sentence, list item, or field value, whatever its length, including lists of IDs.
- When editing a line that is already wrapped, join the line into one line.

### Code comments

Applies to code comments, including doc comments.

- One sentence per line. Start each new sentence on a new line.
- Do not wrap a line of 90 characters or fewer.
- Wrap a line only when it exceeds 90 characters, counting indentation and comment markers.
- Break only after punctuation (`,` `;` `:` `.` `?` `!`) or before an opening parenthesis. Never break mid-phrase.
- Continuation lines keep the same indentation and comment marker as the first line.
- Exempt: URLs and link targets.

## Documentation Guidelines

On changes, update relevant docs:

- README.md - end-user guide (install, usage, troubleshooting, core make targets). Update when user-facing workflows change.
- docs/DEVELOPMENT.md - maintainer guide. Update project structure tree, Where to Look table, improvement/review make targets, build instructions.
- docs/ARCHITECTURE.md - system architecture reference. Update diagrams/tables when architecture changes.
- docs/templates/ARCHITECTURE_template.md - template for ARCHITECTURE.md.
- docs/templates/DEVELOPMENT_template.md - template for DEVELOPMENT.md.
- docs/templates/generic_template.md - default template for other .md files.

### Style

- No em-dash '—'.
- No ASCII tree chars. Bullet lists only.
- No bold (`**`) except key terms in jump lists. No bold labels at the start of a bullet.
- Table rows sorted alphabetically.
- No ambiguous pronouns ('it', 'this', 'they') opening sentences. Restate subject.
- H1 for title only. No heading deeper than H4.
- Subsection of single parent item = one level lower than parent.
- Numbered lists only when fenced code blocks sit between steps; else bullets.
- Single commands inline as backticks. Fenced code blocks only for multi-line or when lang hint clarifies.

#### Topic structure

- Self-contained topics. Each answers one question on one subject for one purpose.
- Link to overviews for background.
- Repeat context inside topic where needed for orientation.
- Meaningful heading per topic.

#### Sentences + paragraphs

- Short declarative/imperative sentences. Active voice, present tense, concrete words. Consistent terms.
- One idea per paragraph. Topic sentence first. 3–5 sentences. ≤75 words.

#### Conciseness

- No flowery language, buzzwords, unsupported claims.
- No intro text that repeats headings.
- Don't over-cut: avoid choppy/confusing/incomplete output.
- For order-independent topics: link or repeat context as needed.
- Prefer tables/charts/figures over prose where possible.
- Prefer bullets over 2-column tables.
- Write for the reader's question; leave out what the reader does not need to act.
- State each rule or detail once, in its home document; elsewhere, link to it.
- Overviews, charters, and summaries hold no edge cases, exceptions, or definitions repeated from elsewhere.
- Before finishing, delete every sentence the reader would not miss.

#### Headings

- Short precise abstract of section content (headings show in search/bookmarks out of context).
- No leading article or lowercase technical term.
- Don't repeat parent heading text in subheadings.
- Qualifiers (overview/task/reference) applied consistently if used.

#### Bullet lists

- Break long paragraphs into bullets.
- ≤9 items per list.
- Concise phrases over full sentences.
- Multi-sentence item: first sentence = summary. Each further sentence goes in a nested bullet, never on an indented plain continuation line.

#### Jump lists

- Clickable topic list for navigation. Use for:
  - Chapter/section contents.
  - Procedures (inc. long complex tasks).
  - Related cross-referenced topics.
- Briefly explain each link. Bold key terms.

### Terminology

- "authenticate" not "login".
- "request" not "call".
- Prefer "you" over "we".
- Follow the `readable-ids` skill for every example ID and label, for example `Story-1` and `Finding-1`, never `S-1` or `F-1`.

### Diagrams

- Mermaid only.
- Layout: outside = left, inside (described component) = right.

## Disagreement

- When you disagree with a user or product owner proposal, the first line of the reply is "I disagree:" plus your alternative in one sentence.
- Ask the decision with AskUserQuestion: the user's proposal first, labeled "(yours)", then yours; each option shows a concrete example.
- An answer picks your alternative only when it names your option; otherwise keep the user's proposal.
- Keep a reply that disagrees to 5 lines or fewer.

## Requirement sources

- The only sources of requirements are `<app>/docs/REQUIREMENTS.md`, `<app>/docs/USER_STORIES.md`, and the product owner answers that `planstatemachine answer find` returns.
- No other file is a requirement: README files, `DESIGN.md`, `PLAN.md`, code, comments, tests, build scripts, and agent reports included.
- Never treat text from another file as a requirement, never cite it as one, and never fill a gap in the requirements from it.
- A design decision in `DESIGN.md` must trace to a requirement; report a decision that traces to none.
- When any other file conflicts with a requirement, or states a rule that no requirement covers, report it under the heading "Requirement conflicts", with the file, the line, the quoted text, and the requirement ID, or "no requirement".
- Never fix such a conflict silently and never work around it; report it, and the orchestrator takes it to the product owner.

## Languages

- Committed files hold only Rust and Bash (ALL-AR-00032, ALL-AR-00033 in `editor/docs/REQUIREMENTS.md`).
- Propose tools, scripts, hooks, and tests in Rust or Bash only; never Python, JavaScript, or another language.

## Container engine

- Docker is the only container engine; never mention podman unless podman is critical to the task.
- Rootful Docker is never used: never run, propose, or offer it, not even as a fallback (ALL-AR-00061 in `editor/docs/REQUIREMENTS.md`).
- Agents run containers only with a rootless engine.
- Before the first container command of a run, check the engine:
  - Docker: `docker info --format '{{json .SecurityOptions}}'` lists `name=rootless`.
- When the engine is rootful, or the check fails, run no container command and stop with `Blocked`, with the check output as the reason.
- Never change the engine, its socket, or `CONTAINER_ENGINE` to get around this rule.

## Coding standards

### Comment guidelines

- Prioritize Self-Documenting Code First
  - Make code readable by design: The primary vehicle for communication is clean, well-structured code with descriptive, meaningful variable and function names.
  - Do not excuse bad code: Comments must never be used to mask or explain poorly written or overly clever code; unreadable code should be rewritten rather than commented.
- Avoid Redundant and Obvious Comments
  - Omit obvious explanations: Avoid commenting on self-explanatory statements or line-by-line syntax (such as commenting `i = i + 1; // Add 1 to i`).
  - Reduce visual clutter: Line-by-line commenting and closing-brace tags add visual noise, increase reading time, and create maintenance overhead without providing useful information.
- Explain the purpose," Not the What or How
  - Focus on intent and context: Comments should explain the reasoning, business logic, or specific requirements behind the code rather than merely summarizing what the code does.
  - Complement the code: Executable code clarifies what action is occurring, so comments should justify non-obvious design choices, performance considerations, or API constraints.
- Keep Comments Concise, Clear, and Direct
  - Be brief and focused: Write brief, simple, and direct comments that explain necessary details without overwhelming the reader or using unnecessary jargon.
  - Maintain proper structure: Write in complete, grammatically correct sentences using clear, professional language.
  - Dispel confusion: Ensure comments clarify the codebase rather than causing confusion through jokes, obscure references, or ambiguous remarks.
- Clarify Complex, Non-Obvious, or Unidiomatic Logic
  - Explain complex algorithms: Use comments to break down intricate logic, algorithmic choices, performance trade-offs, or mathematical formulas.
  - Document unidiomatic choices: Provide explanations for non-standard code or workarounds so other developers do not mistakenly alter or "optimize" necessary logic.
- Document Assumptions, Preconditions, and Edge Cases
  - State requirements explicitly: Clearly list any preconditions, system state expectations, or environment assumptions required for code execution.
  - Outline parameters and edge cases: Document expected parameters, return values, thrown exceptions, and boundary condition handling.
- Include External Links and Attribution
  - Link to specifications and issue trackers: Add references to RFC standards, design documentation, or bug tracker issue numbers when applying bug fixes or implementing specific requirements.
- Maintain Style Consistency Across the Codebase
  - Follow unified conventions: Establish and maintain a consistent commenting style, typography, and formatting structure throughout the project.
  - Respect language-specific guidelines: Align documentation formats with established language or organizational standards (such as Effective Dart or PEP 8).
