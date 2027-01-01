# Keeping the feeds fresh

`poteto-sync` pulls public posts for one X handle into a local corpus and rewrites the matching "latest tips" page. Back to the [README](../README.md).

## Commands

| Command | What it does |
| --- | --- |
| `sync` | Checks the public feed (respecting the TTL cache) and hydrates newly published posts and articles |
| `hydrate` | Fetches full posts, replies, threads and X Articles from an ID or URL list file (`--ids-file`) |
| `import` | Merges an external X search export offline (`--jsonl`), reporting rejected lines and duplicates |
| `digest` | Writes a Markdown digest (`--out`) and latest-tips summary from the local corpus |
| `status` | Shows sync state and corpus counts without network access |

Every command except `status` takes `--handle` (default `poteto`). Useful `sync` options and their defaults: `--ttl-hours 6`, `--stale-hours 48`, `--max-new 30`, `--delay-ms 300`, `--force`, `--json`.

## Sync both handles by hand

```bash
poteto-sync sync --handle poteto --corpus ./corpus \
  --latest-md ./skills/poteto-playbook/references/05-latest-tips.md --ttl-hours 6 --json
poteto-sync sync --handle bcherny --corpus ./corpus/bcherny \
  --latest-md ./skills/poteto-playbook/references/07-bcherny-latest-tips.md --ttl-hours 6 --json
```

For detached skills, set `POTETO_PLAYBOOK_DIR` to the suite root. Otherwise the skills look two directories above their own folder.

## Weekly refresh on Windows

`scripts/sync-weekly.ps1` syncs both `@poteto` and `@bcherny` and propagates both feeds to installed Claude Code, Codex, and Antigravity skill folders (`%USERPROFILE%\.claude\skills`, `%USERPROFILE%\.codex\skills`, `%USERPROFILE%\.gemini\config\skills`). `scripts/install-weekly-sync-task.ps1` registers it as a Task Scheduler job (`PotetoBorisWeeklySync`, Sundays 09:00 by default).

```powershell
./scripts/sync-weekly.ps1
./scripts/install-weekly-sync-task.ps1
```

`scripts/install-local-sync-task.ps1` is an older daily task (`PotetoPlaybookDailySync`) that syncs only the default `@poteto` feed.

## GitHub Actions

`.github/workflows/sync-poteto.yml` refreshes both `@poteto` and `@bcherny` weekly every Sunday at `03:00 UTC` (or on demand via `workflow_dispatch`) and commits the corpus and both tips pages when they change.

## Data sources

The CLI reads the public `api.fxtwitter.com` endpoints and the public Twitter syndication timeline. It sends no login, cookie or token. Those endpoints rate-limit; when that happens the sync records `rate_limited` in `sync_state.json` and leaves the corpus as it was.
