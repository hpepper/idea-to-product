# User Stories Running Notes

## 2026-12-02 Initial Stories

- Source: the charter alone, by product owner answer to Q-1 (recorded in `PLAN_STATUS.md` under item `plan`).
  - When `02_opportunity_assessment.md` is added, re-point each VoC to its `WFST-Voice-<Voice>-n` ID; story IDs stay.
- Q-2, not asked, default kept: story prefix `WFST-STORY-nnnnn`, matching the `WFST` requirement prefix.
- Q-3, not asked, default kept: the architect fills `Requirements` from the existing `WFST` IDs in `REQUIREMENTS.md` and adds requirements only for gaps.
- Security probes:
  - Data sensitivity: plan state only; free text of questions and answers may hold anything, so the state file and report must hold no secrets (assumption).
  - Authentication and roles: replaced on the second run, see below.
  - Untrusted input: command values and a hand-edited state file; covered by WFST-STORY-00001-Criterion-6, WFST-STORY-00002-Criterion-4, WFST-STORY-00004-Criterion-6, WFST-STORY-00006-Criterion-4.
  - Audit: append-only answers, WFST-STORY-00005-Criterion-1 and WFST-STORY-00005-Criterion-5; change history comes from git.

## 2026-12-02 Architect Story Gaps

Stories stay new; no story was traced yet, so criteria were reworded in place.

- Gap-1, security: the assumption "no authentication or roles" contradicted WFST-FR-00197, WFST-FR-00198, and the guards WFST-AR-00119 to WFST-AR-00137 (DD-013).
  - Assumption replaced with the caller and role guards; the caller name is declared, not authenticated.
  - Added WFST-STORY-00002-Criterion-7 and Criterion-8, WFST-STORY-00008-Criterion-5 to Criterion-7.
  - Residual risk: the developer, tester, and reviewer have unrestricted Bash and stay read-only by prompt rule only.
- Gap-2: WFST-STORY-00002-Criterion-3 now says the state of other tasks is unchanged, matching WFST-FR-00018.
- Gap-3: WFST-STORY-00003-Criterion-7 now follows the draft acceptance pass; "with its date" dropped pending Q-4.
- Gap-4: WFST-STORY-00007-Criterion-1 conflicts with the product owner decision of 2026-11-30 (WFST-AR-00081) and the charter "every scenario"; pending Q-5.
- Gap-5: WFST-STORY-00009 stays new, since the story file tracks story status, not build status; Criterion-3 now follows the draft migration review.
- Q-4, asked: does a story acceptance need a stored date? Default: no; git history dates the change.
- Q-5, asked: automated tests for every scenario, or only scenarios with a tool command? Default: only those with a tool command, others checked in the agent integration work item.

## 2026-12-02 Answers to Q-4 and Q-5

- Q-4 answer (a), Gap-3 closed: no stored acceptance date; git history dates the change.
  - WFST-STORY-00003-Criterion-7 stays as worded; no Criterion-8.
- Q-5 answer (a), Gap-4 closed: automated tests cover the scenarios that use a tool command.
  - WFST-STORY-00007 headline, description, Criterion-1, and Criterion-4 narrowed; scope bullet and O2 aligned.
  - Scenarios u, v, y2, z2, z3, z6, z7, and z12 are checked by tracing in the agent integration work item.
  - Open for the product owner: update the charter scope line "every scenario" and objective O2 to match.
- All nine stories stay new and go to the architect.
