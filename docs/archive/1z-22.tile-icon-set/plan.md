# plan — 1z-22.tile-icon-set

> 근거: [intent](intent.md)(승인 2026-12-03 — 결정 1 ~ 4). **구현자는 이 문서만 보고 일한다.**
> 브랜치 `tskimS/Agent아이콘-추가`(Orca worktree). 기준 커밋: `c5af152`(plan 작성 — 승인 시점).
> 승인: 2026-12-03 — 사용자 "의견수용. 진행해."
> 보정 2026-12-03(stage 1) — CHECK 만: E2 · E4 에 `--test groups_api`(그룹 API 는 그 시험 파일의 서버에만 있다). 항목 · EXPECT 변경 없음.
> 환경: 리포 경로에 한글이 있어 `coworkagent-app` 빌드의 RC.EXE 가 실패한다 — `subst W: <리포>` 뒤 `W:\` 에서 cargo, gate 는 CHECK cwd 만 `W:\` 로 바꾸는 래퍼([tech 노트](../../tech/windows-non-ascii-path-rc.md)).

## 목표

아이콘 색에 **흰색**(투명 바탕 · 선 = 본문 색)을 에이전트 · 타일 공통으로 더하고, 레일 타일(나 · 상대 · 그룹) 편집에 **내장 그림**(Fluent Emoji Flat SVG 22종 · MIT)을 고르게 한다.
고른 그림 · 색은 지금처럼 이 PC 에만, 그림 올리기는 그대로. 버전 1.4.7(스키마 그대로 — 값만 늘어남).

### 성공 기준(intent 사본)

- A1: 아이콘 색 고르기(에이전트 상세 · 타일 편집)에 흰색이 있고, 고르면 저장 · 다시 읽어도 남으며 그 얼굴이 색 면 없이(투명) 그려지고 선 · 머리글자가 보인다(본문 색).
- A2: 타일 편집(나 · 상대 · 그룹)에서 내장 그림 22종 가운데 하나를 고르면 저장 · 다시 읽어도 남고, 그 타일 얼굴(레일 · 줄 타일 · 말풍선 등 얼굴이 쓰이는 곳)에 보인다. 목록 밖 값은 거절.
- A3: 내장 그림이 실행 파일 하나에 들어 있고 외부 파일 없이 보인다(MIT 고지 동봉).
- A4: 기존 6색 · 그림 올리기 · 에이전트 동물 아이콘 · 상대 PC 와 주고받는 값은 그대로다.

## 실측(plan 작성 시 — 기준 `0f70dcf`)

- 색 목록 정본 `crates/core/src/agents.rs` `ICON_COLORS`(6) — 에이전트 PATCH 검사(`chat_api/agent.rs` `update_agent`) · 타일 색 검사 `run_opts::clean_tile_color`(`run_opts.rs:109`) 가 같이 쓴다.
  상대 · 그룹 처음 색 `run_opts::TILE_COLOR_RANDOM`(`run_opts.rs:58` — 6 중 무작위 SQL). '나' = `ME_COLOR_KEY`(빈 값 = 흑연).
- 웹 색 사본 `web/js/logic/agent.js` `AGENT_COLORS`(6) · `agentColor` — 쓰는 곳: 에이전트 상세 `swatches` · 타일 편집 `tiles.js:76-97` `renderTileColors`, `logic/peer.js:8-20` `tileTint` · `meTint` · `ownTint`.
  CSS `app.css` `.peer-n`(:318~) · `.agent-tile`(:883) · `.tile-shape`(:847) · `.tile-shape.tinted.*`(:1141~) · `.avatar.agent-av.*`(:1108~) · `.msg.own-*`(:990~) · `.swatch.rail-2`(:1144).
- 타일 그림 = PNG data URL 만(`run_opts::clean_icon` `run_opts.rs:93`, `ICON_PREFIX`) — 쓰는 곳: 상대 `peers_api.rs:258` · 그룹 `groups_api.rs:112` · '나' `notify.rs:350`. 이 PC 에만(피어 프로토콜에 없음).
- 얼굴 그리기는 모두 `web/js/core/widgets.js:34-39` `railFace(icon, group, color, me)`(그림 = `<img>` 가 타일 전체, 없으면 `tile-shape` + 사람 · 그룹 SVG) —
  레일 · 줄 타일(`rowTile`) · 말풍선 · 주고받은 메시지 · 프로필(`shell.js:75`) · 타일 편집 미리보기(`tiles.js:72`).
- 바뀌면 안 되는 값(시험 고정): `run_opts.rs:273` `alias_title_icon_rules`(PNG 받기 · SVG data URL 거절) · `ux_api.rs:789` `peer_and_me_tile_color` · `crates/agent/tests/roundtrip.rs` `remote_agent_icons`(피어 아이콘 열쇠).
  색 목록을 단정하는 시험: `core/tests/paths.rs:644` · `view.test.mjs:1400` · `ux_literals.rs` `AGENT_COLORS` literal · `token_contrast` 색 루프(:965 · :980 · :988, `cases == 102`).

## 설계

### 공통 규칙

TDD — 시험 먼저. 제품 원본 주석에 Task 번호 · 날짜 없음. 같은 개념 주석 · 매뉴얼 함께. `cargo fmt` 쓰지 않음.

### stage 1 — 흰색(A1 · A4)

1. `ICON_COLORS` 끝에 `"white"`(7) · 웹 `AGENT_COLORS` 같은 차례. 첫 값(기본)은 그대로 `agent-tile`. `TILE_COLOR_RANDOM` 은 6색 그대로(흰색은 자동으로 정하지 않음) — 주석에 "여섯".
2. CSS: `--white` 없이 클래스 `.white { background: transparent; color: var(--text); }` 계열 — `.tile-shape.tinted.white` · `.agent-pa.white` · `.avatar.agent-av.white`(투명 · 로봇 선 본문 색) ·
   `.swatch.white`(흰 면 + 1px `--border-strong` 테두리 — 고르기 단추가 보이게) · `.msg.own-white`(`--own-bg` = `--subtle`, 내 말풍선 면). 동물 · 그림은 그대로.
3. `logic/peer.js` `tileTint` · `ownTint` 는 `AGENT_COLORS` 로 판정 — 값만 늘어남. 시험 갱신: `paths.rs:644` · `view.test.mjs:1400` · `ux_literals` literal · `token_contrast` 에 흰색 짝
   (본문 `text` / `bg` · `surface` 는 이미 PAIRS — 흰 타일 선은 그 짝, `own-white` = `subtle` 위 본문은 기존 짝) — 6색 루프는 `on-dark` 글자 짝이라 흰색을 넣지 않음, 셈 숫자는 실제에 맞춤.

### stage 2 — 내장 그림(A2 · A3 · A4)

1. 에셋: 1203-plugin-icon 세션 폴더 `fluent-flat/` 의 `{key}_flat.svg` 22개를 `crates/app/web/tile-icons/{key}.svg` 로(내용 그대로), `LICENSE`(MIT 원문) 동봉. `mechanical_arm` · `mechanical_leg` 넣지 않음.
   넣기 전 각 SVG 에 `<script` · `href` · `foreignObject` · `on…=` 가 없음을 시험으로 고정(아래 E5).
2. 열쇠 정본 `an_core::run_opts::TILE_ICONS: [&str; 22]`(사전순) · 저장 값 = `set:{key}`(`TILE_ICON_PREFIX = "set:"`). `clean_icon` 이 `set:` + 목록 안 열쇠도 받음(밖 · 빈 열쇠 · 경로 조각 = 거절, PNG 규칙 그대로).
3. 정적 경로 `/tile-icons/{file}` — `server.rs` `TILE_ICONS` 표(`include_bytes!` 22 + `LICENSE`), `image/svg+xml` · 1년 캐시 · `is_public` 표 이름만 토큰 없이(`/agent-icons/` 와 같은 꼴).
   SVG 는 `<img>` 로만 그린다(스크립트 실행 없음) — 응답에 기존 보안 헤더(CSP · `nosniff`) 그대로.
4. 웹 `logic/peer.js` `TILE_ICONS`(같은 차례) · `tileIconUrl(icon)`(`set:` + 목록 안 → `/tile-icons/{key}.svg`, 아니면 `null`). `railFace`: `set:` 그림이면 `tile-shape`(고른 색 · 흰색 = 투명) 안에 `<img class="tile-img">`,
   PNG 그림은 지금처럼 타일 전체 `<img>`, 모르는 `set:` 값은 사람 · 그룹 모양.
5. 타일 편집(`index.html` `#tile_form` · `tiles.js`): '아이콘' 아래 내장 그림 격자 `#tile_icon_set`(22 단추 · `aria-pressed` · `aria-label="아이콘 {key}"`) — 고르면 `tileEdit.icon = "set:{key}"` · 미리보기,
   그림 올리기 · "아이콘 지우기" 그대로(마지막에 고른 것). 격자 CSS 는 #1z-21 `.icon-pick` 재사용.
6. 서명: 얼굴을 그리는 화면의 서명은 이미 `icon` · `color` 문자열을 담는다(`rail.js:63-66` · `peers.js:67` · `home.js:48` · `messagesSig`) — 값 꼴만 늘어나 그대로.

### stage 3 — 문서 · 버전

매뉴얼(사용자 가이드 타일 편집 · 에이전트 색 · an_core `TILE_ICONS` · an_app `/tile-icons/` · web-ui) · PRODUCT · README 1.4.7 줄 · `Cargo.toml` 4 · `Cargo.lock`.

## 영향 범위 · 위험

- 색 값 `white` 를 아는 이전 버전 없음 — 색 · 타일 그림은 이 PC 에만이라 상대와 무관. 이 PC 를 1.4.6 으로 되돌리면 `white` · `set:` 값은 검사에서 기본 · 그림 없음으로 읽힘 [추론 — 읽기 경로는 `clean_*` 로 거름, stage 1 에서 확인].
- SVG 를 같은 출처에서 주는 첫 자산 — `<img>` 로만 쓰고 직접 열어도 스크립트가 없도록 E5 로 고정.

## 평가 항목

- [ ] E1: A1 흰색 — ICON_COLORS 끝 white(7) · 타일 색 검사가 white 받음 · 처음 무작위 색은 white 아님(여섯 중)
  CHECK: cargo test -p an-core --test paths icon_color_white
  EXPECT: test result: ok. 1 passed
  EVIDENCE: pending
- [ ] E2: A1 흰색 API — 에이전트 · 상대 · 그룹 · 나 색을 white 로 바꾸면 저장 · 다시 읽어도 남음
  CHECK: cargo test -p coworkagent-app --test chat_api --test ux_api --test groups_api white_color
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: pending
- [ ] E3: A2 내장 그림 값 — set: + 22 열쇠는 받고, 밖 열쇠 · 빈 열쇠 · 경로 조각 · 뺀 두 그림은 거절, PNG 규칙 그대로
  CHECK: cargo test -p an-core --lib tile_icon_set
  EXPECT: test result: ok. 1 passed
  EVIDENCE: pending
- [ ] E4: A2 내장 그림 API — 상대 · 그룹 · 나 아이콘을 set:{열쇠} 로 바꾸면 저장 · 다시 읽어도 남고, 밖 열쇠는 400 · 그대로
  CHECK: cargo test -p coworkagent-app --test ux_api --test groups_api tile_icon_set
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: pending
- [ ] E5: A3 실행 파일 자산 — /tile-icons/ 22개 = TILE_ICONS · 토큰 없이 image/svg+xml · 표 밖 401, 각 SVG 에 script · href · foreignObject · on 속성 없음
  CHECK: cargo test -p coworkagent-app --test web_assets --test web_auth tile_icons
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: pending
- [ ] E6: A1·A2 화면 판정 — AGENT_COLORS 7(white 끝) = core · TILE_ICONS = core · tileIconUrl 목록 밖 null · tileTint white
  CHECK: node --test --test-reporter=tap --test-name-pattern=tile_icon crates/app/web/view.test.mjs
  EXPECT: /# pass [1-9]/
  EVIDENCE: pending
- [ ] E7: A4 바뀌면 안 되는 값 — PNG 타일 그림 규칙 · 피어 에이전트 아이콘 열쇠 왕복 그대로
  CHECK: cargo test -p an-core --lib alias_title_icon_rules && cargo test -p an-agent --test roundtrip remote_agent_icons
  EXPECT: test result: ok. 1 passed
  EVIDENCE: pending
- [ ] E8: A1·A2 실 화면 — 타일 편집에서 내장 그림 · 흰색을 고르면 레일 · 줄 타일 · 말풍선 · 프로필 얼굴이 바뀌고, 에이전트 흰색은 투명 바탕(이 PC — 격리 데이터 디버그 빌드 스크린샷)
  EVIDENCE: pending
- [ ] E9: A4 회귀 없음 — 워크스페이스 시험 전부(환경 실패 시험 하나 건너뜀 — #1z-21 원장 E10)
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: pending
- [ ] E10: 경고 0 · 코드 정리 · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: pending
