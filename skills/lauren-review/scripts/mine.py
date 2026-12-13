"""lauren-review 근거 수집기. 로컬에서만 돈다(네트워크 없음, 쓰기는 --out 파일 하나).

  python -I mine.py commits     --repo <저장소> [--since 90.days] --out commits.json
  python -I mine.py transcripts --project <저장소 절대경로> [--project <조율 폴더>] [--days 30] [--all] --out corrections.json

commits: 고침·되돌림 커밋 수, 고침이 반복된 파일 상위, 커밋 직후 다시 고친 쌍(같은 파일, 24시간 안).
transcripts: ~/.claude/projects/<slug>*/ 의 대화록에서 사용자가 직접 친 문장만 뽑고, 교정 표지가 든 문장을 표시한다.
"""
import argparse, collections, datetime as dt, json, os, re, subprocess, sys
from pathlib import Path

FIX = re.compile(r"\b(fix|fixes|fixed|hotfix|bug|regress|broken|wrong|typo)\b|고침|수정|버그|오류|되돌", re.I)
REVERT = re.compile(r"\brevert\b|되돌림|원복|롤백", re.I)
CORRECTION = re.compile(
    r"아니[야요,. ]|그게 아니|그거 말고|왜 .*(했|안)|다시 (해|하|만들)|하지 ?마|하지 말|말했잖|틀렸|잘못|이상해|안 ?돼|안돼|"
    r"엉뚱|빼[줘라]|되돌려|원래대로|not what|don't|stop |wrong|revert|undo", re.I)
SKIP = ("<cross-session-message", "<command-", "<local-command", "<task-notification", "<side-sessions-event",
        "<ci-monitor-event", "[Request interrupted", "Caveat:")


def git(repo, *args):
    r = subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode != 0:
        sys.exit(f"git 실패: {r.stderr.strip()}")
    return r.stdout


def commits(a):
    raw = git(a.repo, "log", f"--since={a.since}", "--no-merges", "--name-only", "--format=\x1e%H\x1f%ct\x1f%s")
    rows = []
    for block in raw.split("\x1e")[1:]:
        head, *files = block.strip("\n").split("\n")
        h, ts, subj = head.split("\x1f", 2)
        rows.append({"hash": h[:10], "ts": int(ts), "subject": subj, "files": [f for f in files if f]})
    fixes = [r for r in rows if FIX.search(r["subject"])]
    reverts = [r for r in rows if REVERT.search(r["subject"])]
    fix_files = collections.Counter(f for r in fixes for f in r["files"])
    # 같은 파일을 건드린 커밋 뒤 24시간 안에 고침 커밋이 또 온 쌍 = 에이전트가 한 번에 못 맞힌 자리 후보
    last_touch, refix = {}, collections.Counter()
    for r in sorted(rows, key=lambda r: r["ts"]):
        is_fix = r in fixes
        for f in r["files"]:
            prev = last_touch.get(f)
            if is_fix and prev is not None and r["ts"] - prev <= 86400:
                refix[f] += 1
            last_touch[f] = r["ts"]
    return {
        "repo": a.repo, "since": a.since, "commits": len(rows), "fix_commits": len(fixes), "revert_commits": len(reverts),
        "top_fix_files": fix_files.most_common(25), "top_refix_within_24h": refix.most_common(25),
        "revert_subjects": [f'{r["hash"]} {r["subject"]}' for r in reverts[:40]],
        "fix_subjects_sample": [f'{r["hash"]} {r["subject"]}' for r in fixes[:80]],
    }


def slug(path):
    return re.sub(r"[^A-Za-z0-9]", "-", str(Path(path).resolve()))


def user_text(o):
    if o.get("type") != "user" or o.get("isMeta"):
        return None
    c = o.get("message", {}).get("content")
    if isinstance(c, list):
        c = "\n".join(p.get("text", "") for p in c if isinstance(p, dict) and p.get("type") == "text")
    if not isinstance(c, str) or not c.strip() or c.lstrip().startswith(SKIP):
        return None
    return c.strip()


def session_cwd(f):
    with f.open(encoding="utf-8", errors="replace") as fh:
        for i, line in enumerate(fh):
            if i > 40:
                break
            try:
                cwd = json.loads(line).get("cwd")
            except ValueError:
                continue
            if cwd:
                return cwd
    return None


def transcripts(a):
    # 폴더 이름(slug)은 한글 경로를 '-' 로 뭉개므로, 대화록 안의 cwd 로 고른다. 워크트리(<저장소>\.claude\worktrees\…)도 포함된다.
    root = Path.home() / ".claude" / "projects"
    wanted = [os.path.normcase(str(Path(p).resolve())) for p in a.project]
    cutoff = dt.datetime.now().timestamp() - a.days * 86400
    sessions = msgs = 0
    hits, everything = [], []
    for f in root.glob("*/*.jsonl"):
        if f.stat().st_mtime < cutoff:
            continue
        cwd = session_cwd(f)
        if not cwd or not any(os.path.normcase(cwd).startswith(w) for w in wanted):
            continue
        sessions += 1
        for line in f.open(encoding="utf-8", errors="replace"):
            try:
                o = json.loads(line)
            except ValueError:
                continue
            t = user_text(o)
            if t is None:
                continue
            msgs += 1
            row = {"session": f.stem[:8], "ts": o.get("timestamp", ""), "text": t[:400]}
            if a.all and len(t) <= 1500:
                everything.append(row)
            if len(t) <= 600 and CORRECTION.search(t):
                hits.append(row)
    res = {"project": a.project, "days": a.days, "sessions": sessions,
           "user_messages": msgs, "correction_messages": len(hits), "corrections": hits}
    if a.all:
        res["all_messages"] = everything
    return res


def main():
    sys.stdout.reconfigure(encoding="utf-8")  # 한국어 Windows 콘솔(cp949)에서 요약 줄이 깨져 멈추지 않게
    p = argparse.ArgumentParser()
    sub = p.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("commits"); c.add_argument("--repo", required=True); c.add_argument("--since", default="90.days")
    t = sub.add_parser("transcripts"); t.add_argument("--project", required=True, action="append"); t.add_argument("--days", type=int, default=30)
    t.add_argument("--all", action="store_true", help="교정 후보 말고 사용자 문장 전부도 담는다(리드가 직접 읽을 때)")
    for x in (c, t):
        x.add_argument("--out", required=True)
    a = p.parse_args()
    res = commits(a) if a.cmd == "commits" else transcripts(a)
    Path(a.out).write_text(json.dumps(res, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps({k: v for k, v in res.items() if not isinstance(v, list)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
