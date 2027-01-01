# What is in the suite

This page holds the detailed inventory that used to sit in the top-level README. Back to the [README](../README.md).

## Verified corpus and tooling snapshot (2026-12-26)

| Metric | Verified Value | Notes |
| --- | ---: | --- |
| `@poteto` records (`corpus/tweets.jsonl`) | `471` | 407 hydrated (incl. 8 full X Articles) + 64 search captures through Dec 25 UTC |
| `@bcherny` records (`corpus/bcherny/tweets.jsonl`) | `204` | 86 hydrated + 118 search captures through Dec 25 UTC, covering all 4 landmark threads (50 numbered tips) |
| Primary Boris Cherny podcast transcripts | `4` | Lex Fridman #507 (188 Boris turns), YC Lightcone, Sequoia AI Ascent, Bloomberg Odd Lots (+ 3 labeled secondary summaries) |
| Chronological conflicts resolved | `17` | 9 Lauren Tan resolutions (`04`) + 8 retired/calibrated Boris Cherny habits (`06`) governed by scoped precedence |
| Rust CLI (`poteto-sync`) | `14 / 14` tests | Multi-handle (`--handle poteto|bcherny`), offline tests, `rustfmt`, Clippy `-D warnings` |

## Skills and tools

- **`skills/poteto-playbook/SKILL.md`** (~75 lines) — Lean unified entry point for both `@poteto` and `@bcherny`:
  - **Step 0 Auto-Sync**: refreshes both `@poteto` (`05`) and `@bcherny` (`07`) feeds with 6h TTL and non-blocking offline degradation.
  - **Three Non-Negotiable Invariants & Scoped Precedence**: authority independent of capability, falsifiable evidence for autonomy, durable contracts vs disposable scaffolding, and safe cross-author precedence.
  - **`references/01-default-review-mode.md`**: Inverted Pyramid (`shift left`), implicit invariants, bug-to-property-test, `no-comments`, fast isolation + `no-prose` blinded ablation, 7-question benchmark checklist, cross-vendor second opinion, and 5-condition approval-automation gate.
  - **`references/02-prompts-and-lexicon.md`**: `/reframe`, `/sharpen`, delusional prompts, `empirical(ly)`, disposable prototyping & arena, precision lexicon, `unslop`, and the 24 core steering principles.
  - **`references/03-workflows-and-verification.md`**: Unified loop-promotion protocol, `verify-<app>` & post-release bug duty, verification & formal-verification upkeep, `architect`, `correct`, `/reflect`, `/swarm`, and `/show-me-your-work` decision trails.
  - **`references/04-supersession-and-sources.md`**: Sync/recovery guide, deduplication matrix, and dated source ledger.
  - **`references/05-latest-tips.md`** & **`references/07-bcherny-latest-tips.md`**: Auto-synced `@poteto` and `@bcherny` feeds.
  - **`references/06-boris-cherny-workflow.md`**: Retired early-2026 habits vs current rules, model-upgrade harness ablation (3 separated experiments), execution venue selection, portable `/simplify`·`/batch`·`/checkup`·`verify.md` aliases, weekly upkeep portfolio, operational CLI/MCP offload, and provenance ledger.
- **`skills/lauren-review/SKILL.md`** — Portable repository-history audit skill (`scripts/mine.py` + `git log` fallback) to mine recurring mistake classes and verify new checks against real historical bad commits.
- **`tools/poteto-sync/`** — Zero-unsafe Rust CLI (`sync`, `hydrate`, `import`, `digest`, `status`) with `--handle <screen_name>`, atomic writes, ownership-token locking, strict author/ID validation, and external-quote preservation.

## Where the ideas come from

- **Lauren Tan (`@poteto`)**: verification-first review, inverted-pyramid prevention, `no-prose` blinded ablation, formal verification upkeep, and MIT-licensed [`pstack`](https://github.com/cursor/plugins/tree/main/pstack) principles.
- **Boris Cherny (`@bcherny`, creator of Claude Code)**: whole-job outcome delegation, model-upgrade harness/prompt ablation, capability-calibrated execution venues (Projects/cloud vs isolated worktrees), scheduled upkeep Routines, operational tool offload, and explanatory artifacts, grounded in his 2025–2026 X corpus and primary podcast transcripts (Lex Fridman #507, YC Lightcone, Sequoia AI Ascent, Bloomberg Odd Lots).

Dated sources for each rule are in [04-supersession-and-sources.md](../skills/poteto-playbook/references/04-supersession-and-sources.md) and [06-boris-cherny-workflow.md](../skills/poteto-playbook/references/06-boris-cherny-workflow.md). License notices are in [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
