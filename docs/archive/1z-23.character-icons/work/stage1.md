# stage1 — 에셋 · 세트 교체

## 목표

[plan](../plan.md) stage 1 — 생성 캐릭터 128px 에셋 · 에이전트 세트 AI 16 · 타일 세트 사람 16(A1 · A3 · A4 · A5). stage 2(스키마 32)와 한 커밋 — 세트 상수가 바뀌면 옛 값 재배정이 함께 있어야 시험이 맞는다.

## 산출 파일

- `crates/app/web/agent-icons/ai_01 ~ 16.png` · `NOTICE.txt`, `crates/app/web/tile-icons/user_01 ~ 16.png` · `NOTICE.txt` — 원본 512px 를 Pillow LANCZOS 128×128 RGBA(optimize). Kenney PNG 30 · `License.txt` · Fluent SVG 22 · `LICENSE` 삭제.
- `crates/core/src/agents.rs` `ICONS`(16) · `crates/core/src/run_opts.rs` `TILE_ICONS`(16). `crates/app/src/server.rs` `AGENT_ICONS` · `TILE_ICON_FILES`(16 PNG + NOTICE).
- 웹 `js/logic/agent.js` `AGENT_ICONS` · `js/logic/peer.js` `TILE_ICONS` · `tileIconUrl`(.png), 주석(`widgets.js` · `settings/agents.js` · `app.css`).
- 시험: `web_assets.rs` `check_icon_table`(표 = 열쇠 = 파일 · 128×128 RGBA IHDR · NOTICE "AI 생성" · 옛 파일 없음), `web_auth.rs`(PNG · 옛 이름 401), `view.test.mjs` · `paths.rs` · `chat_api.rs` · `ux_api.rs` · `groups_api.rs` · `roundtrip.rs` 열쇠 교체.

## 설계 결정

- 열쇠 = 파일 이름(`ai_NN` · `user_NN`) — 생성 도구가 준 이름 그대로.
- 출처 고지는 각 폴더 `NOTICE.txt`(실행 파일에도 같은 표로 — 토큰 없이 열림).

## 테스트 결과

- stage 2 와 함께 — [stage2](stage2.md).

## 다음 단계

stage 2(같은 커밋) → stage 3 문서.
