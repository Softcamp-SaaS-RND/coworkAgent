# stage3 — 웹UI(세부정보 절 · 트리 · 파일 보기 팝업 · 확장자별 렌더링 · 설정 옵션)

## 목표

plan "stage 3" — 세부정보 '에이전트 폴더' 절 · 트리, 떠 있는 파일 보기 팝업(여러 개 · ESC · × · 끌기 · 고정핀), 확장자별 렌더링(intent 결정 17 ~ 22),
highlight.js 포함, 에이전트 "폴더 보기 허용" 옵션(E6 · E12).

## 산출 파일

- 신규: `crates/app/web/js/files.js` · `crates/app/web/js/viewer.js` · `crates/app/web/js/logic/viewer.js` · `crates/app/web/viewer.test.mjs` ·
  `crates/app/web/vendor/highlight-11.11.1.min.js`(원본 그대로 — SHA-256 c4a399dd…9381) · `crates/app/web/vendor/NOTICE.txt`(BSD-3-Clause)
- 변경: `index.html`(세부정보 절 · `#viewers` · vendor 스크립트 · 등록 폼 옵션) · `js/detail.js` · `js/app.js`(ESC) · `js/conv.js`(코드 블록 `data-lang`) ·
  `js/logic/markdown.js`(코드 블록 `lang`) · `js/settings/agents.js` · `js/logic/agent.js`(`BROWSE_HINT` · `agentPatch.browse`) · `app.css`(트리 · 팝업 · `.hljs-*` 토큰 색 · `ico-pin`) ·
  `crates/app/src/server.rs`(`SCRIPTS` 3개 · `VENDOR` · `/vendor/` 공개 자산)
- 시험: `crates/app/tests/web_assets.rs`(`viewer_*` 3) · `crates/app/tests/ux_literals.rs`(있음 11 · 없음 4)

## 설계 결정

- 팝업 쌓임 · 핀 · 상한 · 화면 이동 판단은 `logic/viewer.js` 순수 함수(node 시험), DOM 은 그 결과대로 z-index 만 맞춘다. 팝업 층(`#viewers` z 20 + 순번)은 메뉴(`.popover` z 30) 아래.
- "다른 대화 · 화면" = `screenKey(hash)` — 같은 대화의 글 고르기(`#c/{id}/m/{글}`)는 같은 화면이라 닫지 않는다.
- ESC 순서: 떠 있는 메뉴 → 파일 보기 맨 위 → 메뉴 · 검색(기존 `app.js` 처리기 안).
- 하이라이트는 언어를 확장자 표로만 정한다(자동 추정 없음 — `CODE_LANGS` 는 포함 묶음이 아는 이름만, 시험이 대조). 결과 HTML 은 highlight.js 가 이스케이프한 것만 `innerHTML` 로.
- HTML 파일은 대화 HTML 본문과 같은 격리(`sandbox=""` · `htmlSrcdoc` CSP) — 스크립트 · 외부 CSS · 외부 그림은 보이지 않는다(intent 결정 18).
- 트리 상태는 대화 id 에 묶여 `files.js` 모듈 안(세부정보 5초 다시 그리기 밖), 늦은 응답은 대화가 바뀌었으면 버린다. 다시 그릴 때 같은 경로 줄로 초점을 돌린다.

## 테스트 결과

- `node --test --test-reporter=tap "crates/app/web/*.test.mjs"` → `# pass 198` · `# fail 0`(viewer 9)
- `cargo test -p coworkagent-app --test web_assets --test ux_literals --test css_tokens` → ok(8 · 5 · 3)
- 바뀐 웹 모듈 8개 `node --check`(ESM) 통과. 실제 브라우저 확인은 E9(수동).

## 다음 단계

stage 4 — 버전 1.4.9 · 매뉴얼 · README([stage4](stage4.md)).
