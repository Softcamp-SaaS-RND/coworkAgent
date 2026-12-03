# stage1 — 흰색

## 목표

[plan](../plan.md) stage 1 — 아이콘 색 7번째 `white`(투명 바탕 · 선 본문 색), 에이전트 · 타일 공통(A1 · A4).

## 산출 파일

- `crates/core/src/agents.rs` — `ICON_COLORS` 7(끝 `white`). `crates/core/src/run_opts.rs` — `TILE_COLOR_RANDOM` 주석(여섯 — 흰색은 자동으로 정하지 않음, 식은 그대로).
- `crates/app/web/js/logic/agent.js` — `AGENT_COLORS` 7. `crates/app/web/app.css` — `.swatch.white` · `.tile-shape.tinted.white` · `.agent-pa.white` · `.avatar.agent-av.white` · `.msg.own-white`.
- 시험: `crates/core/tests/paths.rs`(`icon_color_white` · 색 목록 단정 7), `crates/app/tests/chat_api.rs`(`white_color_agent`) · `ux_api.rs`(`white_color_peer_me`) · `groups_api.rs`(`white_color_group`),
  `ux_literals.rs`(`AGENT_COLORS` literal · 흰색 CSS literal), `view.test.mjs`(`AGENT_COLORS` 7).

## 설계 결정

- 흰색 = 투명 + `color: var(--text)` 한 규칙(타일 얼굴 · 에이전트 타일 · 말풍선 아바타) — 다크 테마에서도 본문 색이 바탕 위 대비(기존 `text/bg` 짝).
- 처음 무작위 색 SQL 은 그대로 여섯(흰색 자동 배정 없음) — 시험으로 고정(60 상대 · 60 그룹).
- 색 고르기 단추는 기존 코드가 `AGENT_COLORS` 를 돌아 흰색 단추가 자동으로 생김(라벨 `아이콘 색 white`).

## 테스트 결과

- `W:\` 에서 `an-core --test paths` 28 passed · `chat_api` 14 · `groups_api` 16 · `ux_api` 52 · `ux_literals` 5 passed. node 188 pass · 0 fail.

## 다음 단계

stage 2 — 내장 그림(Fluent Flat 22종).
