<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/brand/hero-dark.svg">
  <img src=".github/brand/hero-light.svg" alt="poteto-playbook. 되풀이되는 실수를 버티는 검사로 바꿈. 산문, 시험, 타입, 구조라고 적힌 네 층이 위에서 아래로 갈수록 성긴 점에서 꽉 찬 막대가 되고, 위쪽 틈을 빠져나온 호박색 점이 맨 아래 꽉 찬 구조 막대에 멈춰 있음." width="100%">
</picture>

# poteto-playbook

[![CI](https://github.com/wndi1130-dot/poteto-playbook/actions/workflows/ci.yml/badge.svg)](https://github.com/wndi1130-dot/poteto-playbook/actions/workflows/ci.yml)

코딩 에이전트는 같은 실수를 자꾸 되풀이하는데, 규칙 파일에 한 줄 더 적는다고 잘 멈추지 않음. 그래서 로렌 탄([@poteto](https://x.com/poteto))과 보리스 체르니([@bcherny](https://x.com/bcherny))가 공개 글과 대담에서 말한 검수 방식을 Claude Code, Codex, Antigravity에서 쓰는 스킬로 묶었음. 실패를 찾으면 고침을 코드 구조나 타입, 시험 쪽으로 내려 보내서 다시 못 생기게 막는 방식임. 두 사람의 공개 글은 작은 Rust 명령줄 도구 `poteto-sync`가 최신으로 받아 둠.

로렌 탄이나 보리스 체르니와 관계없이 따로 만든 저장소임. 두 사람의 공개 자료를 내 말로 줄이고 날짜 붙은 원문 링크를 달았음. 두 사람이 만들거나 보증한 것도 아님.

[들어 있는 것](docs/contents.md) · [피드 새로 받기](docs/sync.md) · [출처와 날짜](skills/poteto-playbook/references/04-supersession-and-sources.md) · [제3자 고지](THIRD_PARTY_NOTICES.md) · [English](README.md)

## 들어 있는 것

| 구성 | 하는 일 |
| --- | --- |
| `poteto-playbook` 스킬 | 기본 검수 방식, 고침을 어느 층에 둘지 고르는 역피라미드 점검, 프롬프트와 용어집, 검증 루프, 보리스 체르니의 지금 작업 방식 |
| `lauren-review` 스킬 | 저장소 기록에서 되풀이되는 실수 종류를 찾고, 새 검사가 실제로 있었던 나쁜 커밋을 잡는지 확인함 |
| `poteto-sync` 명령줄 도구 | Rust로 짰고 `#![forbid(unsafe_code)]`를 걸었음. 명령은 `sync`, `hydrate`, `import`, `digest`, `status` |
| 글 모음 | 2026년 12월 25일(UTC)까지 `@poteto` 471건, `@bcherny` 204건 |
| 시험 | 2026년 12월 26일 CI에서 Rust 시험 14개(sync 10개, import 4개)가 `rustfmt`, Clippy `-D warnings`와 함께 통과했음 |

글 수는 `corpus/sync_state.json`과 `corpus/bcherny/sync_state.json`에서 셌음. 전체 표는 [docs/contents.md](docs/contents.md)에 있음.

## 시작하기

`poteto-sync`를 빌드하려면 안정판 Rust 툴체인이 있어야 함. 스킬은 그냥 Markdown이라 Rust 없이도 씀.

```bash
git clone https://github.com/wndi1130-dot/poteto-playbook.git
cd poteto-playbook/tools/poteto-sync
cargo test
cargo build --release
```

`skills/poteto-playbook`과 `skills/lauren-review`를 쓰는 도구의 스킬 폴더에 복사하면 됨.

- Claude Code: `~/.claude/skills/`
- Codex: `~/.codex/skills/`
- Antigravity: `~/.gemini/config/skills/`

`poteto-sync`는 `PATH`에 넣어 둠. 스킬을 이 저장소 밖에 두었으면 `POTETO_PLAYBOOK_DIR`에 스킬 묶음의 맨 위 폴더를 적어 줌. 그다음 에이전트에게 `poteto-playbook`으로 변경을 검수해 달라고 하거나, 같은 실수를 자꾸 하면 `lauren-review`를 돌려 달라고 하면 됨.

저장소 맨 위 폴더에서 아래 명령을 치면 네트워크를 안 쓰고 받아 둔 글 모음만 확인함.

```bash
poteto-sync status --corpus ./corpus
```

두 피드를 받는 법, Windows 주간 작업, GitHub Actions 일정은 [docs/sync.md](docs/sync.md)에 적어 두었음.

## 검수가 고침을 놓는 자리

```mermaid
flowchart TD
  F[검수에서 찾은 실패] --> S{코드 구조로 틀린 길을 없앨 수 있나?}
  S -- 아니오 --> T{타입, 불변 조건, 린트로 막을 수 있나?}
  T -- 아니오 --> B{동작 시험으로 잡을 수 있나?}
  B -- 아니오 --> P[범위를 좁힌 가장 짧은 글 규칙]
  P --> H[남은 득실은 사람이 검토]
```

검수는 이 사다리를 위에서부터 내려가면서, 윗단에서 왜 못 막았는지를 하나씩 적어 둠. 전체 점검표는 [01-default-review-mode.md](skills/poteto-playbook/references/01-default-review-mode.md)에 있음.

## 못 하는 것

- 글 모음에는 공개 게시물, 글, 팟캐스트 녹취만 들어 있음. 받아 둔 시점의 사본이라 나중 글이 규칙을 바꿀 수 있음. 어느 글이 앞선 조언을 대신했는지는 출처 장부에 적혀 있음.
- `poteto-sync`는 로그인 없이 여는 공개 주소를 읽는데, 그쪽에 요청 횟수 제한이 걸려 있음. 마지막으로 기록된 실행은 두 계정 모두 `rate_limited`로 끝났고, 받아 둔 글 모음은 그대로 두었음.
- 주간 예약 작업과 스킬 폴더로 퍼뜨리는 스크립트는 Windows PowerShell용임. 다른 OS에서는 `sync` 명령을 직접 돌려야 함.
- 요약은 이 저장소가 두 사람의 공개 자료를 읽은 대로 적은 것임. 그 사람 말로 인용하려면 링크된 원문부터 확인해야 함.

## 더 보기

- [docs/contents.md](docs/contents.md): 스킬 참고 파일 전부, 전체 표, 생각마다 어디서 왔는지
- [docs/sync.md](docs/sync.md): 명령, sync 옵션, 예약 실행, 데이터 출처
- [04-supersession-and-sources.md](skills/poteto-playbook/references/04-supersession-and-sources.md): 날짜 붙은 `@poteto` 출처와 앞뒤가 엇갈린 조언을 정리한 기록
- [06-boris-cherny-workflow.md](skills/poteto-playbook/references/06-boris-cherny-workflow.md): 보리스 체르니가 그만둔 습관과 지금 습관, 출처 포함

`docs/` 문서는 영어로만 있음.

## 출처와 라이선스

- 저장소 코드와 고쳐 묶은 스킬: MIT 라이선스([LICENSE](LICENSE)), copyright (c) 2026 wndi1130-dot.
- 바탕이 된 생각은 로렌 탄의 MIT 라이선스 [`cursor/plugins/pstack`](https://github.com/cursor/plugins/tree/main/pstack), 공개된 `@poteto` 게시물과 글, 보리스 체르니의 공개 `@bcherny` 게시물과 팟캐스트 대담에서 가져와 고쳐 썼음. 자세한 것은 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), [04-supersession-and-sources.md](skills/poteto-playbook/references/04-supersession-and-sources.md), [06-boris-cherny-workflow.md](skills/poteto-playbook/references/06-boris-cherny-workflow.md)에 있음.

<sub>[귀제비](https://wndi1130-dot.github.io/)가 만들었음</sub>
