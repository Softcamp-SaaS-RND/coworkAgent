# stage2 — 웹: 레일 폭 · 필터 · 완료 창

## 목표

plan "stage 2" — 레일 자석 제거(놓은 폭 저장) · 레일 '폴더' → '필터'(문구 · 아이콘 · 연필 상자 · 색) · 에이전트 저장 완료 · 실패 창 제거(E3 · E4 일부).

## 산출 파일

- `web/js/logic/rail.js`(`RAIL_W.max` 360 · `clampRailW` · `railWidthFor` · 필터 이름 문구) · `js/shell.js`(`applyRailWidth` — `--rail-w-user`) · `js/rail.js`(끌기 = 놓은 폭 저장 `saveRailWidth`, ← → = 72 · 168, 필터 타일 아이콘 · 색 · 연필, 상태 줄 문구) · `js/settings/prefs.js`(`ui_rail_width` 반영, '타일 크기' 고르면 폭도 기본 폭)
- `web/js/folders.js`(필터 문구 · 연필 상자 = 이름 · 색 7 · 저장 · 삭제, 메뉴 '이름 · 색 바꾸기') · `js/drag.js` · `js/tiles.js`(문구) · `index.html`('+ 필터' 단추 · 손잡이 aria 64 ~ 360) · `app.css`(넓은 화면 `--rail-w-user` · 작게 이름 폭 `--rail-w` 기준 · 필터 색 · 연필)
- `web/js/settings/agents.js` · `js/logic/agent.js`(창 두 줄 제거 — 성공 문구는 `act` 반환, 실패는 `act` 가 상태 줄에, `agentSaveFailText` 삭제)
- 시험: `web/minor.test.mjs`(신규) · `view.test.mjs`(RAIL_W 360 · 필터 문구 · 작게 CSS 단정 · `agentSaveFailText` 단정 삭제) · `tests/ux_literals.rs`(1z-25 · 1z-17 문구 새로, ABSENT `window.alert` · 옛 폴더 문구 다섯 · 자석 식) · `tests/css_tokens.rs`(`--rail-w-user` 는 스크립트가 넣는 이름)

## 설계 결정

- 저장 폭은 `#app` 인라인 `--rail-w-user`, CSS 는 `@media (min-width: 721px)` 안에서만 `--rail-w` 로 쓴다 — 좁은 화면 가로 레일에 새지 않는다.
- 끄는 중 취소(pointercancel · 캡처 잃음)는 끌기 전 크기 · 폭으로 되돌린다(`state.settings.ui_rail_width`).
- 연필은 필터 타일(`button`) 안에 넣을 수 없어 `.rail-folder-head` 로 감싸 옆에 둔다 — 끌기 · 우클릭 메뉴 · 초점 선택자(`[data-drag="rail_folder"]`)는 그대로.
- 새 필터 상자는 이름만(처음 색 흰색), 연필 상자에서 색 · 삭제. 색이 안 바뀌면 PATCH 에 `color` 를 싣지 않는다.

## plan 과 다른 점

- plan 설계 3 "`ui_rail_width` 0 = 저장 안 함" → 서버는 64 ~ 360 만 받고, 저장 안 함은 GET `null`(stage 1). 화면 동작은 같다(없으면 크기 기본 폭).
- 바뀐 기존 시험에 plan 표 밖 두 곳 추가: `view.test.mjs:2600` 작게 CSS 정규식(놓은 폭 줄 추가) · `css_tokens.rs` `every_var_is_declared` 예외(`--rail-w-user`), `view.test.mjs:313` `agentSaveFailText` 단정(함수 삭제).

## 테스트 결과

- `node --test --test-reporter=tap "crates/app/web/*.test.mjs"` → `# pass 200` `# fail 0`
- `cargo test -p coworkagent-app --test ux_literals --test css_tokens --test web_assets --test rail_folders_api` → 모두 ok
- `tools/check_code_tidy.py` PASS

## 다음 단계

stage 3 — 대화 화면(개요 삭제 · 사이드바 AI 캐릭터 · 글자색 · 세부정보 · 북마크 / 요청 목록 · 사람 아이콘).
