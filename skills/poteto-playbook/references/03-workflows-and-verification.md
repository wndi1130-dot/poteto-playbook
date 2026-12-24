# Workflows and verification | 검증 루프 설계

Start with one observable finish condition. Work backward to the first uncertain step.
Use [default review](01-default-review-mode.md) for acceptance and [source notes](04-supersession-and-sources.md) for provenance.

## Loops you can trust | 3-minute egg

In the breakfast example, the egg sets the serving time. Time the toast and coffee around it.
In a code change, measure time waiting for reproduction, builds, verification and human decisions.
If reproduction takes longest, adding more fix attempts grows the queue.

1. Perform one unit manually. Save a known good result, a failure and the signal that distinguishes them.
2. Give the agent the same input, tools and observable signals. Automate the limiting step first.
3. Gate each handoff at the cheapest point where failure is visible. Keep work in flight within the capacity of the slowest check.
4. Run under supervision. Inspect failed and successful traces for false positives. Promote only stages that reliably reject bad inputs.
5. For unattended runs, specify triggers, scope, stop predicate, resource ceiling and recovery point. Stop a failing unit on missing evidence or repeated failure under the same assumption. Resume from the last verified unit.

| Stage | Pass forward | Stop when |
| --- | --- | --- |
| Triage | Version, expected behavior, smallest input | Duplicate or intended behavior |
| Reproduce | Failing command, trace, reusable fixture | The baseline never exhibits the symptom |
| Change | First wrong transition, smallest independent diff | The cause lies outside the agreed boundary |
| Verify | Same replay, adjacent caller, observed result | The original failure persists or another path regresses |

For a migration, prove one representative unit, including hidden consumers.
Prefer a syntax-aware transform for repeated edits. Log unit, decision, check and artifact after each slice.
Finish by counting old callers, checking the removal of the old API and rerunning the full user path.

## Create a verification skill | 실제 제품 경로

Read the build scripts, tests and existing drivers. Select the entry point a user actually touches.
When reviewers repeatedly check the same path by hand, put a runnable example and its failure check beside the code. Have the agent run it before handoff. Confirm the repository's normal check command catches a deliberately broken case.
Write a project-local `verify-<app>` skill with a trigger naming the app and changed behavior.

| Section | Discover and record |
| --- | --- |
| Launch | Exact command, environment, disposable profile, port, migrations, seed and identity of the instance started |
| Doctor | A usable operation against seeded data. A listening port alone is insufficient. |
| Feature map | User goal, all known entry points, preconditions, driver action, expected result and known traps |
| Drive | Existing browser driver for UI, terminal session for CLI, request and persisted effect for API, real caller for library |
| Evidence | Before and after, command, exit status and durable artifact location outside temporary data |
| Cleanup | Release only resources owned by this run on success and failure. Verify the evidence remains readable. |

Follow the new skill cold through one mapped journey. A missing fixture is a failed setup.
List untested routes and differences between stand-ins and the target environment.
Keep the skill in draft until the full launch-to-cleanup cycle works. Refresh the map when entry points change.

## Formal checks

Once a candidate works, spend the next tokens on the weakest unverified claim. Drive a visible interaction through the UI, model competing transitions in TLA+, or prove a precisely stated theorem in Lean. Pick the check whose failure would change the decision.

Choose a costly promise that ordinary tests seldom exercise. State the harm, property, assumptions and code symbols.
Use the least expensive method that answers the question.

| Question | Method | Evidence and limits |
| --- | --- | --- |
| Can interleavings lose an acknowledged job? | TLA+ with TLC | Map initial state, atomic actions and fairness to real transitions. Check safety and liveness separately. Report bounds, explored states and violations. |
| Can this implementation overflow for bounded inputs? | A verifier that runs against the code, such as Kani or CBMC where supported | State input and unwind bounds. If unavailable, use generated cases and label the result empirical. |
| Does the invariant hold for every list length? | Lean 4 | State the theorem and induction hypothesis. Build it, inspect dependencies and axioms, and disclose proof gaps, custom axioms and unchecked computation. |

**Statechart.** Sketch states, event guards, effects, terminal states and recovery paths.
Project the checked graph into a readable chart. Label abstractions and map each edge to code.
For a failure, show the shortest available trace and replay it against the implementation.
For a Lean result, show the theorem's dependency tree and assumptions separately from the runtime chart.
A diagram cannot establish a proof.

**Create a formal verification skill.** Save one reproducible command, tool version, covered symbols and last matched revision.
Demonstrate failure on a deliberately broken variant for each property. Compare a model violation with real behavior before classifying it.
On drift, recheck atomicity and assumptions before advancing the revision. Keep a genuine counterexample visible.
A theorem covers its specification. The product owner still decides if that specification describes the intended outcome.

## architect | 두 가지 설계

Write the caller's usage first. Trace existing owners, boundaries and error paths.
Sketch two genuinely different shapes with types, signatures, state ownership and module boundaries.
For example, compare a queue that owns retry state with a pure reducer plus a durable event log.
Run the same retry and recovery scenario through each. Choose the shape with one owner per fact and the least caller knowledge.
Prototype the uncertain assumption. Record the rejected shape and deciding observation.
Repeated exceptions, duplicated state or callers reaching through a boundary reopen the sketch.
If every patch duplicates the same workaround, include a refactor or rewrite among the candidates. Replay existing callers and a failure against both designs. Count migration and rollback costs before choosing the replacement.
Use the [arena](02-prompts-and-lexicon.md) for a contested design. Plan delivery after the shape survives the probe.

## correct | 반복 실수 제거

Group corrections by the first decision that made the error possible. Look for the same cause in dissimilar symptoms.
For repository-wide counts and historical replay use [lauren-review](../../lauren-review/SKILL.md).
Apply the [placement check](01-default-review-mode.md#2-inverted-pyramid-placement-check) to each class.
For existing debt, reject new occurrences and measure the baseline separately.
Put the replacement symbol in diagnostics. Scope exceptions to the offending line with reason, owner approval and expiry.
Keep evidence and enforcement pointers in the audit report. Retire redundant instructions via `no-prose`.

## Automate anything | 자동화 전 점검

- [ ] Name the goal and its independent quality signal. Walk through a real instance with the person who does it.
- [ ] Map inputs, tools, decisions, exceptions and sources of feedback. Capture a good and a rejected example.
- [ ] Assign repeatable transformations to code. Give judgment steps examples and a measurable acceptance test.
- [ ] Run one supervised cycle. Compare the final result with the source of truth and inspect a failure.
- [ ] Choose an event or schedule, deduplication key, retry boundary and explicit stop condition. Test duplicate delivery.
- [ ] Review outcomes and corrections. Change one step and replay the same examples before increasing autonomy.

## Software factories and individual excellence

Treat an outlying PR count as a question. What projects shipped, how well did they work, and which practice could another team reproduce? Check completions, user outcomes and defects before recommending the practice. Keep PR volume out of delivery targets.

At the next repeated intervention, identify the engineer who can change the responsible boundary.
Give that person a reproducible example. Compare intervention rate and escaped defects before and after the change.
Share the resulting check across teams where the same contract holds. A central service earns adoption by a measured improvement on that task.

**Language as harness.** Compare how the current language, type checker, compiler diagnostics and build tools guide the next edit.
Try an invalid transition and inspect the feedback an agent receives. Prefer a local type or API change when it closes the gap.
A language migration needs evidence from representative work, including costs to callers.

## Fresh contexts

For authorized handoffs, give each agent a name and one role. Have it restate the goal and success check before committing to a design. For a reversible choice, let it research the options, pick a default and give the deciding evidence. Keep decisions that need permission with the owner.

For independent exploration, give each authorized fresh subagent one question, the same pinned inputs, an output boundary and a check.
Send file pointers and a small reproduction. Keep bulk logs outside the main conversation.
Use separate outputs for parallel writers. Have each return a claim, evidence location, failed alternative and unresolved assumption.
Reopen the decisive artifact before reuse. When delegation is unavailable, run scoped passes locally and identify the shared context.
On restart, supply the last verified result and next failing check. Omit abandoned guesses.
