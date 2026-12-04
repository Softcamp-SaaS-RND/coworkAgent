# plan — 1z-24.agent-explorer

의도 · 결정 정본은 [intent](intent.md)(승인 2026-12-04, 결정 1 ~ 16). 이 문서는 구현자가 intent 없이 일할 수 있게 자족적으로 쓴다.
유형 = 추가개발(playbook: 닿는 곳 실측 · 바뀌면 안 되는 것도 gate).

## 목표

대화 세부정보 패널에 그 대화 에이전트의 작업 폴더 트리 '에이전트 폴더' 절을 두고, 파일을 고르면 웹UI 안 떠 있는 팝업에 텍스트 본문을 보인다.
보낸 대화 = 상대 PC 에이전트(새 피어 요청 2종), 받은 대화 = 내 에이전트(로컬). 상대 폴더는 그 에이전트 주인이 프로필 옵션 "폴더 보기 허용"(기본 끔)을 켠 경우만.

### 성공 기준(intent 사본)

- A1: 보낸 대화 — 상대가 허용한 에이전트의 작업 폴더 트리, 펼치면 그 단계 항목(폴더 먼저 · 이름순, 1,000개까지).
- A2: 받은 대화 — 내 에이전트 폴더 트리(옵션과 무관).
- A3: 허용 꺼짐 → 상대 PC 거절 · 화면은 정해진 안내만(경로 · 원인 없음).
- A4: 작업 폴더 밖(`..` · 절대 경로 · 드라이브 · UNC · 링크 경유) · 숨김 대상(`.git` · 비밀 의심 파일) 요청 거절.
- A5: 텍스트 파일 → 팝업 본문(1 MiB 이하 · 조각 전송), 바이너리 · 초과 · UTF-8 아님 = "미리 볼 수 없음", 조각 사이 변경 = "파일이 바뀌었습니다 — 다시 열기".
- A6: 팝업 여러 개 · ESC 맨 위만 · × · 끌어 옮기기.
- A7: 고정핀 팝업은 핀 없는 팝업보다 위 · 대화 / 화면 이동에도 남음, 핀 없는 팝업은 다른 대화 · 화면으로 가면 닫힘.
- A8: (개정 1) 확장자별 렌더링 — Markdown 뷰어 · HTML 격리 프레임 · 소스 하이라이트 · 렌더링 종류 원문 전환, 본문 복사 단추 · 저장 / 내려받기 단추 없음.
- A9: 이전 버전 상대 → 요청 없이 "상대 앱이 이 기능을 모르는 버전" 안내.
- A10: 기존 피어 요청 · 응답 직렬화 · 에이전트 실행 인자(D22) · 세부정보 기존 절 내용 그대로.

## 실측(plan 작성 시 — 기준 `3c9c6cb`)

| 닿는 곳 | 파일:줄 | 사실 |
|---|---|---|
| 피어 요청 · 응답 | `crates/net/src/proto.rs:50-275 · 280-330` | `Request` · `Response` enum, `MAX_FRAME` 64 KiB = JSON 본문 전체(`proto.rs:42 · 338 · 353`), `conv()` `proto.rs:404-420` · `ids_ok()` `proto.rs:453` |
| Pong 깃발 | `proto.rs:290-304` · `crates/net/src/node.rs:654-660 · 903-940` | `ctx` · `share` · `leave` · `clear` — `pong()` 이 **5-튜플을 자리로** 돌려주고 `knows_leave` 는 `(.., leave, _)` · `knows_clear` 는 `(.., clear)` 로 꺼낸다 — 깃발을 끝에 더하면 컴파일되면서 뜻이 밀린다 |
| 처리기로 넘기는 목록 | `node.rs:506-526`(`matches!` — 컴파일러가 강제하지 않음) · `node.rs:666-683`(`bad_request` — 강제) | 새 종류를 앞쪽 목록에 빠뜨리면 페어링 상대 요청이 `bad_request` 가 된다 |
| `node.rs` 크기 | `node.rs` 984줄 | `check_code_tidy.py` 1,000줄 상한 — 옮기지 않으면 넘친다 |
| 연결 한도 | `node.rs:28-30 · 141` | 전체 32 · IP 당 동시 4 — 조각을 차례로(동시 1) 받으면 닿지 않는다 |
| 처리기 | `crates/agent/src/chat/inbound.rs:28-60` | `handle()` — `req.conv()` 가 있으면 나간 대화 확인(`:31-43`), 처리 뒤 웹UI 변경 신호(`changed`, `:53`), `Request::Agents` 동기 답 선례(`:55 · 136-143`) |
| 동기 원격 요청 선례 | `crates/agent/src/chat/send.rs:50-65` | `remote_agents` — outbox 아님, 연결 1개 요청 · 응답 |
| 프레임 크기 맞춤 선례 | `crates/agent/src/chat/sharing.rs:300-304` | 직렬화 크기를 재서 `MAX_FRAME - 256` 아래로 |
| 에이전트 프로필 | `crates/core/src/agents.rs:44-45 · 60 · 84 · 122-190` | `parent_read` · `shell` · `skip_git` 등 열 · `COLS` · `set_*` |
| 스키마 | `crates/core/src/db.rs:5` | `SCHEMA_VERSION = 32` |
| 폴더 막기 | `crates/core/src/paths.rs:177-218` | `protected_roots` · `agent_folder_problem` · `folder_blocked`(데이터 루트를 품는 폴더) |
| 앱 API | `crates/app/src/chat_api/mod.rs:98-160` · `chat_api/agent.rs` | 대화 라우트(`/api/conversations/{id}/info` 등) · 에이전트 PATCH |
| 세부정보 | `crates/app/web/js/detail.js`(222줄) · `crates/app/web/index.html:528-545` | 절 `detail-sec` · '대화 정보' `#info_rows` · `renderInfo` 서명 비교(`unchanged`) |
| 떠 있는 상자 | `crates/app/web/js/core/float.js`(36줄) | 메뉴형 `openFloat` · `closeFloat` |
| ESC 처리기 | `crates/app/web/js/app.js:54`(전역) · `composer.js:108` · `conv.js:562` | 전역 처리기가 무엇을 닫는지 구현 때 순서를 맞춘다 |
| Markdown | `crates/app/web/js/logic/markdown.js` | 말풍선 렌더러 재사용 |
| 에이전트 설정 화면 | `crates/app/web/js/settings/agents.js`(317줄) · `js/logic/agent.js` | 옵션 블록(상위 한단계 · 셸) |
| 이전 버전 흉내 | `crates/agent/tests/common/mod.rs:139` | `old_peer(id, pong)` — Pong JSON 을 지정한 가짜 상대 |
| 버전 | `Cargo.toml` · `crates/*/Cargo.toml` | 1.4.8 |

바뀌면 안 되는 값(현재 동작 — A10): 기존 `Request` · `Response` 직렬화(`proto.rs` 단위 시험 `:460-487` 등 그대로 통과), `knows_context` · `knows_share` · `knows_leave` · `knows_clear` 가 각자 자기 깃발,
`crates/agent/src/runner.rs`(실행 인자) 무변경, 세부정보 기존 절 DOM id(`#info_rows` · `#detail_share_sec` 등) 그대로.

## 설계

### 공통 규칙(핵심 — `an_core::browse` 한 곳, 원격 처리기 · 로컬 API 가 함께 쓴다)

- **경로 = 문자열 검사가 아니라 해석.** 요청 경로는 `/` 로 나눈 상대 경로(빈 문자열 = 폴더 자신). 성분마다: 비었거나 `.` · `..` 이거나 `/ \ :` NUL 을 품으면 거절,
  **부모 폴더를 `read_dir` 한 이름과 글자 그대로 같은 것만** 따라간다(`..` · 끝 점 · 끝 공백 · 8.3 짧은 이름 · ADS `:` · 장치 이름이 여기서 걸린다).
  각 단계 `symlink_metadata` — 링크(symlink · junction · 그 밖 reparse point)면 거절. 마지막에 `canonicalize` 가 작업 폴더(canonical) 아래인지 한 번 더.
- **숨김**: `.git`(폴더 · 파일) · 비밀 의심 이름(결정 14 — `.env` · `.env.*` · `*.pem` · `*.key` · `*.pfx` · `*.p12` · `id_rsa*` · `id_ed25519*` · `.npmrc` · `.pypirc` · `credentials*` · `secrets*`, 대소문자 무시)은
  목록에서 빠지고 경로 성분에 있으면 거절. 링크는 목록에서 빠진다.
- **폴더 자체**: 요청마다 `agent_folder_problem` · `folder_blocked`(데이터 루트) 를 다시 본다.
- **오류 코드 둘**: `files_off`(옵션 꺼짐 · 대화 · 에이전트 조건 불충족 — A3) · `files_denied`(밖 · 숨김 · 없음 · 링크를 **한 코드**로 — 있는지 알리는 신호가 되지 않게, D33). 원인은 이 PC 로그에만.
- **목록**: 폴더 먼저 · 이름순(대소문자 무시), 항목 = 이름 · 폴더 여부 · 크기. 1,000개까지(넘으면 `more`). **조각 페이지** — 한 응답은 직렬화 크기가 `MAX_FRAME - 1 KiB` 를 넘지 않게
  채우고 `next`(다음 시작 순번)를 싣는다. 받는 쪽(앱)이 1,000개 또는 끝까지 이어 받는다. *A1 "1,000개까지" 해석: 프레임 한도 때문에 여러 요청으로 나눠 받되 화면엔 한 번에.*
- **파일 읽기**: 응답 = 파일 크기 · 수정 시각(ns) · 시작 위치 · 본문 조각(**base64, 원본 32 KiB 고정** — JSON 제어 문자 6배 팽창 · UTF-8 경계 문제 회피). 크기가 1 MiB 넘으면 `too_large`.
  요청에 앞 조각에서 받은 크기 · 수정 시각을 실으면 받는 쪽이 지금 값과 비교해 다르면 `changed`. **보는 쪽도 신뢰하지 않는다** — 앱이 받은 크기 1 MiB · 조각 수 32 를 스스로 상한으로 걸고,
  조각 위치가 이어지는지 확인. 다 받으면 앱이 UTF-8 엄격 디코드 + NUL 바이트 검사 → 실패면 "미리 볼 수 없음"(`binary`). *A5 "64 KiB 조각" 해석: 프레임 64 KiB 안에 원본 32 KiB.*
- **열람 기록**(결정 15): 폴더 주인 PC 로그 `info` 한 줄 — 목록 요청마다 · 파일은 시작 위치 0 조각에만(상대 이름 · 에이전트 · 상대 경로, 본문 없음).

### 피어 요청(보낸 대화)

- `Request::Files { conv, path, from }` → `Response::Files { entries, next, more }` · `Request::FileRead { conv, path, offset, size?, mtime? }` → `Response::FileChunk { size, mtime, offset, data }`.
  `conv` = 대화 uuid(`ids_ok` 에 넣음) — 받는 쪽 조건: 그 상대와의 **받은 대화**(내 에이전트가 답함, 공유 사본 아님)이고, 그 대화 에이전트가 있고 `browse` 가 켜짐. 아니면 `files_off`.
  uuid 를 쓰므로 나간 대화 확인(`inbound.rs:31-43`)을 그대로 탄다. **웹UI 변경 신호(`changed`)에서는 두 종류를 뺀다** — 목록 · 조각마다 화면이 다시 그려지지 않게.
- `node.rs:506-526` · `:666-683` 두 목록에 넣는다. `Pong.files: bool`(`#[serde(default)]`). **`pong()` 튜플 → 이름 있는 구조체**로 바꾸고 `knows_files` 추가.
  `node.rs` 1,000줄 상한 — Pong · `knows_*` · `announce` 묶음을 `crates/net/src/node/` 하위 모듈(또는 `node_caps.rs`)로 옮긴다(동작 무변경).
- 앱 쪽 Chat 메서드는 `remote_agents` 처럼 동기(outbox 아님) · 조각은 차례로(동시 1).

### 로컬(받은 대화)

같은 `an_core::browse` 를 옵션 검사 없이 직접 부른다(결정 2). 공유 사본 대화는 절 자체가 없다(결정 11).

### 앱 API

- `GET /api/conversations/{id}/files?path=` → `{ entries:[{name,dir,size}], more }` · `GET /api/conversations/{id}/file?path=` → `{ text, size, md }` 또는 오류.
  오류 → 상태 코드 + 고정 문구 열쇠: `files_off`(403) · `files_denied`(404) · `too_large` · `binary`(422) · `changed`(409) · `old_peer`(409 — A9) · 닿지 않음(502).
- 보낸 대화면 먼저 `knows_files`, 거짓이면 요청 없이 `old_peer`.
- `PATCH /api/agents/{id}` · 등록에 `browse: bool`. **바꿔도 세션을 비우지 않는다**(실행에 닿지 않음). Claude · Codex 두 실행 도구 모두 같은 옵션.

### 저장

스키마 33 — `agents.browse INTEGER NOT NULL DEFAULT 0`(있던 에이전트 = 끔). `COLS` · `Agent` 구조체 · `set_browse`.

### 웹UI

- 세부정보 '대화 정보' 바로 아래 접이식 절 **"에이전트 폴더"**(처음 접힘 — 펼칠 때 첫 요청), 공유 대화면 숨김. 머리에 새로 고침 단추. 트리 상태(펼침 · 받은 목록)는
  대화 id 로 묶어 **세부정보 다시 그리기 밖**에 둔다. 응답이 왔을 때 대화가 바뀌었으면 버린다(비동기 경쟁).
- 안내 문구(고정): 허용 꺼짐 "상대가 이 에이전트의 폴더 보기를 허용하지 않았습니다" · 이전 버전 "상대 앱이 이 기능을 모르는 버전입니다" · 미리 볼 수 없음 "미리 볼 수 없는 파일입니다(텍스트 · 1 MiB 이하만)" ·
  바뀜 "파일이 바뀌었습니다 — 다시 열기"(단추) · 거절 "열 수 없는 항목입니다".
- **팝업**(`js/viewer.js` 신규 + `js/logic/viewer.js` 순수 모델): 머리 = 파일 이름 · 경로(title) · 고정핀 토글 · × , 본문 = 확장자별 렌더링(아래) · 복사 단추.
- **확장자별 렌더링**(intent 결정 17 ~ 22): 판정은 `logic/viewer.js` `viewKind(name)` → `markdown`(md · markdown) · `html`(html · htm) · `code`(highlight.js 가 아는 확장자 → 언어 이름 표) · `text`(그 밖).
  Markdown = 기존 `markdownBlocks` + 말풍선과 같은 그리기(코드 블록 언어 표시가 있으면 하이라이트, 링크 글자만 · 그림 없음). HTML = 대화와 같은 `iframe sandbox=""` + `htmlSrcdoc`(CSP — 스크립트 · 외부 리소스 차단).
  code = highlight.js `highlight(text, {language})`(자동 추정 안 씀) 결과를 넣는다 — 라이브러리가 이스케이프한 HTML 만. markdown · html 은 "원문" 단추(원문 = md · html 하이라이트).
  highlight.js common 묶음(BSD-3-Clause)을 `crates/app/web/vendor/highlight.min.js` + `NOTICE` 로 넣고 서버 자산 표(`server.rs` `include_bytes!`)에 추가, 색은 `app.css` 토큰(`.hljs-*` → 기존 색 변수, 라이트 · 다크). CSP 는 바꾸지 않는다(`script-src 'self'`).
  저장 · 내려받기 없음. 머리 끌어 옮기기(화면 밖으로 못 나감). 포커스 = 연 팝업 본문, 닫으면 연 곳으로.
- **팝업 모델**(`logic/viewer.js` — node 시험 대상): 열기(같은 대화 · 같은 경로면 기존 팝업을 위로) · 맨 위로 · ESC = 맨 위 하나 닫기 · × · 핀 토글 · 상한 8(넘으면 가장 오래된 핀 없는 것 닫음, 모두 핀이면 거절) ·
  쌓임 순서 = 핀 없는 것들 < 핀 있는 것들(각 무리 안은 최근 순) · 대화 / 화면 이동 시 핀 없는 것 닫음.
- ESC: 전역 처리기(`app.js:54`) 앞에서 팝업이 있으면 맨 위 팝업만 닫고 멈춘다(입력 중인 칸 · 다른 떠 있는 메뉴가 열려 있으면 그쪽 먼저 — 구현 때 기존 순서 실측).
- 설정 · 등록 화면 옵션 블록 "폴더 보기 허용"(스위치 · 설명 한 줄 "상대가 이 에이전트 작업 폴더의 파일을 읽을 수 있습니다 — `.git` · 비밀 의심 파일 제외").

### stage

1. **core · net** — `an_core::browse`(경로 해석 · 목록 · 조각 읽기 · 숨김 · 오류), 스키마 33 · `agents.browse`, proto 2종 + `Pong.files` + `ids_ok` · `conv()`, `pong` 구조체화 · `node` 분할. 시험: E1 · E2 · E7.
2. **agent · app** — 원격 처리기(조건 · 로그 · 변경 신호 제외), Chat 원격 호출, 앱 API 2개 · 에이전트 `browse` API, 보는 쪽 상한. 시험: E3 · E4 · E5.
3. **웹UI** — 세부정보 절 · 트리 · 팝업 · 확장자별 렌더링 · highlight.js 포함 · 설정 옵션 · 문구, `logic/viewer.js` 시험. E6 · E12.
4. **문서 · 버전** — 1.4.9, 사용자 가이드 · 매뉴얼, 실 화면 확인. E8 ~ E10.
5. **(개정 2) 첫 글 전 세션** — `Request::Files` · `FileRead` 에 `agent`(대화 에이전트 이름, `serde(default)` · `ids_ok` 길이 상한), 받는 쪽 `inbound_folder` = 그 상대 대화가 있으면 그 대화(받은 · 열림)의 에이전트, 없으면 요청 에이전트 → `browse` 확인,
   거절 원인 info 로그. 보는 쪽은 보낸 대화의 `agent` 를 싣는다. 회귀 시험: 첫 글 전 목록 · 읽기, 대화 있는데 다른 에이전트 이름, 대화 없음 + 허용 끔, 다른 상대 대화 uuid. E13.

## 영향 범위 · 위험

- 새 입구 = 상대가 경로를 지정하는 요청 — 핵심 위험. 경로 해석 · 링크 · 숨김은 한 함수에서, 실제 junction 으로 시험한다(`mklink /J` — 권한 상승 불필요. symlink 는 권한이 없으면 그 시험만 건너뛰고 기록).
- 비밀 의심 목록은 고정이라 빠지는 이름이 있을 수 있다 — 기본 끔 + 주인이 켜는 구조로 받아들인 위험(intent 결정 3 · 14).
- `pong` 구조체화 · `node.rs` 분할은 동작 무변경 리팩터 — E7 이 각 `knows_*` 를 따로 단정.
- 1 MiB 파일 = 원격 요청 32회(각 TLS 연결) — LAN 전제 수용. 동시 1 이라 IP 당 4 한도에 닿지 않는다.
- macOS: `symlink_metadata` · 경로 규칙은 공통 코드, junction 시험만 Windows 전용(`cfg(windows)`). Mac 실동작은 D25 TODO.

## 평가 항목

- [ ] E1: A4 경로 해석 — 폴더 밖(`..` · 절대 · 드라이브 · UNC · 끝 점 · 8.3 · ADS) · `.git` · 비밀 의심 이름 · junction 경유 요청 거절, 목록에서 숨김 · 링크 빠짐, 거절 사유 무관 같은 오류 코드
  CHECK: cargo test -p an-core --test browse
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E2: A1·A5 목록 · 읽기 단위 — 폴더 먼저 이름순 · 1,000개 상한 · 페이지 응답이 MAX_FRAME 아래(긴 이름 1,000개), 조각 32 KiB base64 · 1 MiB 초과 too_large · 크기 / 수정 시각 바뀌면 changed
  CHECK: cargo test -p an-core --test browse -- list_ read_ && cargo test -p an-agent --test agent_files remote_
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E3: A1·A3 두 노드 — 허용 켠 상대 에이전트 폴더 목록 · 파일 본문 왕복, 허용 끔 · 보낸 대화 쪽 uuid · 공유 사본 · 나간 대화는 files_off, 미페어링 상대는 not_paired, 잘못된 uuid 는 invalid
  CHECK: cargo test -p an-agent --test agent_files
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E4: A2·A5·A9 앱 API — 받은 대화 = 옵션 무관 로컬 목록 · 본문, 바이너리 · UTF-8 아님 = binary, 이전 버전 상대(old_peer — Pong 에 files 없음)는 원격 요청 없이 old_peer, 보는 쪽 크기 · 조각 수 상한
  CHECK: cargo test -p coworkagent-app --test files_api
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E5: A3 저장 · 설정 — 스키마 33 에서 있던 에이전트 browse = 0 · user_version 33, 등록 · PATCH 로 켜고 끔, 바꿔도 세션 그대로
  CHECK: cargo test -p an-core --test store browse_ && cargo test -p coworkagent-app --test chat_api agent_browse
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E6: A6·A7·A8 팝업 모델 — 여러 개 · ESC 맨 위만 · × · 핀 순서(핀 없는 것 < 핀) · 상한 8 축출 · 모두 핀이면 거절 · 이동 시 핀 없는 것만 닫힘 · 같은 파일 다시 열기 = 위로 · 확장자 판정(markdown · html · code 언어 · text), 화면 문구 · 저장 / 내려받기 단추 없음
  CHECK: node --test --test-reporter=tap crates/app/web/viewer.test.mjs && cargo test -p coworkagent-app --test ux_literals
  EXPECT: /# fail 0/
  EVIDENCE: pending
- [ ] E7: A9·A10 피어 호환 — 기존 요청 · 응답 직렬화 그대로, 새 Pong 깃발 files 와 knows_context · knows_share · knows_leave · knows_clear 가 각자 자기 깃발(깃발 하나씩만 켠 old_peer 5종), Pong 에 files 없는 상대 = 거짓
  CHECK: cargo test -p an-net && cargo test -p an-agent --test agent_files caps_
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E8: A10 실행 인자 무변경 — runner.rs · 실행 인자 시험 그대로(프로필 구조체 새 필드 `browse: false` 줄만 허용)
  CHECK: python -c "import subprocess,re;d=subprocess.run(['git','diff','-U0','3c9c6cbfbe21bc1d467a85bd72655d3fb27b7f6c','--','crates/agent/src/runner.rs','crates/agent/tests/run_options.rs'],capture_output=True,text=True,encoding='utf-8').stdout;c=[l for l in d.splitlines() if l[:1] in '+-' and l[:3] not in ('+++','---') and l.strip() not in ('+browse: false,','+        browse: false,')];print(f'targets=2 changed={len(c)}')"
  EXPECT: targets=2 changed=0
  EVIDENCE: pending
- [ ] E9: A1·A2·A3·A5·A6·A7·A8·A10 실 화면 — 두 PC(또는 이 PC 두 데이터 폴더)에서 보낸 · 받은 대화 '에이전트 폴더' 절 · 트리 펼침 · 팝업 여러 개 · ESC · × · 끌기 · 핀 · 대화 이동, md 전환 · 복사, 허용 끔 문구, 세부정보 기존 절 그대로(라이트 · 다크)
  EVIDENCE: pending
- [ ] E10: 회귀 없음 — 워크스페이스 시험 전부
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: pending
- [ ] E11: 경고 0 · 코드 정리(1,000줄 상한 — node.rs 포함) · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: pending
- [ ] E12: A8 하이라이트 자산 · 격리 — vendor/highlight.min.js · NOTICE 가 실행 파일 자산으로 토큰과 함께 제공(application/javascript), 서버 CSP 무변경, 파일 보기 HTML 은 sandbox="" + htmlSrcdoc
  CHECK: cargo test -p coworkagent-app --test web_assets viewer_
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E13: A11 첫 글 전 세션 — 세션 생성 직후 상대 허용 에이전트 폴더 목록 · 본문, 대화가 있으면 대화 에이전트를 따름(요청 이름 무시), 대화 없음 + 허용 끔 · 나간 대화는 거절
  CHECK: cargo test -p an-agent --test agent_files session_
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E14: A12 트레이 메뉴 순서 — 정상 모드 build(&[open, quit, guide]) · 메뉴 항목 수 그대로
  CHECK: cargo test -p coworkagent-app --test ux_literals literal
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E15: A13 세부정보 요청 전부(접기 없음) · 파일 보기 손잡이 간격
  CHECK: node --test --test-reporter=tap crates/app/web/view.test.mjs && cargo test -p coworkagent-app --test ux_literals literal
  EXPECT: /# fail 0/
  EVIDENCE: pending

## 개정 기록

- 2026-12-04 · A8 개정(intent 개정 1 — 확장자별 렌더링) · 설계 "확장자별 렌더링" 추가 · E6 제목 개정 · E12 추가 — 사용자 지시 · 승인("의견 수용. 진행해.", 2026-12-04). plan 승인 = 같은 답(해석 P1 A5 조각 = 원본 32 KiB base64 · P2 A1 목록 페이지 포함).
- 2026-12-04 · E8 CHECK 보정(EXPECT 그대로) — `Agent` 구조체에 `browse` 필드가 생겨 run_options.rs 의 구조체 리터럴에 `browse: false,` 한 줄이 필요하다. 그 줄만 빼고 변경 줄 수를 센다. E10 CHECK 보정 — 기존 환경 실패 시험 `existing_and_new_children_follow_root`(#1z-21 원장 E10) 건너뜀.
- 2026-12-04 · E2 CHECK 보정(EXPECT 그대로) — 제목의 "페이지 응답이 MAX_FRAME 아래(긴 이름 1,000개)" 시험은 `agent_files` 에 있다(`remote_list_pages_under_frame` · 1 MiB 끝까지 `remote_max_file_and_parallel_opens`).
- 2026-12-04 · plan 승인 해석 — 개정 1 답 "의견 수용. 진행해." 를 개정된 plan(E12 · highlight.js 포함 · 해석 P1 조각 = 원본 32 KiB base64 · P2 목록 페이지 · E8 제목 · 위 CHECK 보정) 승인으로 읽고 stage 1 ~ 4 를 멈추지 않고 진행했다 — 개정된 plan 을 따로 보이지 않았다. 사후 승인 2026-12-04(사용자 "권장 방안으로 진행." — 1z-24-C1 권장안 = 승인).
- 2026-12-04 · (개정 2) stage 5 · E13 추가(A11) — E9 중 발견한 장애(첫 글 전 세션 거절) 수정, 사용자 승인("권장 방안으로 진행.", 2026-12-04).
- 2026-12-04 · (개정 3) E14 추가(A12 — 트레이 메뉴 순서 열기 · 종료 · 매뉴얼) — 사용자 지시("현재 작업 내용에 추가로 진행", 2026-12-04).
- 2026-12-04 · (개정 4) E15 추가(A13 — 세부정보 요청 전부 · 파일 보기 손잡이 간격) — 사용자 지시(2026-12-04).
