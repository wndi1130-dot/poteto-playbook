<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/brand/hero-dark.svg">
  <img src=".github/brand/hero-light.svg" alt="poteto-playbook. Turn repeated mistakes into checks that hold. Four stacked layers labeled prose, tests, types and structure grow from sparse dots into a solid bar, and an amber dot that slips through the gaps above comes to rest on the solid structure bar." width="100%">
</picture>

# poteto-playbook

[![CI](https://github.com/wndi1130-dot/poteto-playbook/actions/workflows/ci.yml/badge.svg)](https://github.com/wndi1130-dot/poteto-playbook/actions/workflows/ci.yml)

Coding agents keep making the same mistake, and adding one more line to a rules file doesn't reliably stop them. I built this skill suite for Claude Code, Codex and Antigravity to review a change the way Lauren Tan ([@poteto](https://x.com/poteto)) and Boris Cherny ([@bcherny](https://x.com/bcherny)) describe in their public posts and talks. You find the failure, then move the fix down into code structure, a type or a test so it can't come back. A small Rust CLI, `poteto-sync`, keeps the suite's copy of their public posts up to date.

This is an independent project. It summarizes their public material in its own words with dated links. It is not affiliated with or endorsed by Lauren Tan or Boris Cherny.

[What is included](docs/contents.md) · [Keeping feeds fresh](docs/sync.md) · [Sources and dates](skills/poteto-playbook/references/04-supersession-and-sources.md) · [Third-party notices](THIRD_PARTY_NOTICES.md) · [한국어](README.ko.md)

## What you get

| Part | What it is |
| --- | --- |
| `poteto-playbook` skill | Default review mode, inverted-pyramid placement check, prompts and lexicon, verification loops, Boris Cherny's current workflow |
| `lauren-review` skill | Audits repository history for recurring mistake classes and tests new checks against real past bad commits |
| `poteto-sync` CLI | Rust, `#![forbid(unsafe_code)]`, commands `sync`, `hydrate`, `import`, `digest`, `status` |
| Corpus | 471 `@poteto` records and 204 `@bcherny` records, through Dec 25, 2026 UTC |
| Tests | 14 Rust tests (10 sync, 4 import) passed in the Dec 26, 2026 CI run, with `rustfmt` and Clippy `-D warnings` |

Record counts come from `corpus/sync_state.json` and `corpus/bcherny/sync_state.json`. The full snapshot table is in [docs/contents.md](docs/contents.md).

## Getting started

Building `poteto-sync` takes a stable Rust toolchain. The skills are plain Markdown, so they work without it.

```bash
git clone https://github.com/wndi1130-dot/poteto-playbook.git
cd poteto-playbook/tools/poteto-sync
cargo test
cargo build --release
```

Copy `skills/poteto-playbook` and `skills/lauren-review` into your host's skill folder:

- Claude Code: `~/.claude/skills/`
- Codex: `~/.codex/skills/`
- Antigravity: `~/.gemini/config/skills/`

Put `poteto-sync` on your `PATH`. If the skills live outside this checkout, set `POTETO_PLAYBOOK_DIR` to the suite root. Then ask your agent to review a change with `poteto-playbook`, or to run `lauren-review` when it keeps repeating the same mistake.

From the repository root, check the local corpus without touching the network:

```bash
poteto-sync status --corpus ./corpus
```

Syncing both feeds, the Windows weekly task and the GitHub Actions schedule are covered in [docs/sync.md](docs/sync.md).

## How a review places a fix

```mermaid
flowchart TD
  F[Failure found in review] --> S{Can code structure remove the wrong path?}
  S -- no --> T{Can a type, invariant or lint reject it?}
  T -- no --> B{Can a behavior test catch it?}
  B -- no --> P[Smallest scoped prose rule]
  P --> H[Human review for the remaining tradeoff]
```

The review walks down this ladder and writes down why each higher layer couldn't hold the fix. The full checklist is in [01-default-review-mode.md](skills/poteto-playbook/references/01-default-review-mode.md).

## Limits

- The corpus covers public posts, articles and podcast transcripts only. It's a snapshot, so a newer post can change a rule. The source ledger records which earlier advice each later post replaced.
- `poteto-sync` reads public, unauthenticated endpoints that rate-limit. The last recorded run for both handles ended `rate_limited` and kept the cached corpus.
- The weekly scheduled task and the skill-folder propagation are Windows PowerShell scripts. On other systems, run the `sync` commands yourself.
- Summaries are this project's reading of the authors' public work. Check the linked original before quoting it as theirs.

## Learn more

- [docs/contents.md](docs/contents.md): every skill reference file, the full snapshot table, and where each idea comes from
- [docs/sync.md](docs/sync.md): CLI commands, sync options, scheduling and data sources
- [04-supersession-and-sources.md](skills/poteto-playbook/references/04-supersession-and-sources.md): dated `@poteto` sources and resolved conflicts
- [06-boris-cherny-workflow.md](skills/poteto-playbook/references/06-boris-cherny-workflow.md): Boris Cherny's retired and current habits, with sources

## Attribution and license

- Repository code and adapted skill suite: MIT License ([LICENSE](LICENSE)), copyright (c) 2026 wndi1130-dot.
- Upstream concepts adapted from Lauren Tan's MIT-licensed [`cursor/plugins/pstack`](https://github.com/cursor/plugins/tree/main/pstack), public `@poteto` posts/articles, and Boris Cherny's public `@bcherny` posts and podcast interviews. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), [04-supersession-and-sources.md](skills/poteto-playbook/references/04-supersession-and-sources.md), and [06-boris-cherny-workflow.md](skills/poteto-playbook/references/06-boris-cherny-workflow.md).

<sub>Made by [Gwijebi](https://wndi1130-dot.github.io/).</sub>
