# stage2 — 레일 화면(폴더 묶음 · 펼침 · 메뉴 · 끌어 넣기)

## 목표

plan "stage 2" — 폴더 묶음 · 폴더 타일 · 펼친 안 타일 · 타일 메뉴 · 폴더 메뉴 · 끌어 넣기 · 모양(E3 · E4).

## 산출 파일

- `crates/app/web/js/logic/rail.js`(`folderOf` · `splitByFolder` · `folderUnread` · `folderPicked` · `folderNameError` · `railSection`) · `view.test.mjs`(폴더 시험 1)
- `crates/app/web/js/rail.js`(타일 빌더 `peerTile` · `groupTile` · `folderBlock` · `loadFolders` · `toggleFolder` · `placeInFolder`, 서명에 폴더) · `js/folders.js`(신규 — 이름 상자 · 폴더 메뉴 · 타일 메뉴 폴더 항목)
- `js/drag.js`(같은 절 끌기 · 폴더 위 놓기 · 폴더 순서) · `js/tiles.js`(폴더 항목 · 절 단위 위 / 아래) · `js/events.js` · `js/app.js` · `js/core/state.js` · `index.html` · `app.css` · `server.rs`(`folders.js`)
- 시험: `ux_literals`(있음 9)

## 설계 결정

- 폴더 안 타일에 대화 줄이 쓰던 절 표식(`data-section`)을 달아 끌기 · Alt + 화살표가 새 규칙 없이 "같은 절 · 같은 종류" 가 된다. 절 없는 타일의 한 칸 옮기기는 `:not([data-section])`.
- 상대 · 그룹 타일을 폴더 타일 위에 놓으면(`elementFromPoint` — 끄는 그림은 `pointer-events: none`) 넣기, 아니면 기존 자리 옮기기.
- 폴더 타일 단추 바탕은 투명(`.rail-btn.folder`) — 실 화면에서 UA 단추 바탕이 흰 네모로 보여 고침.
- "+ 폴더" 단추는 폴더가 없어도 보인다(결정 6 — 진입점). A7 "폴더를 쓰지 않으면 레일 그대로" 와의 차이는 이 단추 하나.

## 테스트 결과

- node 웹 시험 199 pass · `ux_literals` · `web_assets` · `css_tokens` ok
- 실 화면(실 DB 사본 · 상대 주소 · outbox 무력화한 따로 띄운 인스턴스, headless Chromium): + 폴더 · 메뉴로 넣기(p6) · 끌어 넣기(p3 · g16) · 폴더 안 Alt + ↓(p2 ↔ p1) · 접기(안 타일 사라짐) · 다시 열어도 접힘 · 작게 = 들여쓰기 · 크게 = 바탕 상자, 페이지 오류 0.

## 다음 단계

stage 3 — 문서 · 버전.
