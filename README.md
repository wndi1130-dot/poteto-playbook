# poteto-playbook

**poteto-playbook** is a three-host agent engineering skill suite (**Claude Code**, **Codex**, and **Antigravity**) and zero-unsafe Rust auto-sync CLI (`poteto-sync`) built from Lauren Tan's (`@poteto`) public engineering work, X Articles, replies, and MIT-licensed [`pstack`](https://github.com/cursor/plugins/tree/main/pstack) principles.

It turns recurring agent mistakes into code, types, lints and behavior tests. Each invocation checks for new posts within host permissions. Discovery can lag, so inspect the reported status and coverage date.

## Verified Corpus & Tooling Snapshot (2026-12-20)

| Metric | Verified Value | Notes |
| --- | ---: | --- |
| Public records in `corpus/tweets.jsonl` | `446` | 385 hydrated records and 61 external search captures through Dec 19 UTC, including reposts |
| Full X Articles archived | `8` | Jan–Nov 2026 (`corpus/articles/*.md`) |
| Distinct X status IDs in the skills and feed | `69 / 69` | All matched local records, including 48 IDs in the source ledger |
| Chronological conflicts resolved | `9` | Newer UTC stance supersedes older advice (`04-supersession-and-sources.md`) |
| Rust CLI (`poteto-sync`) | `11 / 11` tests | Offline tests, formatting and Clippy with warnings denied |

## What Is Included

- **`skills/poteto-playbook/SKILL.md`** — Default Lauren Tan review & workflow entry point:
  - **Step 0 Auto-Sync**: runs `poteto-sync sync --ttl-hours 6 --json` on every invocation (cached fast-path within 6h, non-blocking offline degradation).
  - **Recency-Wins Rule**: compares UTC publication dates so newer `@poteto` practices automatically override older conflicting guidance.
  - **Default Review Mode (`references/01-default-review-mode.md`)**: Inverted Pyramid placement, implicit invariants & counterexamples, bug-to-property-test, `no-comments`, `no-prose` blinded ablation, 7-question benchmark checklist, and cross-vendor independent review.
  - **Prompts & Lexicon (`references/02-prompts-and-lexicon.md`)**: delusional prompts, `empirical(ly)` proof framing, prose-to-code audit prompt, rageprompting/arena exploration, 15 precision engineering terms, and `unslop` editing rules.
  - **Workflows & Verification (`references/03-workflows-and-verification.md`)**: 3-minute egg loop design, project verification skills (`verify-<app>`), TLA+/Kani/Lean formal checks, `architect`, `correct`, automation checklist, and fresh subagent contexts.
  - **Supersession & Sources (`references/04-supersession-and-sources.md`)**: dated conflict resolutions, deduplication matrix, and full source ledger.
  - **Auto-Synced Feed (`references/05-latest-tips.md`)**: updated by `poteto-sync` without editing core skill files.
- **`skills/lauren-review/SKILL.md`** — Portable repository-history audit skill (`scripts/mine.py` + pure `git log` fallback) to mine recurring mistake classes from commits, review comments, and transcripts and verify new checks against real historical bad commits.
- **`tools/poteto-sync/`** — Zero-unsafe Rust CLI (`sync`, `import`, `hydrate`, `digest`, `status`) with atomic writes, ownership-token file locking, response size caps, strict ID/author validation, and self-healing self-link hydration.

## Quick Start

### 1. Build `poteto-sync`
```bash
cd tools/poteto-sync
cargo test
cargo build --release
```
Put `poteto-sync` on your `PATH`. Run the following commands from the checkout root. For detached skills, set `POTETO_PLAYBOOK_DIR` to the suite root.

### 2. Run a Sync or Status Check
```bash
poteto-sync sync \
  --corpus ./corpus \
  --latest-md ./skills/poteto-playbook/references/05-latest-tips.md \
  --ttl-hours 6 \
  --stale-hours 48 \
  --json
poteto-sync status --corpus ./corpus --json
```

With zero additions and a newest post older than the threshold, `sync` reports `stale_suspected` in JSON. Read `message` or the saved `last_error`. The warning preserves the previous successful sync time and disables the fresh-cache shortcut. A quiet account can also trigger it.

With permission, search X for the missing interval and save UTF-8 JSON Lines with a profile status `url`, RFC 3339 `timestamp`, `text` and optional `metrics` (e.g. `likeCount`). Import locally.

```bash
poteto-sync import --jsonl posts.jsonl --corpus ./corpus \
  --latest-md ./skills/poteto-playbook/references/05-latest-tips.md --json
```

Inspect `rejected` for line numbers and reasons even on exit 0. The first valid record per ID wins. Existing records stay intact. New records carry `captured_via=external_jsonl` and may be truncated. An `imported` state leaves the network sync timestamps unchanged. Attribute `RT @` text to the named writer.

### 3. Install Skills into Claude Code, Codex, and Antigravity
Copy `skills/poteto-playbook` and `skills/lauren-review` into your host skill folders:
- **Claude Code**: `~/.claude/skills/`
- **Codex**: `~/.codex/skills/`
- **Antigravity**: `~/.gemini/config/skills/`

To enable a daily local sync task on Windows, run:
```powershell
./scripts/install-local-sync-task.ps1
```
GitHub Actions (`.github/workflows/sync-poteto.yml`) also refreshes `corpus/` and `references/05-latest-tips.md` daily at `03:00 UTC`.

## Attribution & License

- Repository code and adapted skill suite: **MIT License** ([LICENSE](LICENSE)).
- Upstream concepts and principle steering structure adapted from Lauren Tan's MIT-licensed [`cursor/plugins/pstack`](https://github.com/cursor/plugins/tree/main/pstack) and public `@poteto` posts/articles — see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [04-supersession-and-sources.md](skills/poteto-playbook/references/04-supersession-and-sources.md).
