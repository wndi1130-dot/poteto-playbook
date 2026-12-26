# Default review mode | 기본 검수모드 로렌탄

Review the requested change. Give the strongest reproducible finding first.
For a review-only request, propose changes and probes. Keep the checkout intact.
Use [source notes](04-supersession-and-sources.md) for dates and [workflows](03-workflows-and-verification.md) for implementation.

## 1. Frame the claim and its blast radius

- Restate the user-visible contract in one sentence. Name the base, candidate, changed inputs and expected outputs.
- Follow a real caller across the changed boundary. Check an indirect consumer such as a saved record, older client, queued job or cache.
- Identify the one fact the change depends on. Try to falsify it through that consumer. A call graph only identifies where to look.
- Compare base and candidate under the same conditions. Separate introduced defects, pre-existing behavior and untested risks.
- Before relying on a summary, explain who owns the state, predict what a failed retry will leave behind and check the prediction against a trace. Read the relevant code wherever the explanation breaks down. Keep required human review in place.

## 2. Inverted Pyramid Placement Check

For each failure class, descend until a layer can prevent it. Record why each higher layer cannot.
Whenever a correction happens ("shift left"), push the class as far up this table as possible so the repository blocks the next occurrence mechanically.
Use tests to prove a structural fix even when the fix belongs above tests.

| Priority | Question | Concrete placement |
| --- | --- | --- |
| 1. Code structure | Can the wrong path disappear? | Give one module ownership of the write. Migrate callers and retire the bypass. |
| 2. Types / invariants / lints | Can the boundary reject it? | Parse once into a constrained type. For a forbidden import, name the approved API in the lint error. |
| 3. Behavior tests | Does failure depend on execution? | Exercise the public operation with a real dependency or controlled fault and assert observable state. |
| 4. Minimal prose | Which choice still requires judgment? | Test the smallest scoped instruction in `no-prose` below. |
| 5. Human review | What cannot be decided by a check? | Name the tradeoff, decision owner and evidence they need. Feed recurring decisions back to step 1 of this table. |

## 3. Implicit invariants and counterexamples

1. Infer promises from callers, schemas, error paths and prior fixes. Write each as a quantified claim with preconditions and an observable outcome.
2. Challenge the quantifier. Try empty and boundary values, duplicate events, cancellation, reordered callbacks, partial writes and restart where relevant.
3. Show the shortest failing trace, initial state, expected and actual values. Run a positive control so an unreachable precondition cannot pass.
4. For a universal claim, give the proof scope or the explored bounds and remaining cases. See [formal checks](03-workflows-and-verification.md#formal-checks).

### Regression to property test | 버그를 속성으로

- Reproduce the failure on the broken revision through the cheapest faithful entry point. Check the reason it fails. Preserve the concrete regression.
- Generalize the input or event sequence. Use `proptest` in Rust or the project's generator and a separate oracle. Shrink failures and retain the seed and trace.
- Example property for a retried import: after any nonempty sequence of deliveries of one valid ID, exactly one matching row exists. Generate duplicate counts and interruption points. Also deliver distinct IDs to catch an implementation that discards everything after the first insert.
- Replay the same case and generated family on the fix. Check the property can fail on a known bad variant. If generation is impractical, document the concrete regression and coverage gap.

## 4. Audit the text that agents copy

### no-comments | 허가증처럼 쓰이는 주석

Inspect changed comments, nearby workarounds and narrow lint or type suppressions.
Ask what a future agent could justify by copying each one.

- Restatement or stale explanation → identify the redundant text.
- Excuse for a bypass → trace the symbol and introducing change. Remove the need for the workaround before retiring the comment. Treat suppressed correctness checks as open defects until tested.
- "Do not remove" → verify the external constraint against its owner, spec or reproducer. Encode the constraint where possible. Keep a short reason and evidence for an unavoidable exception.
- Preserve required notices and machine directives. Count removals, verified exceptions and unresolved constraints separately.

### no-prose | 실행 가능한 규칙과 블라인드 비교

Inventory agent-facing instructions, skills, comments, path rules and architecture or spec files in scope.
Record bytes by file and total before and after a multi-file audit. Classify each claim.

| Claim | Action |
| --- | --- |
| Duplicates existing enforcement | Point to the enforcing symbol or command and retire the duplicate. |
| Mechanically checkable | Implement the highest feasible layer. Show rejection of a real violation and acceptance of a valid case before removing text. |
| Requires judgment | Isolate a short candidate in its task or path. Reserve root text for decisions shared by all tasks. |

Keep mandatory policy, runtime and safety constraints in force across all arms. A proposed check cannot replace them.
Stop if no discretionary text survives. For an audit without edit or evaluation authority, list candidate changes and mark unrun steps.

**Fast isolation before full ablation.** When an agent gets sidetracked or degrades after a model upgrade, inventory mandatory contracts first, then isolate optional customizations (`--safe-mode` or disabling optional instructions/plugins/graph MCPs on a clean copy) and replay the failing task. A clean reset identifies a suspect configuration set—it does not prove every disabled instruction was harmful. Reintroduce components one by one for demonstrated recurring failures, and keep configuration, permission and version changes separate from prose-only comparisons.

**Blinded ablation (screening design)**

1. Pick 1 or 2 real tasks. Freeze the code, model, tools, budget, scoring rubric, stress probes and pruning rule before seeing outputs. Example on a 10-point scale: keep the larger set only for a median gain of at least 2 points with no probe regression. Treat three replicates per arm as a screening design for local pruning, not proof of universal superiority across repositories or models.
2. Run three fresh isolated replicates per task per arm. Change only text. A gets full instructions and skills, B domain guidance only, C minimal root instructions with no optional skills or extra docs.
3. Audit transcripts for files opened versus text injected. Flag reads of history, sibling branches, other runs or grader material. Exclude contaminated runs and replace them before comparing.
4. Strip branch names, hashes, notes and arm identifiers. Grade only diffs and built artifacts with automated probes and a separate cross-vendor judge. Reverse presentation order across pairs. Without independent grading, mark the comparison incomplete.
5. Report each arm's median, spread, probe pass count/total, byte cost, unopened files and leaks. Apply the registered rule to the tested sets. Isolate a file in another comparison before attributing a set effect to that file.
6. Prune losing optional text within scope. Route recurring misses back through the placement table.

## 5. Empirical proof and 7-question benchmark checklist

For a performance claim, first specify the workload, unit, baseline, user path and decision threshold.
Keep the raw runs and answer each question with an observation.

| Question | Evidence required |
| --- | --- |
| Why not double? | Profile separately. Identify the limiting resource and call site. Check whether the load generator saturated first. |
| Was it tuned? | Match data, versions, production builds, batching, pools and cache state. Tune both sides appropriately. |
| Did it break limits? | Compare throughput with physical capacity and savings with the original time spent in the changed step. |
| Did it error? | Count wrong results, rejections, retries and timeouts. Validate content against an oracle. |
| Does it reproduce? | Alternate A and B for at least five runs each. Report medians and ranges. Treat variation as large as the gap as inconclusive. |
| Does it matter? | Measure the full user path under realistic load and the changed step's share of it. |
| Did it even happen? | Verify work inside the timed interval with consumed results, persisted rows or completed requests. Await deferred work. |

Withhold a winner for unknown limits, untuned sides, unchecked errors or unconfirmed work.
For an explicitly requested rough estimate, one labeled run with error and work checks suffices. Never use it to select a winner.

## 6. Independent second opinion and approval-automation gate

For a consequential unresolved claim, use the [host mapping](../SKILL.md#host-mapping).
Give an authorized reviewer from another vendor the contract, scoped artifact and a falsifiable question.
Withhold the first verdict. Request one disconfirming input and a replay command.
Replay it locally and settle disagreements on the observed outcome. Skip speculative review rounds.
If unavailable, record the missing independent check and run the strongest local probe; a local fallback cannot satisfy a mandatory independent approval requirement.

**Separate five decisions:** reading code, understanding behavior, reviewing changes, approving merges and deploying. Automating one grants no authority over the others. Do not automate approval or skip routine human review for a change class until all five conditions hold:
1. **Held-out evaluation** on unseen incidents, seeded faults and clean changes (replaying only known past incidents risks test-set contamination).
2. **Comparable human baseline** measuring severity-weighted misses and false rejections under realistic conditions.
3. **Shadow operation** alongside human review before promotion.
4. **Explicit authorization** for that change class with mandatory review boundaries preserved.
5. **Continuous monitoring** with sampled human audits and automatic fallback on regressions, model changes or lost coverage.

## Output format

Lead with findings ordered by user impact. If none reproduce, name the scope tested and the largest remaining gap.

| Impact and location | Broken promise and shortest input | Base vs candidate evidence | Highest layer and why | Regression or next probe |
| --- | --- | --- | --- | --- |
| Severity, file and line | Preconditions, action, expected result | Command, observed values, artifact | Placement and rejected higher options | Case, property or seed |

Close with applicable benchmark or ablation results, independent replay status, and unverified claims with reasons.
Keep a suspected failure out of the confirmed findings until the evidence distinguishes it.
