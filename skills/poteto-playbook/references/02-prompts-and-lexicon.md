# Prompts and lexicon | 프롬프트와 용어

Pick the missing decision. State the desired outcome, the real constraint, a failing input and the evidence that would settle it.
These are original prompt examples. The [source index](04-supersession-and-sources.md) dates the vocabulary and techniques.

## In your own words | 의도 확인

> Restate what the caller needs and what would count as success. Trace one example from input to the final record. Separate what the code does from why the old decision was made. Leave my theory of the cause out of the first pass.

Use `how` for a runtime trace and `why` for the originating change, its constraint and whether that constraint still holds.
For a fuzzy request, ask the agent for two terms that would lead to different designs. Use `/reframe` to learn the expert vocabulary and `/sharpen` to make the task deeper rather than bigger. These work as prompt patterns even without installed slash commands:

- **`/reframe` (exact vocabulary)**: start from the user's files, code and raw words. If ambiguous, list 2–3 candidate problems with one distinguishing sign each and pick the most likely. Stop as soon as the distinguishing terms change what gets built; reserve the full research format (8–12 ranked terms with verified links, 2–3 neighboring fields with transfer limits, omitted concerns and rewritten brief) for explicit vocabulary research. Verify every link before citing; drop unconfirmed citations.
- **`/sharpen` (deeper, not bigger)**: before rewriting the prompt, answer four questions: (1) what a top professional would do that was not asked; (2) the rawest source material to start from instead of digested summaries; (3) concrete methods and tools; (4) an objective signal outside the user and agent proving the result is right. Have the rewritten prompt prototype choices an experiment can settle and reserve product or taste choices for the human.

> “The screen is cluttered” could mean fewer controls or a *diegetic UI*. If the goal is immersion, show remaining charge on the tool in the scene. Can the player read it while moving with the overlay off?

If an expert brief prescribes every step, separate hard constraints from the author's hunches. Keep the charge visible and preserve accessibility. Leave the rendering technique open unless the user requires one.

## Delusional prompts | 목표를 크게 잡기

Use an extreme target to surface a different design. Keep the target separate from the result.
Choose one prompt and pin the comparison before changing anything.

- **Performance** / 속도. "Aim for a 100x faster import. Keep durability and output identical. Derive the physical ceiling first. Show where the next factor of two would come from."
- **Deletion** / 단순화. "Try cutting this adapter layer in half. Count maintained code, include displaced complexity and replay every public caller against both versions."
- **Correctness** / 불변량. "Find the implicit invariants of this queue. Prove each within explicit assumptions or hand me the smallest counterexample. Turn each past fix into a property where possible."

If the target fails, return the measured bound, limiting assumption and best verified candidate.
A target gives no permission to weaken the workload or remove a required behavior.

## Empirical(ly) | 실측으로 입증

> Be empirical. Prove empirically that a retry after a lost acknowledgement cannot duplicate this order in the tested scenario. Force the lost acknowledgement. Show the input, attempts, final stored IDs, baseline and replay command. Say which schedules you did not exercise.

Replace "looks right" with the observation that would disprove it.
Send performance claims to the [benchmark checklist](01-default-review-mode.md#5-empirical-proof-and-7-question-benchmark-checklist).

## Prose-to-code audit | 지시문 줄이기

> Run the [no-prose audit](01-default-review-mode.md#no-prose--실행-가능한-규칙과-블라인드-비교) on the import instructions. For each claim, point to the check that would still catch a violation if the sentence vanished. Return the enforcement diff or proposal, the blinded scorecard where available and the smallest justified text.

## Rageprompting and parallel arena exploration | 병렬 후보 비교

When the shape is still unknown, try a rough pass before scoring. List the obvious layouts, set them aside and put several deliberately different throwaway sketches behind one switcher. Sometimes you need to build the same thing repeatedly before its core becomes obvious; keep early builds cheap and disposable until the essential invariant or interaction emerges. Pick a useful detail, such as where the eye lands first, and refine it into a candidate. The comparison below starts once you can name what should improve.

Use intensity to specify hard cases, bounds and a stop condition. Keep the task reproducible.

> Give me three independent versions of this interaction. Replay the same input trace at two frame rates. Save the first dropped input as a seed. Pick the version that responds fastest without breaking the timing contract.

1. Freeze one artifact, shared inputs, three to six scorable criteria and a resource limit. Put hard invariants ahead of preferences.
2. Use [fresh contexts](03-workflows-and-verification.md#fresh-contexts) with disjoint outputs when authorized. Otherwise sketch alternatives locally and label them sequential.
3. Run the same probes on every candidate. Score each before reading anyone else's ranking. For a contested decision use the [independent opinion protocol](01-default-review-mode.md#6-independent-second-opinion).
4. Choose a base by evidence. Break a tie on the smaller public API. Carry over a losing idea only if it improves a named criterion. Rerun the full contract on the combined result.
5. Name the winner, rejected tradeoff, failed or missing attempts and replay evidence. If outputs solve different tasks, repair the brief before comparing.

## Precision engineering lexicon | 현상을 정확히 부르기

Choose the term that changes the test.
The first twelve terms follow the December 2 vocabulary list. The probes are examples.

| When you see this | Ask for | Check it this way |
| --- | --- | --- |
| A jump just after leaving a ledge vanishes | `coyote time` | Sweep delays on both sides of the grace interval. |
| Contact lacks weight | `hitstop` | Count the local pause frames and verify queued input survives. |
| Contact reads a frame late | `impact frame` | Align first contact, pose and feedback on the same frame trace. |
| A fast request still feels slow | `perceived latency` | Measure input to first useful feedback separately from completion. |
| A save stalls the UI | `optimistic UI` | Apply locally, reject the request and verify rollback without losing newer edits. |
| One optional service takes down the page | `graceful degradation` | Disable it and finish the primary task. |
| First use exposes every setting | `progressive disclosure` | Complete the common case and then locate an advanced option. |
| People choose the wrong link | `information scent` | Ask what the label predicts before revealing the destination. |
| Jobs stay pending forever | `liveness` | Under stated scheduling assumptions, require each accepted job to reach a terminal state. |
| Workers all wait on each other | `deadlock freedom` | Find a reachable unfinished state with no enabled progress action. Check starvation separately. |
| Concurrent reads seem impossible | `linearizability` | Seek a legal sequential history preserving real-time order of non-overlapping calls. |
| A property passes even with a broken handler | `vacuously true` | Count antecedent hits. Force one and confirm a faulty result fails. |
| Input just before landing disappears | `input buffering` | Queue the input and verify consumption exactly once before expiry. |
| Music masks a cue | `audio ducking` | Measure attenuation during the cue and recovery after it ends. |
| Landing wipes horizontal speed | `momentum preservation` | Compare velocity immediately before and after contact under identical input. |

## unslop | 문장 다듬기

- Open with the decision or observed failure. Put the input, actor and consequence in the same short passage.
- Keep one name per concept. Preserve literal identifiers, units, uncertainty and source attribution.
- Replace vague praise and unnamed authority with the mechanism or a measured value. Cut any sentence that could describe any project.
- Remove filler openings, decorative punctuation, forced lists and generic endings. Read the result once for lost constraints.
- Example rewrite for a hypothetical trace: "The second delivery wrote a second row for order 17. The unique index rejected it on replay."

## Core steering principles | 판단을 바꾸는 24가지 기준

Scan only for the current decision. For each principle you cite, **state which decision it changed** and omit unchanged ones.

### Scope and design
| Steering phrase | Decision trigger |
| --- | --- |
| Laziness Protocol | An extra layer appears. Choose the smallest change that removes the cause. |
| Foundational Thinking | Logic comes first in the draft. Settle data layout and shared ownership first. |
| Redesign from First Principles | A new requirement creates exceptions. Sketch it as an original requirement. |
| Attack the Premise | Two fixes fail the same check. Test their shared assumption before a third attempt. |
| Subtract Before You Add | A new adapter overlaps obsolete ones. Determine what can disappear first. |
| Minimize Reader Load | A trace crosses wrappers or hidden state. Collapse a hop or narrow mutable scope. |
| Outcome-Oriented Execution | A migration preserves a temporary bridge. Specify the bridge's removal condition. |
| Experience First | Implementation convenience changes the interaction. Use the user's acceptance path to decide. |
| Exhaust the Design Space | No precedent settles the choice. Compare working alternatives in the arena above. |
| Build the Lever | The same manual operation recurs. Make its execution or proof rerunnable. |

### Architecture
| Steering phrase | Decision trigger |
| --- | --- |
| Model the Domain | Repeated branches describe one rule. Choose a single representation. |
| Boundary Discipline | Untrusted values pass through layers. Parse at entry and pass a validated value inward. |
| Type System Discipline | A signature permits contradictions. Represent only the valid variants. |
| Make Operations Idempotent | A delivery can repeat. Define one stable outcome for retries. |
| Migrate Callers Then Delete Legacy APIs | Old and new internal routes coexist. Include consumers and retirement in one migration. |
| Separate Before Serializing Shared State | Writers compete. Test whether disjoint resources remove the need for locking. |

### Proof, delegation and learning
| Steering phrase | Decision trigger |
| --- | --- |
| Prove It Works | A proxy passes. Open or drive the artifact the user receives. |
| Fix Root Causes | A symptom invites a guard. Trace the first incorrect transition. |
| Sequence Work into Verifiable Units | A sweep has one final check. Split at independently testable boundaries. |
| Test Behavior, Not Implementation | A refactor breaks a mock assertion. Identify the caller-visible contract. |
| Explain the Number | A metric drives a decision. Use the benchmark checklist in [01](01-default-review-mode.md). |
| Guard the Context Window | Logs crowd out decisions. Use [fresh contexts](03-workflows-and-verification.md#fresh-contexts). |
| Never Block on the Human | An authorized choice is reversible. Make the assumption explicit and test it. |
| Encode Lessons in Structure | A correction repeats. Shift left through `correct` in [03](03-workflows-and-verification.md). |
