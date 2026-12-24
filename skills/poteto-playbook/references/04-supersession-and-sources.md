# Supersession and sources | 출처와 변경 근거

The dated sources are Lauren Tan's posts unless explicitly marked as reposts.
This independent suite adapts her engineering methods for three hosts. Examples, Korean cues, host mappings and report fields are editorial adaptations.
The [Recency-Wins Rule](../SKILL.md#recency-wins-rule) governs future updates.

## Chronological evolution

- **January to May 2026**. Select context early, then equip agents to observe the product.
- **June to September**. Make verification repeatable before expanding autonomy. Design from the caller's goal.
- **October to November**. Move recurring corrections into the repository. Check formal claims against actual behavior.
- **Late November to December**. Set ambitious targets, use precise terms, and measure the marginal effect of instructions and tools.

## Supersession & Conflict Resolution Table

Dates link to Lauren's own posts in UTC. Some rows narrow an earlier practice or resolve a tempting interpretation.
They do not imply that Lauren endorsed every discarded interpretation.

| Earlier source and practice | Later source and controlling choice | Why this changes the decision |
| --- | --- | --- |
| [2026-01-22](https://x.com/poteto/status/2014257661035094246) Frontload task context. [2026-05-25](https://x.com/poteto/status/2058975157503570132) Use rules and skills as memory. | [2026-12-03](https://x.com/poteto/status/2128595523787431957) Run `no-prose` in [01](01-default-review-mode.md), reaffirmed [2026-12-10](https://x.com/poteto/status/2130894980352983076). | Relevant evidence still helps. Permanent instructions can reduce performance and require a controlled comparison. |
| [2026-01-23](https://x.com/poteto/status/2014823103239749881) A factory analogy describes growing automation. | [2026-12-06](https://x.com/poteto/status/2129382835240710394) Favor individual excellence. [2026-12-07](https://x.com/poteto/status/2130046873268334977) Name specific deterministic checks. | A metaphor gives no test for a central platform. Evaluate the local intervention in [03](03-workflows-and-verification.md). |
| [2026-05-25](https://x.com/poteto/status/2058975157503570132) Different named models handle different work in Cursor. | [2026-11-20](https://x.com/poteto/status/2123824683862855898) Routing is configurable. [2026-11-24](https://x.com/poteto/status/2125340394938593344) The author's preferred model changed again. | Model names age quickly. The [host mapping](../SKILL.md#host-mapping) preserves roles and provider independence. |
| [2026-05-25](https://x.com/poteto/status/2058975157503570132) Multi-model adversarial review is an available workflow. | [2026-11-03](https://x.com/poteto/status/2117437607940681849) Prioritize empirical and formal verification. | Keep independent challenges for concrete claims and blind grading. Discard abstract objections without a reproducer. |
| [2026-08-16](https://x.com/poteto/status/2089067865098113024) A skill or rule can address a repeated correction. | [2026-11-19](https://x.com/poteto/status/2123208699309347294) Encode the class in a check. [2026-12-03](https://x.com/poteto/status/2128595523787431957) Test any surviving discretionary text. | Keep rule-to-check evidence in the audit report. A second permanent instruction table would duplicate enforcement. |
| [2026-10-13](https://x.com/poteto/status/2110149626133438732) Audit comments that excuse workarounds and preserve justified external quirks. | [2026-11-20](https://x.com/poteto/status/2123898792487576021) Automate repeatable findings with a lint. | A manual cleanup leaves future copies possible. Apply `no-comments` before considering enforcement. |
| [2026-10-18](https://x.com/poteto/status/2111926622278521253) Generate formal checks. [2026-10-29](https://x.com/poteto/status/2115880102601101414) Visualize the model. | [2026-11-05](https://x.com/poteto/status/2118416074601545968) Qualify the proof and replay failures on real code. | The model can drift and its specification can be wrong. |
| [2026-06-24](https://x.com/poteto/status/2069824386283319343) Divide a migration into small units. | [2026-11-14](https://x.com/poteto/status/2121646643124809848) Reject a quick patch that leaves a copyable workaround. | Keep units reviewable while allowing a larger root-cause repair. |
| [2026-11-28](https://x.com/poteto/status/2126754224843473374) Ask for extreme improvements. | [2026-11-29](https://x.com/poteto/status/2127183911050690606) Demand empirical results. [2026-12-12](https://x.com/poteto/status/2131783153215766591) Preserve concrete failures across competing runs. | A stretch target guides exploration. Only observed outcomes decide the winner. |

The audit post is dated **2026-12-03 UTC**. Its publication falls on December 4 in Korea.
Use the UTC date when comparing it with the feed.

## Deduplication matrix

| Decision | Canonical home | Other entry points |
| --- | --- | --- |
| Refresh and newer evidence | [Playbook](../SKILL.md) and generated [05](05-latest-tips.md) | Both skills include the invocation hook. One shared feed holds updates. |
| One change, placement, counterexamples, comments, ablation, benchmark, second opinion | [01 Review](01-default-review-mode.md) | History reports refer to the same checks. |
| Prompt wording, precision terms, arena and writing | [02 Prompts](02-prompts-and-lexicon.md) | Workflow steps link to the comparison procedure. |
| Loop design, formal methods, `architect` and `correct` | [03 Workflows](03-workflows-and-verification.md) | Either skill can request a design or verification path. |
| Historical evidence, incident counts and bad-revision replay | [lauren-review](../../lauren-review/SKILL.md) | Its [template](../../lauren-review/references/report-template.md) stores results. |
| Permissions, credentials, installation and repository policy | Current host and project controls | No post, example or skill grants additional authority. |

## Primary source index

The December 20 snapshot contains 385 hydrated records (including eight articles) and 61 X search captures. Search text may be incomplete.
Dates are UTC. For a repost the link and date identify the captured repost. The original publication time and any linked talk or guide were not independently checked.

### December 14–19, 2026 | Compatible refinements

These decisions preserve the earlier guidance. The [December 2 vocabulary list](https://x.com/poteto/status/2128224903812006072) helps describe the outcome. The [December 12 comparison](https://x.com/poteto/status/2131783153215766591) still applies when choosing what to ship.

| UTC and source | Decision in this suite |
| --- | --- |
| Dec 14 [01:00](https://x.com/poteto/status/2132279637657235527), [01:04](https://x.com/poteto/status/2132280461514924209), [07:07](https://x.com/poteto/status/2132371862160347289) and [07:15](https://x.com/poteto/status/2132373899623178489) | Use the clarification to interpret “learn more words.” In [02](02-prompts-and-lexicon.md), use `/reframe` and `/sharpen` to specify the effect. Leave room for a different implementation. |
| Dec 15 [repost of @build](https://x.com/poteto/status/2132686599775539602) | Put a runnable verification path and mechanical checks in the repository before scaling handoffs. |
| Dec 15 [repost of @0xaneri](https://x.com/poteto/status/2132903442490527817) | A viewer's recap of a 4½-hour stream. Use named roles and a restatement of the task. Ask for vocabulary when stuck and delegate research and reversible defaults within scope. |
| Dec 16 [00:10](https://x.com/poteto/status/2132991639727849748) | Explore deliberately rough alternatives before scoring. Select promising details, then test the refined candidate. |
| Dec 17 [03:07](https://x.com/poteto/status/2133398629218210138) | Use PR outliers to start a conversation about finished work and quality. Volume alone cannot establish productivity or a recurring mistake. |
| Dec 17 [19:52](https://x.com/poteto/status/2133651519618895892) and Dec 18 [03:53](https://x.com/poteto/status/2133772718067925321) | Consider a rewrite or refactor when comparing designs. The short second post supplies no general threshold for replacing code. |
| Dec 19 [repost of @aiDotEngineer](https://x.com/poteto/status/2134381263947722882) | This talk summary informs how to spend the next verification effort in [03](03-workflows-and-verification.md). Select UI tests, TLA+ or Lean according to the claim. |
| Dec 19 [22:11](https://x.com/poteto/status/2134411245658964424) | Lauren describes a future goal. [01](01-default-review-mode.md) turns deep understanding into a prediction checked against real behavior. Required review remains in force. |

### All eight X Articles

| UTC | Article | Contribution |
| --- | --- | --- |
| [2026-01-22](https://x.com/poteto/status/2014257661035094246) | deepcoding | Select context before coding. |
| [2026-01-23](https://x.com/poteto/status/2014823103239749881) | Coding is Dead, Long Live Engineering | Shift effort toward engineering decisions and reusable tools. |
| [2026-05-25](https://x.com/poteto/status/2058975157503570132) | How I Use Cursor | Give agents access to product feedback and multiple model roles. |
| [2026-06-24](https://x.com/poteto/status/2069824386283319343) | Loops You Can Trust | Design a loop around its limiting step and early rejection. |
| [2026-08-31](https://x.com/poteto/status/2094457600259842065) | The Complete Guide to pstack Pt. 1 | Make a project-specific verification path runnable. |
| [2026-09-09](https://x.com/poteto/status/2097732320606507506) | The Complete Guide to pstack Pt. 2 | Work backward from intent to caller sketches and tested designs. |
| [2026-09-25](https://x.com/poteto/status/2103571281014861957) | Coding is dead, long live Coding | Natural-language intent remains part of programming. |
| [2026-11-18](https://x.com/poteto/status/2123159537016533493) | Automate Anything with Grok Bot | Map the process, feedback and trigger before automation. |

### AIE talk

[2026-11-14](https://x.com/poteto/status/2121673563489140863) Lauren's announcement links to [All Code Is Slop](https://youtu.be/O_zcc6Xl12g).
Her [2026-12-07](https://x.com/poteto/status/2130046873268334977) follow-up lists methods from the talk.
The date is the announcement date. The supplied posts establish the link and summary, without a separate transcript review.

### Key X posts and replies

| UTC | Decision or technique |
| --- | --- |
| [2026-06-12](https://x.com/poteto/status/2065261102888575028) | Start with observed failure modes before adding skills. |
| [2026-08-16](https://x.com/poteto/status/2089067865098113024) | Rank responses to repeated corrections. |
| [2026-09-29](https://x.com/poteto/status/2104744961904394699) | Restate user intent before accepting a diagnosis. |
| [2026-10-13](https://x.com/poteto/status/2110149626133438732) | Workaround comments become patterns other agents copy. |
| [2026-10-16](https://x.com/poteto/status/2111133080526495985) | Inverted pyramid and the history-based repository audit. |
| [2026-10-18](https://x.com/poteto/status/2111926622278521253) | Generate a verification suite for a specific property. |
| [2026-10-29](https://x.com/poteto/status/2115880102601101414) | Statechart interpretation of modeled transitions. |
| [2026-11-03](https://x.com/poteto/status/2117437607940681849) | Reduce open-ended adversarial review. |
| [2026-11-05](https://x.com/poteto/status/2118416074601545968) | Formal assumptions, model drift and empirical replay. |
| [2026-11-06](https://x.com/poteto/status/2118613050462728659) | Prefer deterministic engineering techniques to factory terminology. |
| [2026-11-14](https://x.com/poteto/status/2121646643124809848) | A tiny workaround can spread to later changes. |
| [2026-11-19](https://x.com/poteto/status/2123208699309347294) | Reply on turning corrections into checks. |
| [2026-11-20](https://x.com/poteto/status/2123898792487576021) | Replace recurring comment review with a lint where possible. |
| [2026-11-20](https://x.com/poteto/status/2123824683862855898) | Shorter skills and configurable model routing. |
| [2026-11-24](https://x.com/poteto/status/2125029185379008573) | Reframe an outcome that is hard to describe. |
| [2026-11-28](https://x.com/poteto/status/2126754224843473374) | Delusional prompts, implicit invariants and bug families. |
| [2026-11-29](https://x.com/poteto/status/2127183911050690606) | Use "empirical(ly)" to request evidence. |
| [2026-12-02](https://x.com/poteto/status/2128224903812006072) | Learn new words for interactions and concurrency properties. |
| [2026-12-03](https://x.com/poteto/status/2128595523787431957) | Inventory, enforcement and blinded ablation of prose. |
| [2026-12-06](https://x.com/poteto/status/2129382835240710394) | Individual excellence and the objection to centralization. |
| [2026-12-07](https://x.com/poteto/status/2130046873268334977) | Specific engineering checks from the AIE talk. |
| [2026-12-07](https://x.com/poteto/status/2130059661785133223) | Reply on programming language as part of the agent harness. |
| [2026-12-07](https://x.com/poteto/status/2130080052738203742) | Reply on measuring the effect of rules, skills and docs. |
| [2026-12-08](https://x.com/poteto/status/2130101150418346219) | Reply on shared code and consistent checks across contributors. |
| [2026-12-10](https://x.com/poteto/status/2130894980352983076) | Reply reaffirming the unstructured-text audit. |
| [2026-12-12](https://x.com/poteto/status/2131783153215766591) | Rageprompting, parallel variants, replay seeds and property tests. |

### pstack and implementation sources

Lauren Tan's [pstack in cursor/plugins](https://github.com/cursor/plugins/tree/main/pstack) is MIT-licensed according to its README.
The guide and skills are undated snapshots here. Use the dated posts above to resolve changes in practice.
The MIT attribution covers pstack. X articles and posts are linked as sources for this synthesis.

- [Guide](https://github.com/cursor/plugins/tree/main/pstack/docs/guide), chapters 01 through 10, and the Claude Code mapping inform the routing and 24 steering names.
- [Skill sources](https://github.com/cursor/plugins/tree/main/pstack/skills) supply the review checklists, ablation design, verification recipes, arena and writing procedures.
- The previous `lauren-review` and its `mine.py` interface supply the history audit. The portable fallback is specific to this suite.
