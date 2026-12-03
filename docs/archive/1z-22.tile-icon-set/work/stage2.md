# stage2 — 내장 그림

## 목표

[plan](../plan.md) stage 2 — 레일 타일(나 · 상대 · 그룹) 편집에 Fluent Emoji Flat SVG 22종 고르기, 실행 파일 포함 · `/tile-icons/`(A2 · A3 · A4).

## 산출 파일

- `crates/app/web/tile-icons/` — `{key}.svg` 22(1203-plugin-icon 세션 폴더 `fluent-flat/{key}_flat.svg` 내용 그대로, `mechanical_arm` · `mechanical_leg` 뺌) + `LICENSE`(MIT 원문).
- `crates/core/src/run_opts.rs` — `TILE_ICON_PREFIX` · `TILE_ICONS`(22 · 사전순) · `clean_icon` 이 `set:{열쇠}` 받음 + 단위 시험 `tile_icon_set_keys`. 같은 개념 주석: `groups.rs` · `peers.rs` · `notify.rs` · `peers_api.rs`.
- `crates/app/src/server.rs` — `TILE_ICON_FILES` 표 · `/tile-icons/{file}` · `is_public`, 자산 응답 `asset()` 하나로(글꼴 · 에이전트 아이콘 · 타일 그림 공용).
- `crates/app/web/js/logic/peer.js` — `TILE_ICONS` · `TILE_ICON_PREFIX` · `tileIconUrl`. `js/core/widgets.js` `railFace` — `set:` = 고른 색 바탕 위 `<img class="tile-img">`, PNG = 타일 전체, 모르는 `set:` = 사람 · 그룹 모양.
- `crates/app/web/js/tiles.js` · `index.html` — 타일 편집 '내장 아이콘' 격자 `#tile_icon_set`(눌림 = 지금 값, 그림 올리기 · 지우기와 함께 마지막에 고른 것). `app.css` — `.tile-img` 크기.
- 시험: `web_assets.rs` `tile_icons_match_keys_and_files`(표 = 열쇠 = 파일, SVG 22 각각 `<script` · `href` · `foreignObject` · `javascript:` · `<!ENTITY` · `url(` · `on…=` 없음),
  `web_auth.rs` `tile_icons_public_and_cached`(토큰 없이 SVG · 1년 캐시 · CSP · nosniff, 표 밖 401), `ux_api.rs` `tile_icon_set_peer_me` · `groups_api.rs` `tile_icon_set_group`,
  `view.test.mjs` `tile_icon`(열쇠 = core · 주소 · 색 7 = core · `tileTint("white")`), `ux_literals.rs` 새 literal 2.

## 설계 결정

- 저장 값 = `set:{열쇠}` — SVG 내용은 저장 · 전송하지 않고 화면이 고정 주소로 바꾼다(서버가 거른 값만).
- 내장 그림은 색 바탕 위(흰색 = 투명) — 올린 그림(PNG)은 지금처럼 타일 전체.

## 테스트 결과

- `W:\` 에서 `ux_api` 53 · `groups_api` 17 · `web_assets` 5 · `web_auth` 15 · `ux_literals` 5 passed, `an-core --lib run_opts` 3 passed. node 189 pass · 0 fail. clippy rc 0 · `check_code_tidy` PASS.
- 실 화면(격리 데이터 디버그 빌드 + Edge 헤드리스): 타일 편집 '내장 아이콘' 격자 22 · '나' = 로봇(파랑 바탕) · 그룹 = 톱니(초록 바탕) · 상대 = 노트북(흰색 — 투명) · 에이전트 흰색 말풍선(투명 위 올빼미), 다크 테마 같은 화면, 콘솔 오류 0.

## 다음 단계

stage 3 — 문서 · 1.4.7.
