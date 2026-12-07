# stage5 — 개정 1 · 2 · 3(E9 피드백 · 라운딩 · 메모)

## 목표

plan 설계 5 · 6 — intent 결정 13 ~ 18(E10 · E11). E9 실 화면 피드백 4건 + 라운딩 + 세부정보 메모.

## 산출 파일

- 결정 13 저장 느낌: `crates/app/web/js/core/dom.js` `saveQuiet` · `flashSaved` · `js/settings/agents.js` · `js/settings/conn.js`(`agent_save` · `peer_save`), `js/logic/agent.js` `agentSavedText` 삭제, `js/folders.js` 필터 만들기 문구 삭제
- 결정 14 건물 아이콘: `app.css` `.ico-building` · `js/rail.js` · `js/folders.js` · `index.html`
- 결정 15 머리 목록 닫힘: `js/core/float.js` `closeHeadList` · `js/detail.js` `data-head-list` · `js/app.js`(해시 이동 · 바깥 누름)
- 결정 16 개요 칩: `js/logic/conv.js` `kindTagOf` · `js/core/widgets.js` `kindTag` · `js/home.js`(목록 · 미리보기) · `app.css` `.kind-tag`
- 결정 17 라운딩: `app.css` 토큰 6 · 10 · 14 · `.rail-btn` · 넓은 화면 둥근 판
- 결정 18 메모: `crates/core/src/db.rs`(스키마 36) · `crates/core/src/chat/conversation.rs` `memo` / `set_memo` · `crates/core/src/run_opts.rs` `clean_memo` · `crates/app/src/chat_api/{mod,conversation}.rs` `GET` / `PUT …/memo` · `index.html` · `js/detail.js` `renderMemo` · `app.css` `.detail-memo`
- 시험: `crates/core/tests/{ui_minor,paths}.rs` · `crates/app/tests/{ui_minor_api,ux_literals}.rs` · `crates/app/web/{minor,view}.test.mjs`
- 문서: [user-guide](../../../manual/user/user-guide.md) · [web-ui](../../../manual/dev/web-ui.md) · [an_core](../../../manual/dev/an_core.md) · [an_app](../../../manual/dev/an_app.md) · README 1.4.12 줄

## 실 화면 자동 점검

디버그 빌드 + 임시 데이터 폴더 + Edge headless, 17 항목 모두 PASS: 개요 목록 · 미리보기 칩('요청' · '응답'), 사이드바 둥근 판 14px, 필터 건물 아이콘,
요청 목록 → 레일 누름 · 내비 누름 · 해시 이동 때 닫힘, 메모 맨 위 · 1초 뒤 저장 · 다른 대화 빈 칸 · 옮기면 바로 저장 · 돌아오면 그 대화 메모,
에이전트 저장 단추 "저장됨" → 1.5초 뒤 "저장" · 상태 줄 빈 칸, 창 · 페이지 오류 0. 다크 테마 개요 미리보기 · 대화 화면 화면 사진으로 칩 · 둥근 판 확인.
advisor 지적 뒤 다시: 옮기고 300ms 안에 앞 대화 메모 저장됨(1초 타이머와 구분), 세부정보 닫힘 · 작게 모양 · 레일 끌기(손잡이 186 ~ 192 · 레일 189 · 사이드바 197) · 700px 가로 레일(판 여백 · 둥글기 0) 화면 사진, `#main` 모서리 확대 — 자식 배경이 모서리 밖으로 나오지 않아 `overflow: hidden` 은 넣지 않음(떠 있는 `.mention-box` · `.tip` 이 잘리지 않게).
연결 상대 저장(`peer_save`) · 저장 실패 경로는 자동 점검 없음 — E9 사용자 확인.

## 개정 4(결정 19)

개요 칩 '요청' · '응답' → '보냄'(arrow-up) · '받음'(arrow-down): `js/logic/conv.js` `kindTagOf` · `minor.test.mjs` · 문서. 색 · 자리 그대로.

## plan 과 다른 점

- 개요 칩이 옛 아이콘 칩(`kindChip(c, "home-kind" | "pv-kind")`)을 바꿈 — 같은 자리에 아이콘 + 글자. 옛 `.pv-kind` · `.home-kind` CSS 삭제.
- 메모 API 를 `PATCH /api/conversations/{id}` 에 넣지 않고 `GET` / `PUT …/memo` 로 따로 둠 — 목록 · 표시 응답(`marks`)에 메모를 싣지 않기 위해.
- intent 결정 17 문구 "레일 타일 · 얼굴 4 → 10px" 의 '얼굴' = 레일 타일 안 그림(`.tile-shape` 은 `border-radius: inherit`)으로 읽어 고쳐 적음 — 그 밖 24 ~ 36px 얼굴 · 아바타(`.avatar` · `.row-tile` · `.pa` · `.pm-av`)는 작음 6px(10px 이면 거의 원). E9 에서 사용자 확인.
- 메모 저장은 대화마다 `SendLatest`(다른 대화 값이 대기 값을 밀어내지 않게), 실패하면 보낸 값 표시를 되돌려 다음 떠남 · 입력 멈춤에 다시 보냄. 창 닫기(`beforeunload`) 저장은 보통 fetch 라 보장되지 않는다 — 입력 뒤 1초 안에 창을 닫으면 잃을 수 있음(한계).
- 적대적 평가는 2/2 상한을 이미 썼다 — 개정분 재리뷰 없음(사용자 지시 시에만).
