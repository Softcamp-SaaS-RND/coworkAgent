# plan — 1z-23.character-icons

> 근거: [intent](intent.md)(승인 2026-12-03 — 결정 1 ~ 4). **구현자는 이 문서만 보고 일한다.**
> 브랜치 `tskimS/Agent아이콘-추가`(Orca worktree). 기준 커밋: `4ed17bd`(plan 작성 — 승인 시점).
> 승인: 2026-12-03 — 사용자 "진행."
> 환경: 리포 경로 한글 → `subst W:` 에서 cargo, gate 는 CHECK cwd 만 `W:\` 로 바꾸는 래퍼([tech 노트](../../tech/windows-non-ascii-path-rc.md)).

## 목표

내장 아이콘을 생성 캐릭터로만 쓴다 — 에이전트 = AI 캐릭터 16(`ai_01` ~ `ai_16`, Kenney 동물 30 교체), 레일 타일(나 · 상대 · 그룹) 내장 그림 = 사람 캐릭터 16(`user_01` ~ `user_16`, Fluent 22 교체).
스키마 32 가 있던 동물 · Fluent 값을 새 세트로 다시 무작위 배정한다. 에셋은 128px PNG + 출처 고지. 버전 1.4.8.

### 성공 기준(intent 사본)

- A1: 에이전트 아이콘 세트가 AI 캐릭터 16종이다 — 등록 무작위 · 설정 고르기 · 말풍선 · 타일 · 상대 PC 에 보이는 열쇠 모두. 동물 그림은 실행 파일에 없다.
- A2: 스키마 32 업그레이드 뒤 있던 에이전트(동물 열쇠 포함)는 모두 AI 캐릭터 열쇠이고 16개 이하에서는 겹치지 않는다(세대 · 세션 그대로).
- A3: 타일 편집 내장 아이콘이 사람 캐릭터 16종뿐이고, 고르면 저장 · 다시 읽어도 남고 얼굴에 보인다. 목록 밖 값(Fluent 열쇠 포함)은 거절. 스키마 32 뒤 Fluent 그림을 고른 타일은 사람 캐릭터.
- A4: 새 에셋 32장이 128px PNG 로 실행 파일에 들어 있고 출처 고지가 동봉된다.
- A5: 이전 버전 상대가 보낸 동물 열쇠는 로봇으로 보이고, 흰색 · 그림 올리기 · 그림 없는 타일 얼굴은 그대로다. Fluent · 동물 그림은 실행 파일에 없다.

## 실측(plan 작성 시 — 기준 `8f641d6`)

- 에이전트 세트: `crates/core/src/agents.rs` `ICONS`(30 동물) · `pick_icon`(가장 적게 쓰인 것 가운데 무작위) · `clean_remote_icons`(세트 밖 → 빈 값) · 스키마 31(`db.rs:712-726` — 빈 `icon` 만 배정).
  에셋 표 `crates/app/src/server.rs` `AGENT_ICONS`(30 PNG + `License.txt`) · `/agent-icons/`. 웹 `js/logic/agent.js` `AGENT_ICONS` · `agentIconUrl`(`/agent-icons/{key}.png`).
- 타일 세트: `crates/core/src/run_opts.rs` `TILE_ICON_PREFIX` · `TILE_ICONS`(22 Fluent) · `clean_icon`. 에셋 표 `server.rs` `TILE_ICON_FILES`(22 SVG + `LICENSE`) · `/tile-icons/`.
  웹 `js/logic/peer.js` `TILE_ICONS` · `tileIconUrl`(`/tile-icons/{key}.svg`). 값 저장: `peers.icon` · `groups.icon` · 설정 `me_icon`(`run_opts::ME_ICON_KEY`).
- DB 업그레이드 전 사본: `db.rs:760` `backup_before_migration` → `coworkAgent.db.v{n}.bak`.
- 옛 열쇠를 쓰는 시험: `crates/core/tests/paths.rs`(4) · `crates/core/src/run_opts.rs`(2 — `tile_icon_set_keys`) · `crates/net/src/proto.rs`(2 — 호환 JSON, 열쇠 값은 임의) ·
  `crates/agent/tests/roundtrip.rs`(3) · `two_sided.rs`(1) · `crates/app/tests/chat_api.rs`(6) · `ux_api.rs`(6) · `groups_api.rs`(3) · `web/view.test.mjs`(14) · `web_assets.rs` · `web_auth.rs`(SVG 단정).
- 원본: `C:/Users/tskim/ego/coworkagent-characters-20261203/` `user_01 ~ 16.png` · `ai_01 ~ 16.png`(512 RGBA).

## 설계

### 공통 규칙

TDD — 시험 먼저. 제품 원본 주석에 Task 번호 · 날짜 없음. 같은 개념 주석 · 매뉴얼 함께(Kenney · Fluent 언급 전부 grep). `cargo fmt` 쓰지 않음.

### stage 1 — 에셋 · 세트 교체(A1 · A3 · A4 · A5)

1. 에셋: 원본 32장을 Pillow LANCZOS 128×128 RGBA PNG(optimize)로 — `crates/app/web/agent-icons/ai_01 ~ 16.png`, `crates/app/web/tile-icons/user_01 ~ 16.png`.
   두 폴더에 `NOTICE.txt`(AI 생성 — Antigravity image-generator · `gemini-3.1-flash-image` · 2026-12-03 · Google 생성형 AI 약관상 출력물 소유권 주장 없음 · 상업 이용 가능 보고 · 원본 512px 경로 없음).
   옛 Kenney PNG 30 · `License.txt`, Fluent SVG 22 · `LICENSE` 삭제.
2. core: `agents::ICONS` = `ai_01` ~ `ai_16`(16), `run_opts::TILE_ICONS` = `user_01` ~ `user_16`(16). 주석의 출처 문구 교체.
3. 서버: `AGENT_ICONS` = 16 PNG + `NOTICE.txt`(`text/plain`), `TILE_ICON_FILES` = 16 PNG(`image/png`) + `NOTICE.txt`.
4. 웹: `AGENT_ICONS` · `TILE_ICONS` 새 열쇠, `tileIconUrl` → `/tile-icons/{key}.png`. 고르기 격자 · CSS 그대로(16 단추).

### stage 2 — 스키마 32(A2 · A3)

`db.rs` 32(한 트랜잭션, 업그레이드 전 사본은 기존 장치):
1. `agents.icon` 이 `ICONS` 밖(동물 · 빈 값)인 행 — id 순 `pick_icon`(세트 안 겹치지 않음 · 다 쓰면 한 바퀴).
2. 타일 `set:{열쇠}` 가 `TILE_ICONS` 밖인 값(Fluent) — 나(설정 `me_icon`) → 상대(`peers` id 순) → 그룹(`groups` id 순) 차례로, 지금 쓰이는 사람 캐릭터가 가장 적은 것 가운데 무작위
   (`run_opts::pick_tile_icon(conn)` — 세 곳을 함께 센다). PNG data URL · NULL · 빈 값은 그대로.
3. 시험 `schema32_icon_reassign`: v31 DB 에 동물 열쇠 에이전트 20 · Fluent 타일(나 · 상대 3 · 그룹 2) · PNG 타일 1 · 그림 없는 타일 1 → 열고 단정
   (에이전트 전부 `ai_*` · 처음 16 겹침 없음 · `uid` 그대로, Fluent 타일 전부 `set:user_*` 겹침 없음, PNG · 없음 그대로, `coworkAgent.db.v31.bak` 있음, `user_version` 32).

### stage 3 — 시험 · 문서 · 버전

1. 옛 열쇠를 쓰는 시험(실측 목록)을 새 열쇠로, 에셋 시험을 PNG(서명 · 128×128 · RGBA) · `NOTICE.txt` 로 — SVG 내용 단정은 SVG 가 없어져 뺌.
2. 호환 시험: 상대가 보낸 동물 열쇠(`owl`) → `clean_remote_icons` 빈 값(로봇).
3. 매뉴얼(사용자 가이드 · an_core · an_app · web-ui) · PRODUCT · README 1.4.8 줄 · `Cargo.toml` 4 · `Cargo.lock`.

## 영향 범위 · 위험

- 1.4.6 · 1.4.7 상대와 에이전트 아이콘 열쇠가 서로 맞지 않아 서로 로봇(intent 경고 — 1.4.6 은 이 PC 에만 배포).
- 스키마 32 는 아이콘 값만 바꿈(열 · 표 그대로) — 되돌리기는 `v31.bak`.
- 실행 파일 크기: Kenney 115 KB + Fluent 약 40 KB 빠지고 새 PNG 약 0.5 MB 더해짐.

## 평가 항목

- [ ] E1: A1 에이전트 세트 = ai_01 ~ ai_16(16) · 새 등록 무작위는 그 안 · 16개까지 겹침 없음
  CHECK: cargo test -p an-core --test paths agent_icon_set_ai
  EXPECT: test result: ok. 1 passed
  EVIDENCE: pending
- [ ] E2: A2·A3 스키마 32 — 동물 · 빈 에이전트 열쇠 → ai 겹침 없음 · uid 그대로, Fluent 타일(나 · 상대 · 그룹) → set:user 겹침 없음, PNG · 없음 그대로, v31 사본 · user_version 32
  CHECK: cargo test -p an-core --test paths schema32_icon_reassign
  EXPECT: test result: ok. 1 passed
  EVIDENCE: pending
- [ ] E3: A3 타일 값 — set:user_01 ~ 16 받고 Fluent 열쇠 · 밖 · 빈 열쇠 거절, PNG 규칙 그대로
  CHECK: cargo test -p an-core --lib tile_icon_set_keys
  EXPECT: test result: ok. 1 passed
  EVIDENCE: pending
- [ ] E4: A1·A3 API — 에이전트 등록 · PATCH(ai 열쇠 · 동물 400), 상대 · 나 · 그룹 타일 set:user 저장 · Fluent 400
  CHECK: cargo test -p coworkagent-app --test chat_api --test ux_api --test groups_api icon
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: pending
- [ ] E5: A4·A5 실행 파일 자산 — agent-icons = ai 16 PNG + NOTICE, tile-icons = user 16 PNG + NOTICE(128×128 RGBA PNG), 동물 · Fluent 파일 없음, 토큰 없이 image/png · 표 밖 401
  CHECK: cargo test -p coworkagent-app --test web_assets --test web_auth icons
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: pending
- [ ] E6: A1·A3 화면 판정 — AGENT_ICONS · TILE_ICONS = core, agentIconUrl · tileIconUrl(.png) 목록 밖 null, msgAgentIcon 새 열쇠
  CHECK: node --test --test-reporter=tap --test-name-pattern=_icon crates/app/web/view.test.mjs
  EXPECT: /# pass [1-9]/
  EVIDENCE: pending
- [ ] E7: A5 호환 — 상대가 보낸 동물 열쇠는 빈 값(로봇) · 두 노드 왕복은 ai 열쇠 그대로 · PNG 타일 그림 규칙 그대로
  CHECK: cargo test --workspace agents_icons_ && cargo test -p an-agent --test roundtrip remote_agent_icons && cargo test -p an-core --lib alias_title_icon_rules
  EXPECT: test result: ok. 1 passed
  EVIDENCE: pending
- [ ] E8: A1·A3 실 화면 — 에이전트 등록 · 설정 격자 AI 16 · 말풍선, 타일 편집 사람 16 · 얼굴, 이 PC 실데이터 업그레이드 뒤 동물 · Fluent 가 새 캐릭터로(라이트 · 다크)
  EVIDENCE: pending
- [ ] E9: A5 회귀 없음 — 워크스페이스 시험 전부(환경 실패 시험 하나 건너뜀 — #1z-21 원장 E10)
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: pending
- [ ] E10: 경고 0 · 코드 정리 · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: pending
