# Boris Cherny workflow | 보리스 체르니 실전 워크플로 (2025–2026)

This reference integrates Boris Cherny's (`@bcherny`, creator of Claude Code) verified X corpus (204 records through Dec 25, 2026 UTC) and 2025–2026 podcasts into the shared suite.
Shared verification, blinded ablation, benchmarking, formal proofs and handoff mechanics remain canonical in [01 Review](01-default-review-mode.md), [02 Prompts](02-prompts-and-lexicon.md) and [03 Workflows](03-workflows-and-verification.md). Follow [scoped precedence](../SKILL.md#scoped-precedence--충돌-해소-순서); host capabilities and permissions always govern execution.

## 1. Retired early-2026 habits vs current rules | 구식 팁 폐기·교체표

Early-2026 tips built around older models are retired as universal defaults. Use the calibrated current rules below.

| Legacy habit (superseded) | Current calibrated rule | Evidence & guardrail |
| --- | --- | --- |
| Start every session in Plan Mode (`Shift+Tab` twice) ([Jan 2](https://x.com/bcherny/status/2007179845336527000)) | Start directly on ordinary, reversible tasks. Enter Plan Mode (and clear context on acceptance when a self-contained handoff exists) only on ambiguity, unproven models, multi-component shared state, costly rollback or divergence recovery. | [Jan 17](https://x.com/bcherny/status/2012663636465254662) · [May 24](https://x.com/bcherny/status/2058523623665627193) · Lex #507 `01:08:37` |
| Manually juggle 5–10 local terminal tabs and personal checkouts ([Jan 2](https://x.com/bcherny/status/2007179833990885678)) | Protect human attention. Delegate whole outcomes to persistent Projects, cloud runs or isolated batch worktrees and intervene on escalations. Retain local isolation when remote execution is unavailable or unauthorized. | [Dec 23](https://x.com/bcherny/status/2135821783450460597) · [Dec 23](https://x.com/bcherny/status/2135821785723757018) · Lex #507 `00:37:19–00:40:10` |
| Keep appending rules to `CLAUDE.md` after every mistake ([Jan 2](https://x.com/bcherny/status/2007179840848597422)) | Inventory mandatory contracts (`PRODUCT.md`, `DESIGN.md`, `SECURITY.md`, `verify.md`) first. On model upgrades or noisy behavior, isolate optional scaffolding and graph MCPs, replay known failures, shift recurring defects left into code/lints/tests, and reintroduce minimal prose only for proven recurring judgment misses. | [Jul 8](https://x.com/bcherny/status/2074997570317779038) · [Aug 8](https://x.com/bcherny/status/2085954130435248621) · [Dec 23](https://x.com/bcherny/status/2135852965693190250) · [Dec 23](https://x.com/bcherny/status/2135821797371326959) |
| Hand-orchestrate every static specialist subagent ([Jan 2](https://x.com/bcherny/status/2007179850139000872)) | Let the agent decompose implementation subtasks dynamically and run background subagents by default, **while strictly preserving named independent obligations** (code review, security, privacy, approval or distinct permissions/tools). | [Jun 29](https://x.com/bcherny/status/2071647677591466098) · [Dec 23](https://x.com/bcherny/status/2135829829660647748) · Lex #507 `00:45:42`, `01:07:00` |
| Click `y/n` on every tool call or maintain bloated manual allowlists ([Jan 2](https://x.com/bcherny/status/2007179854077407667)) | Use an authorized classifier/auto-mode where available and fix specific false denials via `/permissions`. Without a classifier, keep native host approvals and narrow, proven allowlists. Require authorization, bounded scope, acceptable data exposure and recoverability—never expand permissions for convenience. | [May 24](https://x.com/bcherny/status/2058519809214607704) · [Aug 7](https://x.com/bcherny/status/2085860677990883454) · [Dec 23](https://x.com/bcherny/status/2135821787854422273) |
| Build vector-DB RAG or graph MCPs for routine code search | Start with plain files, `grep` and `glob`. Add semantic or graph indexing only when plain search provably misses symbol resolution, generated code or cross-repo relationships, and measure recall, context cost and freshness. | [Dec 23](https://x.com/bcherny/status/2135852965693190250) · Lex #507 `02:10:56` |
| Hold prototypes and production (or all changes) to one flat bar ([Dec 27, 2025](https://x.com/bcherny/status/2004711722926616680)) | Keep one production correctness floor and scale automated verification (lints, E2E, scheduled fuzzing, automated code/security review, Lean/TLA+) with blast radius, generation volume and uncertainty. Disposable prototypes stay lightweight only while isolated from real credentials, customer data and production infrastructure. | [Sep 11](https://x.com/bcherny/status/2098217573276131577) · [Sep 22](https://x.com/bcherny/status/2102543349102338309) |
| Prescribe every implementation step in the prompt | Specify the outcome, evidence source, acceptance check, cadence and mandatory safety/migration ordering; leave execution steps to the agent. Only attach numerical targets where a real bottleneck exists (avoid proxy optimization). | [Dec 23](https://x.com/bcherny/status/2135821793848156191) · [Dec 23](https://x.com/bcherny/status/2135821801209184764) |

## 2. Model-upgrade harness ablation | 모델 세대 교체 시 하네스 다이어트

Treat prompts, hooks, skills, plugins and MCP servers as versioned dependencies whose value decays as models improve (Lex #507 `01:07:17–01:09:21`; secondary YC Startup School summary reports deleting >80% of legacy Claude Code prompt/scaffolding at Opus 5—treat that figure as historical context, never a quota).

Keep three experiments separate so you know what actually caused a change:

| Experiment | Variable changed | Held fixed | Canonical check |
| --- | --- | --- | --- |
| Model upgrade | Model version | Harness, tasks, checks | Baseline vs candidate replay |
| Prose ablation | Optional instructions | Model, tools, tasks, checks | [01 no-prose](01-default-review-mode.md#no-prose--실행-가능한-규칙과-블라인드-비교) |
| Harness ablation | One optional hook, MCP, plugin or tool group | Model, instructions, tasks, checks | Replay known failures + `/usage` & `/context` |

1. Freeze representative tasks, known past failures and mandatory contracts (`PRODUCT.md`, `DESIGN.md`, `SECURITY.md`, `verify.md`, safety gates).
2. Run the current harness on the new model as reference.
3. Isolate optional customization (`--safe-mode` or clean copy without optional prose/graph MCPs) and compare outcomes, latency and token cost.
4. Reintroduce only the smallest check or instruction that fixes a demonstrated recurring failure.
5. Guard against evaluation overfitting (Lex #507 `01:42:38`): validate on real workloads, not only curated benchmarks.

## 3. Whole-job delegation and venue selection | 실행 위치 선택

Delegate a complete, verifiable outcome rather than micromanaging single edits ([Dec 23 #6](https://x.com/bcherny/status/2135821793848156191), [Dec 23 #12](https://x.com/bcherny/status/2135821804933611812)). Retry tasks that previously seemed too hard every 1–2 months as models advance, while keeping human checkpoints on architecture and product judgment.

| Condition | Preferred execution venue |
| --- | --- |
| Self-contained long job with authorized remote access and reproducible checks | Persistent remote Project or asynchronous cloud task |
| Independent parallel edits or multi-candidate exploration | Isolated worktrees or parallel subagents ([03 Fresh contexts](03-workflows-and-verification.md#fresh-contexts)) |
| Local-only repo, hardware, private network or restricted data | Authorized local workspace (never force cloud execution) |
| Costly uncommitted state or live local process | Existing session/checkout |
| Independent side question during an active run | Side query (`/btw`) or forked session (`/branch` / `--fork-session`) ([Mar 30](https://x.com/bcherny/status/2038454351849787485)) |

Use parallelism selectively: adding agents often improves wall-clock latency more than answer quality (Lex #507 `00:58:47–01:01:33`).

## 4. Portable workflow aliases | 호스트 공용 별칭

These names map to portable procedures on Claude Code, Codex and Antigravity even when a native slash command is absent:

| Alias | Scope | Portable operation | Canonical procedure & source |
| --- | --- | --- | --- |
| `/simplify` | Current change | Parallel cleanup for complexity, duplication, waste and contract compliance before PR | [01 Review](01-default-review-mode.md) · [Feb 28](https://x.com/bcherny/status/2027534986178662573) |
| `/batch` | Repo-wide migration | Interactive plan -> isolated worktrees per unit -> per-unit verification before PR | [03 Workflows](03-workflows-and-verification.md) · [Feb 28](https://x.com/bcherny/status/2027534987462119828) |
| `/checkup` | Harness hygiene | Audit unused skills/MCPs/plugins, duplicated prose, slow hooks, `/usage` cost and recurring read-only denials (confirm before applying) | [01 no-prose](01-default-review-mode.md) · [May 21](https://x.com/bcherny/status/2057476878110261587) · [Jul 8](https://x.com/bcherny/status/2074997570317779038) |
| `verify.md` | App E2E check | When an agent takes testing shortcuts, raise effort, discover the real full E2E path without shortcuts, and save it concisely as a reusable verification skill; pair with edge-case exploration | [03 Create a verification skill](03-workflows-and-verification.md#create-a-verification-skill--실제-제품-경로) · [Dec 23](https://x.com/bcherny/status/2135848839303327922) · [Dec 23](https://x.com/bcherny/status/2135853371508814317) |

## 5. Scheduled maintenance, operational tools and comprehension

**Scheduled upkeep portfolio (Routines / `/loop`).** Promote recurring maintenance through [03 Loops you can trust](03-workflows-and-verification.md#loops-you-can-trust--검증자동화-승격-프로토콜) with explicit owner, scope, verification path and stop condition ([Mar 30](https://x.com/bcherny/status/2038454341884154269), [Dec 23 #5](https://x.com/bcherny/status/2135821792099041602)):
- Flaky-test root-cause repair from CI history (weekly)
- Dead-code and retired-experiment/flag cleanup
- Scheduled fuzzing and crash-to-regression capture ([Sep 11](https://x.com/bcherny/status/2098217573276131577))
- End-to-end performance optimization (e.g., p90 CI time or interactive latency) evaluated with [01 Benchmark checklist](01-default-review-mode.md#5-empirical-proof-and-7-question-benchmark-checklist) ([Dec 23 #10](https://x.com/bcherny/status/2135821801209184764); Lex #507 `02:16:32–02:17:37`: profile full cross-language/FFI path rather than assuming one language is faster)
- Documentation and verification-skill drift upkeep

**Operational context & CLI/MCP offload.** When an agent makes a poor decision, identify what operational fact it lacked (CI logs, error tracking, metrics, issues, product docs) and give it minimal authorized CLI/MCP access ([Dec 23 #7](https://x.com/bcherny/status/2135821795576156378)). Bundle tool usage guidance with the MCP server itself when possible ([Nov 24](https://x.com/bcherny/status/2125292098165612585)).

**Explanatory artifacts for deep understanding.** On unfamiliar codebases or complex designs, generate interactive diagrams, walkthroughs or short videos covering tradeoffs, ownership and failure modes, verify claims against real traces, and attach them to technical design reviews ([Jan 31](https://x.com/bcherny/status/2017742759218794768), [Dec 23 #11](https://x.com/bcherny/status/2135821803000156538)).

## 6. Provenance & confidence ledger | 출처 및 신뢰도 구분

- **Primary X corpus (`corpus/bcherny/tweets.jsonl`, 204 records, Dec 2025–Dec 2026 UTC):** Four landmark threads ([2026-01-02](https://x.com/bcherny/status/2007179832300581177), [2026-01-31](https://x.com/bcherny/status/2017742741636321619), [2026-03-30](https://x.com/bcherny/status/2038454336355999749), [2026-12-23](https://x.com/bcherny/status/2135821781680509089)) plus standalone posts linked above. Auto-synced feed: [07 `@bcherny` latest tips](07-bcherny-latest-tips.md).
- **Primary podcast transcripts:**
  - [Lex Fridman Podcast #507](https://lexfridman.com/boris-cherny-katelyn-lesse-transcript) (Dec 20, 2026 — full 188 Boris turns; Boris's claims separated from Katelyn Lesse's; speculative future predictions excluded from active rules).
  - [YC Lightcone: Inside Claude Code](https://www.youtube.com/watch?v=PQU9o_5rHC4) · [Sequoia AI Ascent](https://www.youtube.com/watch?v=SlGRN8jh2RI) · [Bloomberg Odd Lots](https://www.youtube.com/watch?v=7C_IHWkHKmU).
- **Secondary summaries (not verbatim quotes; used only as corroborating context):**
  - [YC Startup School: We Cut 80% of Claude Code's Prompt](https://www.youtube.com/watch?v=qyPCVqFUyDo) (July 2026) · [Lenny's Podcast](https://www.lennysnewsletter.com/p/head-of-claude-code-what-happens) (Feb 2026) · [The Pragmatic Engineer](https://newsletter.pragmaticengineer.com/p/building-claude-code-with-boris-cherny) (Mar 2026).
