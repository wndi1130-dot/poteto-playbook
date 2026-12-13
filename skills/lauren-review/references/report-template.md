# Lauren review | <repository> · <YYYY-MM-DD>

**Decision** / <highest-impact prevention, supporting incident IDs and proof status>

## Scope and evidence | 조사 범위

- Outcome, owned paths, exclusions and date windows with timezone
- Original branch and revision, comparison base, report destination
- Corpus baseline, sync outcome and newest applicable source
- Local evidence used, any authorized transfers and excluded sources

| Source | Window and method | Raw counts | In-scope counts | Limitations |
| --- | --- | --- | --- | --- |
| Git | Revision range, helper or manual | Non-merges, fix matches, revert matches | Reviewed revisions, confirmed incidents | Overlap, sampling, shallow history |
| Reviews | Reviewer, local export or approved API | Comments and threads | Confirmed corrections | Coverage |
| Sessions | Host and project filter | Sessions, user messages, correction candidates | Confirmed corrections | Truncation, exclusions, gaps |

Use `unavailable` for missing evidence and `0` only for an observed zero.
Keep raw private records out of the report.

## How the user steers work | 사용자의 교정 방식

| Repeated correction | Constraint given upfront | Disliked outcome | Redacted evidence ID |
| --- | --- | --- | --- |
| <pattern> | <constraint> | <effect> | <session prefix and date or review ID> |

## Mistake classes | 함정 표

| ID and impact | Distinct incidents / raw signals | Evidence IDs and counterevidence | First wrong decision | Highest feasible layer | Why higher layers fail |
| --- | --- | --- | --- | --- | --- |
| <class> | <counts and denominator> | <revision, review, session> | <symbol and condition> | <placement> | <reason> |

Record merged duplicates, rejected candidates, and the difference between suspected and confirmed cases.

## Redesign and prototype | 재설계

- Class ID, caller example, two shapes, selected boundary and rejected tradeoff
- Invariant, enforcement point, existing debt baseline and new violation diagnostic
- Prototype branch or workspace, open question, measured answer and remaining human decision
- Verification skill coverage, untested entry points and exception owner or expiry where applicable

## Supersession / No-Prose Audit

| Decision | Older date and URL | Newer date and URL | Conflict and applied change |
| --- | --- | --- | --- |
| <scope> | <prior position> | <current position> | <effect or no applicable conflict> |

| File and claim | Bytes before / after | Classification | Enforcement or remaining judgment | Disposition and evidence |
| --- | --- | --- | --- | --- |
| <path, class ID> | <counts> | <category> | <symbol or check> | <keep, convert, remove or defer> |

Record total bytes, protected constraints, task IDs, rubric and preregistered pruning threshold.
Use the [ablation procedure](../../poteto-playbook/references/01-default-review-mode.md).

| Task and arm | Valid replicates | Median and spread | Probes passed / total | Unopened files, leaks and grading defects | Decision |
| --- | --- | --- | --- | --- | --- |
| <task, A/B/C> | <count> | <scores> | <counts> | <observations> | <effect and action> |

## Verification Proof (Real Past Commit Failure)

For each check, name the incident, invariant, identical command, tool version and fixture.

| Check ID | Real bad revision and triggering input | Expected failure, observed exit and excerpt | Fixed control revision, exit and result | Near miss and false positives | Status |
| --- | --- | --- | --- | --- | --- |
| <ID> | <hash, input> | <reason, code, output> | <hash, code, output> | <observations> | <proven or proposal only> |

- Local and CI command parity, actual runs, evidence location and adoption status
- Independent replay or missing evidence, unrun checks and reasons
- Original branch, revision and worktree status before and after

## Open risk and next decision | 남은 판단

<Highest unresolved risk, missing observation and one next action>
