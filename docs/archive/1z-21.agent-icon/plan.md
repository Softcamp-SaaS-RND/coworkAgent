# plan — 1z-21.agent-icon

> 근거: [intent](intent.md)(승인 2026-12-03 — 결정 1 ~ 6). **구현자는 이 문서만 보고 일한다.**
> 브랜치 `tskimS/Agent아이콘-추가`(Orca worktree — PROJECT.md `task/NN-이름` 규약과 다름). 기준 커밋: `1838278`(plan 작성 커밋 — 승인 시점). 브랜치는 그대로 씀(사용자 "의견 수용").
> 승인: 2026-12-03 — 사용자 "의견 수용. 개발 진행."
> 보정 2026-12-03(stage 1) — CHECK 만: E3 에 `--test web_auth`(토큰 없이 열림은 서버를 띄우는 `web_auth` 에서 잰다). 항목 · EXPECT 변경 없음.
> 보정 2026-12-03(평가 원장) — CHECK 만: E10 에 `--no-fail-fast -- --skip existing_and_new_children_follow_root` — 그 시험(`an-core hardening`)은 `%TEMP%` 에 상속된
>   `CodexSandboxUsers` ACL 때문에 이 PC 에서 늘 실패한다(환경 — `icacls %TEMP%`, 이번 변경과 무관한 파일). 나머지 전부를 끝까지 돌린다. 항목 · EXPECT 변경 없음.
> 환경: 리포 경로에 한글(`Agent아이콘-추가`)이 있으면 `coworkagent-app` 빌드의 RC.EXE 가 실패한다 — `subst W: <리포>` 뒤 `W:\` 에서 cargo · gate 를 돌린다.

## 목표

에이전트마다 동물 아이콘(Kenney Animal Pack Remastered `PNG/Round` 30종 — CC0)을 두고, 에이전트를 가리키는 얼굴(설정 · 사이드바 · 검색 타일, 대화 말풍선 아바타)에
그 아이콘을 보인다. 아이콘 열쇠는 피어 프로토콜로 상대 PC 에도 보낸다. 있던 에이전트는 스키마 31 에서 겹치지 않게 무작위 배정, 새 에이전트도 무작위 — 설정 · 등록 화면에서 바꾼다.

### 성공 기준(intent 사본)

- A1: 스키마 31 업그레이드 뒤 있던 에이전트마다 에셋 세트 안의 아이콘이 하나씩 저장되어 있다.
- A2: 설정 → 에이전트에서 아이콘을 바꾸면 저장되고, 다시 읽어도 남는다(목록 밖 값은 400 · 그대로).
- A3: 그 에이전트가 답한 말풍선 아바타가 그 에이전트의 아이콘이다(결정 2 의 모든 표시 위치 — 설정 · 사이드바 · 검색 타일 포함).
- A4: 아이콘 에셋이 실행 파일 하나에 들어 있고, 앱이 외부 파일 없이 아이콘을 보인다.
- A5: 아이콘 변경은 실행 · 세션 · 세대(`uid`)에 닿지 않는다(바뀌면 안 되는 값).
- A6: 상대 PC 에서 내 에이전트와의 대화(`out`) 말풍선 · 에이전트 타일이 내가 정한 아이콘이다 — 이전 버전 상대 · 모르는 열쇠는 로봇(결정 1).

## 실측(plan 작성 시 — 기준 `7799c28`)

- 에이전트 모델: `crates/core/src/agents.rs:25`(`ICON_COLORS`) · `:28-52`(`struct Agent`) · `:52`(`COLS`) · `:54-67`(`row`) · `:70-71`(`add` → `add_with`) · `add_with` `:74~`.
  `set_color` 가 색만 바꾸고 세대 · 세션 그대로 — 아이콘도 같은 꼴.
- 스키마: `crates/core/src/db.rs:5`(`SCHEMA_VERSION = 30`), 29 = 상대 · 그룹 색 무작위 한 번 배정(`:686-698`), 30 = 색인(`:701-710`) — 31 을 그 뒤에.
- API: `crates/app/src/chat_api/agent.rs:8-24`(`NewAgent` — `deny_unknown_fields`) · `:29~`(`AgentPatch` — `deny_unknown_fields`) · `:62`(`agent_json`) · `:111`(`add_with` 호출) ·
  `:150-170`(`update_agent` — 색 검사 → `set_color`) · `:190`(`remote_agents` → `/api/peers/{id}/agents` = `{names}`).
- 피어: `crates/net/src/proto.rs:306-308`(`Response::Agents { names }` — enum `#[serde(tag = "type")]`, `deny_unknown_fields` 없음 → 이전 버전은 모르는 필드를 버린다) ·
  `crates/agent/src/chat/inbound.rs:136-143`(답 만들기) · `crates/agent/src/chat/send.rs:49-58`(`remote_agents` — 받기).
- 정적 자산: `crates/app/src/server.rs:101-105`(경로) · `:115`(`PUBLIC`) · `:170~`(`FONTS` = `include_bytes!` 표) · `:194-202`(`is_public` — `/fonts/` 는 표 이름과 정확히 같을 때만 토큰 없이) ·
  `:17`(CSP `img-src 'self' data:` — 같은 출처 PNG 허용). 시험 `crates/app/tests/web_assets.rs` · `web_auth.rs`.
- 웹: `web/js/core/widgets.js:16-18`(`agentTile(color, cls)` = 로봇) · 호출 `agents.js:75` · `search.js:39` · `settings/agents.js:49 · 113` · `sidebar.js:142`.
  말풍선 `conv.js:234-235`(`avatar agent-av` + `ico("bot")`), 서명 `conv.js:464-467`(`messagesSig` — 바뀌면 다시 그림). 상대 에이전트 `rail.js:213-221`(`loadPeerAgents` → `state.peerAgents` = 이름 배열 · 실패 `null`),
  소비 `agents.js:18 · 39 · 86` · `composer.js:67 · 142` · `conv.js:194-195` · `compose.js:48`. 설정 색 고르기 `settings/agents.js:82-127`(`swatches`), 등록 `settings/agents.js:252-276`.
  답한 에이전트 = `m.agent ?? 대화 에이전트`(`core/src/chat/mod.rs` `Message.agent` — 멘션), 자동 왕복 연 쪽 내 에이전트 = `conv.relay_agent`(`chat_api/mod.rs:213`), 이 PC 발화 = `m.mine`.
- 화면 literal 고정: `crates/app/tests/ux_literals.rs:125`(말풍선 로봇) · `:268` · `:466`(`agentTile(a.color…`) · `:467`(`AGENT_COLORS`) — 고치는 줄은 표도 함께.
- `Agent` 구조체 리터럴(필드 추가 시 깨짐): `crates/agent/tests/codex_live.rs:16` · `runner.rs:10` · `run_options.rs:9` · `shell_canary.rs:14` · `steps_live.rs:25` · `tools_canary.rs:11`.
  `add_with` 호출: `chat_api/agent.rs:111` · `core/src/agents.rs:71` · `core/tests/paths.rs:590 · 593 · 666`.
- 바뀌면 안 되는 것: 대화 유형 아이콘 `web/js/logic/conv.js:197`(`in` = `bot`) · `logic/message.js:199`(발화자 칩) — D35, 에이전트 색 값 · 설정(결정 6), `/api/peers/{id}/agents` 의 `names` 배열(소비 5곳).

## 설계

### 공통 규칙

TDD — 시험 먼저(RED 확인). 제품 원본 주석에 Task 번호 · 결정 번호 · 날짜 없음(`tools/check_code_tidy.py`). 같은 개념 주석 · 매뉴얼은 함께 고친다(D21 "상대 PC 에 보내지 않는다" 주석 —
`agents.rs:24` 는 "색만" 으로). `cargo fmt` 쓰지 않음.

### 아이콘 열쇠

- 열쇠 = 동물 이름 30개(파일 이름 그대로, 사전순): `bear buffalo chick chicken cow crocodile dog duck elephant frog giraffe goat gorilla hippo horse monkey moose narwhal owl panda
  parrot penguin pig rabbit rhino sloth snake walrus whale zebra`.
- 정본 = `an_core::agents::ICONS: [&str; 30]`. 웹 사본 = `web/js/logic/agent.js` `AGENT_ICONS`(같은 순서) — 시험이 둘을 대조한다.
- 빈 문자열 = 아이콘 없음(로봇). 모르는 열쇠도 화면에서는 로봇.

### stage 1 — 데이터 · API · 자산(A1 · A2 · A4 · A5)

1. 에셋: Kenney zip 의 `PNG/Round/*.png` 30개를 `crates/app/web/agent-icons/` 에 그대로(이름 그대로), `License.txt` 동봉(CC0 원문). `Thumbs.db` 등 다른 파일 넣지 않음.
2. `agents.rs`: `ICONS` · `Agent.icon: String`(`COLS` · `row`) · `pick_icon(conn) -> String` = 지금 가장 적게 쓰인 열쇠들 가운데 무작위(세트 안에서 겹치지 않음 → 다 쓰면 한 바퀴) ·
   `add_with` 가 `pick_icon` 으로 정해 넣음(인자 불변) · `set_icon(conn, id, icon) -> bool` — 아이콘만, 세대 · 세션 그대로. 6개 시험 파일의 `Agent { … }` 리터럴에 `icon` 필드.
3. 스키마 31(`db.rs`): `ALTER TABLE agents ADD COLUMN icon TEXT NOT NULL DEFAULT ''` → 있던 행을 id 순으로 `ICONS` 를 무작위로 섞은 차례대로 배정(30 넘으면 다시 섞어 한 바퀴) — 한 트랜잭션, `user_version = 31`.
4. API: `agent_json` 에 `"icon"`. `NewAgent.icon: Option<String>`(없으면 `pick_icon`, 있으면 `ICONS` 안 — 밖이면 400) · `AgentPatch.icon: Option<String>`(밖이면 400 · 그대로, 있으면 `set_icon`).
5. 정적 경로 `/agent-icons/{file}` — `server.rs` 에 `AGENT_ICONS` 표(`(이름.png, include_bytes!)` 30개), `image/png`, 1년 캐시, `is_public` 에 표 이름과 정확히 같을 때만 토큰 없이(글꼴과 같은 꼴).
   표 이름 집합 = `ICONS` + `.png` 를 시험이 대조.

### stage 2 — 피어 프로토콜(A6)

1. `proto.rs` `Response::Agents { names, #[serde(default, skip_serializing_if = "Vec::is_empty")] icons: Vec<String> }` — `icons[i]` = `names[i]` 의 열쇠(같은 길이).
2. `inbound.rs::agents` 가 `icons` 를 채운다. `send.rs::remote_agents` → `Vec<(String, String)>`(이름, 열쇠): `icons` 길이가 `names` 와 다르면 전부 `""`, 열쇠가 `ICONS` 밖이면 그 칸 `""`
   (원격 값은 신뢰하지 않는 입력 — URL · 클래스에 닿기 전에 Rust 에서 거른다).
3. `/api/peers/{id}/agents` = `{names, icons}` — `names` 배열 그대로(소비 5곳 불변), `icons` 는 같은 길이의 배열.
4. 호환 시험: 옛 꼴 JSON(`{"type":"agents","names":[..]}`) → `icons` 빈 배열로 읽힘 · 새 꼴 JSON 에 `names` 가 그대로 있음 · 모르는 열쇠 · 길이 불일치 → `""`.

### stage 3 — 웹 화면(A3 · A6)

1. `logic/agent.js`: `AGENT_ICONS` · `agentIconUrl(key)`(목록 안이면 `/agent-icons/{key}.png`, 아니면 `null`) · `msgAgentIcon(conv, m, myAgents, peerIcons)` — 순수 함수:
   - `conv.dir === "shared"` → `null`(로봇 — 공유 사본은 어느 PC 의 에이전트인지 이름만으로 가를 수 없다).
   - `m.mine` → 이름 = `m.agent ?? (conv.dir === "in" ? conv.agent : conv.relay_agent)`, 내 에이전트 목록에서 찾음.
   - 그 밖 → 이름 = `m.agent ?? conv.agent`, 그 상대의 `peerIcons`(이름 → 열쇠)에서 찾음.
   - 못 찾음 · 빈 열쇠 → `null`.
2. `widgets.js` `agentTile(color, cls, icon)` — 아이콘이 있으면 고른 색 바탕(결정 6) 위 `<img src=agentIconUrl alt="">`, 없으면 로봇 그대로. 말풍선 아바타 `conv.js` 도 같은 꼴
   (`avatar agent-av` + 색 바탕은 내 에이전트만 — 상대 에이전트 색은 보내지 않으므로 기본 `agent-tile` 바탕).
3. 상대 아이콘 상태: `state.peerAgentIcons`(상대 id → `Map(이름 → 열쇠)`) — `loadPeerAgents` 가 `names` 와 함께 채우고, 실패(`null`)면 **지난 값을 지우지 않는다**.
   **가정**: 앱을 켠 뒤 그 상대 목록을 한 번도 받지 못했으면(오프라인) 로봇 — 아이콘을 DB 에 남기지 않는다.
   `out` 대화를 열 때 목록이 없으면 받는다(지금 `conv.js:195` 의 조건에 아이콘 없음도 더함).
4. 호출처: `agents.js:75`(내 에이전트) · `:39 · 86`(상대 에이전트 줄 — 아이콘 + 기본 색) · `search.js:39` · `settings/agents.js:49 · 113` · `sidebar.js:142` 에 아이콘 전달.
5. `messagesSig` 에 그 대화가 쓰는 아이콘(내 에이전트 아이콘 · 그 상대 `peerAgentIcons`)을 더해 아이콘이 바뀌거나 상대 목록이 오면 다시 그린다.
6. 설정 상세(`settings/agents.js`): '아이콘 색' 위에 '아이콘' 고르기 — 30개 그림 단추(`role=group` · `aria-label="아이콘"` · `aria-pressed`, 그림 `alt` = 동물 이름), 저장 전 값은 `agentDrafts` 에,
   저장은 `agentPatch` 에 `icon`. 등록 폼: 같은 고르기 + 맨 앞 "무작위"(기본 선택 — 보내지 않으면 서버가 `pick_icon`).
7. `app.css`: `.agent-pa img` · `.avatar.agent-av img` 크기(타일 칸에 맞춤, `object-fit: contain`), 고르기 격자.
8. `ux_literals.rs` 의 바뀐 literal 줄 고침(`:125 · 268 · 466` 등) + 새 literal(아이콘 고르기 `aria-label`).

### stage 4 — 문서 · 버전

매뉴얼(사용자 가이드 에이전트 절 · `docs/manual/` 웹UI · an_core 스키마 31 · 프로토콜 `Agents`) · `PRODUCT.md` 해당 줄 · README 화면 설명(있으면) · 버전 올림(1.4.6 — 종결 때 확정).

## 영향 범위 · 위험

- `/api/peers/{id}/agents` 응답에 필드 추가 — 소비 5곳은 `.names` 만 읽어 그대로.
- 이전 버전 상대: 새 꼴 `Agents` 를 받으면 `icons` 를 버림(serde 기본) → 그쪽 화면은 로봇. 이전 버전이 보낸 옛 꼴은 `icons` 빈 → 로봇.
- 실행 파일 크기 +115 KB(PNG 30개).
- 상대 에이전트 타일 · 말풍선 바탕 = 기본 색(색은 보내지 않음 — D21 그대로).

## 평가 항목

- [ ] E1: A1 스키마 31 업그레이드 — 있던 에이전트 전부 ICONS 안의 열쇠, 30개 이하에서는 겹침 없음, user_version 31
  CHECK: cargo test -p an-core --test paths schema31_agent_icon
  EXPECT: test result: ok. 1 passed
  EVIDENCE: pending
- [ ] E2: A2 아이콘 PATCH — 목록 안 값 저장 · 다시 읽어도 남음, 목록 밖 400 · 그대로, 등록 icon 지정 · 생략(무작위 ICONS 안) · 밖 400
  CHECK: cargo test -p coworkagent-app --test chat_api agent_icon
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: pending
- [ ] E3: A4 실행 파일 자산 — /agent-icons/ 30개가 ICONS 와 이름이 같고 토큰 없이 image/png 로 열리며, 표에 없는 이름은 토큰 없이 401
  CHECK: cargo test -p coworkagent-app --test web_assets --test web_auth agent_icons
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: pending
- [ ] E4: A5 아이콘 변경이 세대(uid) · 세션을 바꾸지 않음(색 변경과 같은 꼴)
  CHECK: cargo test -p an-core --test paths agent_icon_keeps_uid
  EXPECT: test result: ok. 1 passed
  EVIDENCE: pending
- [ ] E5: A6 피어 프로토콜 호환 — 옛 꼴 Agents 는 icons 빈 배열, 새 꼴에 names 그대로, 모르는 열쇠 · 길이 불일치는 빈 열쇠
  CHECK: cargo test --workspace agents_icons_
  EXPECT: /test result: ok\. [3-9] passed/
  EVIDENCE: pending
- [ ] E6: A6 두 노드 왕복 — 받는 쪽 에이전트 아이콘 열쇠가 보낸 쪽 remote_agents 로 그대로 온다
  CHECK: cargo test -p an-agent --test roundtrip remote_agent_icons
  EXPECT: test result: ok. 1 passed
  EVIDENCE: pending
- [ ] E7: A3·A6 말풍선 · 타일 아이콘 판정(msgAgentIcon 4경우 — in · out 상대 · out 내 자동 왕복 · shared/모름 = null, agentIconUrl 목록 밖 null, AGENT_ICONS = core ICONS)
  CHECK: node --test --test-reporter=tap --test-name-pattern=agent_icon crates/app/web/view.test.mjs
  EXPECT: /# pass [1-9]/
  EVIDENCE: pending
- [ ] E8: A3·A6 실 화면 — 설정에서 아이콘을 바꾸면 설정 · 사이드바 · 검색 타일 · 그 에이전트 말풍선이 바뀌고, 상대 PC(새 버전)의 out 대화 말풍선 · 등록된 에이전트 줄에 같은 동물이 보임(수동 — 두 PC)
  EVIDENCE: pending
- [ ] E9: 바뀌면 안 되는 값 — 대화 유형 아이콘(in = bot) · 발화자 칩(agent = bot) · AGENT_COLORS 6색 literal 이 그대로
  CHECK: python -c "import io;a=io.open('crates/app/web/js/logic/conv.js',encoding='utf-8').read();b=io.open('crates/app/web/js/logic/message.js',encoding='utf-8').read();c=io.open('crates/app/web/js/logic/agent.js',encoding='utf-8').read();k=[a.count('conv.dir === \"in\" ? \"bot\"'),b.count('kind: \"agent\", icon: \"bot\"'),c.count('export const AGENT_COLORS = [\"agent-tile\", \"peer-1\", \"peer-2\", \"peer-3\", \"peer-4\", \"peer-5\"];')];print('kept=%d/3'%sum(x==1 for x in k))"
  EXPECT: kept=3/3
  EVIDENCE: pending
- [ ] E10: 회귀 없음 — 워크스페이스 시험 전부
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: pending
- [ ] E11: 경고 0 · 코드 정리 · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: pending
