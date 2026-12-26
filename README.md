# poteto-playbook (Lauren Tan × Boris Cherny)

**poteto-playbook** is a three-host agent engineering skill suite (**Claude Code**, **Codex**, and **Antigravity**) and zero-unsafe Rust multi-handle auto-sync CLI (`poteto-sync`) combining:

- **Lauren Tan (`@poteto`)** — verification-first review, inverted-pyramid prevention, `no-prose` blinded ablation, formal verification upkeep, and MIT-licensed [`pstack`](https://github.com/cursor/plugins/tree/main/pstack) principles.
- **Boris Cherny (`@bcherny`, creator of Claude Code)** — whole-job outcome delegation, model-upgrade harness/prompt ablation, capability-calibrated execution venues (Projects/cloud vs isolated worktrees), scheduled upkeep Routines, operational tool offload, and explanatory artifacts, grounded in his 2025–2026 X corpus and primary podcast transcripts (Lex Fridman #507, YC Lightcone, Sequoia AI Ascent, Bloomberg Odd Lots).

## Verified Corpus & Tooling Snapshot (2026-12-26)

| Metric | Verified Value | Notes |
| --- | ---: | --- |
| `@poteto` records (`corpus/tweets.jsonl`) | `471` | 407 hydrated (incl. 8 full X Articles) + 64 search captures through Dec 25 UTC |
| `@bcherny` records (`corpus/bcherny/tweets.jsonl`) | `204` | 86 hydrated + 118 search captures through Dec 25 UTC, covering all 4 landmark threads (50 numbered tips) |
| Primary Boris Cherny podcast transcripts | `4` | Lex Fridman #507 (188 Boris turns), YC Lightcone, Sequoia AI Ascent, Bloomberg Odd Lots (+ 3 labeled secondary summaries) |
| Chronological conflicts resolved | `17` | 9 Lauren Tan resolutions (`04`) + 8 retired/calibrated Boris Cherny habits (`06`) governed by scoped precedence |
| Rust CLI (`poteto-sync`) | `14 / 14` tests | Multi-handle (`--handle poteto|bcherny`), offline tests, `rustfmt`, Clippy `-D warnings` |

## What Is Included

- **`skills/poteto-playbook/SKILL.md`** (~93 lines) — Lean unified entry point for both `@poteto` and `@bcherny`:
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

## Quick Start

### 1. Build `poteto-sync`
```bash
cd tools/poteto-sync
cargo test
cargo build --release
```
Put `poteto-sync` on your `PATH`. For detached skills, set `POTETO_PLAYBOOK_DIR` to the suite root.

### 2. Run a Sync or Weekly Refresh
```bash
poteto-sync sync --handle poteto --corpus ./corpus \
  --latest-md ./skills/poteto-playbook/references/05-latest-tips.md --ttl-hours 6 --json
poteto-sync sync --handle bcherny --corpus ./corpus/bcherny \
  --latest-md ./skills/poteto-playbook/references/07-bcherny-latest-tips.md --ttl-hours 6 --json
```

On Windows, run or schedule the unified weekly refresh (syncs both `@poteto` and `@bcherny` and propagates both feeds to installed Claude Code, Codex, and Antigravity skill folders):
```powershell
./scripts/sync-weekly.ps1
./scripts/install-weekly-sync-task.ps1
```
GitHub Actions (`.github/workflows/sync-poteto.yml`) also refreshes both `@poteto` and `@bcherny` weekly every Sunday at `03:00 UTC` (or on demand via `workflow_dispatch`).

### 3. Install Skills into Claude Code, Codex, and Antigravity
Copy `skills/poteto-playbook` and `skills/lauren-review` into:
- **Claude Code**: `~/.claude/skills/`
- **Codex**: `~/.codex/skills/`
- **Antigravity**: `~/.gemini/config/skills/`

## Attribution & License

- Repository code and adapted skill suite: **MIT License** ([LICENSE](LICENSE)).
- Upstream concepts adapted from Lauren Tan's MIT-licensed [`cursor/plugins/pstack`](https://github.com/cursor/plugins/tree/main/pstack), public `@poteto` posts/articles, and Boris Cherny's public `@bcherny` posts and podcast interviews — see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), [04-supersession-and-sources.md](skills/poteto-playbook/references/04-supersession-and-sources.md), and [06-boris-cherny-workflow.md](skills/poteto-playbook/references/06-boris-cherny-workflow.md).
