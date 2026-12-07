# stage1 — 떠 있는 상자 높이 제한 · 배포

## 목표

plan stage 1 — `.float` 화면 높이 안 · 넘치면 스크롤(E1 · E2 · E3 · E4), 그 뒤 병합 · 게시(E5).

## 산출 파일

- `crates/app/web/app.css` `.float`(`max-height: calc(100vh - 16px)` · `overflow-y: auto`) · `.float > * { flex-shrink: 0; }`
- `crates/app/tests/ux_literals.rs` — literal 2
- 사용자 가이드 1.6(필터로 옮기기 — 길면 메뉴 안 스크롤) · web-ui 매뉴얼 `js/core/float.js` 줄

## 재현 전 / 후

scratchpad `menu-check.mjs`(디버그 빌드 · 임시 데이터 폴더 · Edge headless 1400 × 500 · 필터 25개 · 상대 타일 우클릭 → "필터로 옮기기"):

- 전: `{"top":8,"bottom":935,"vh":500,"scrollH":925,"clientH":925,"oy":"visible","items":25,"lastInView":false,"fits":false}`
- 후: `{"top":8,"bottom":492,"vh":500,"scrollH":925,"clientH":482,"oy":"auto","items":25,"lastInView":true,"fits":true}` — 위 · 아래 8px, 맨 아래 "새 필터 …" 까지 스크롤로 닿음.
- 짧은 메뉴 · 머리 목록(1400 × 900): 대화 ⋯ 메뉴 높이 224 · 내용 222(스크롤 없음) · 항목 32px 그대로, 머리 요청 목록 `max-height` 540px(= 60vh 규칙 그대로 이김).

## 테스트 결과

- `cargo test -p coworkagent-app --test ux_literals --test css_tokens` — ok(3 · 5 passed)
- 전체 · 경고 · 웹 시험은 gate(E3 · E4) 측정.

## 적대적 평가 반영

- 라운드 1(지적 3 — `550dc65`): 좁은 화면 가로 레일 메뉴 아래로 열기 · 오른쪽 끝 자르기, `.picker` `max-width: 100%`, 펼침 메뉴 왼쪽 다시 자르기.
- 라운드 2(지적 3): `float.js` `placeFloat`(0 에 두고 재기 · `clientWidth` / `clientHeight` 기준) · `.float` 폭 · 높이 `calc(100% - 16px)` · `expandable` 이 `placeFloat` 로 다시 둠. 재리뷰 없음(상한).
- headless 재확인: 필터 25개 1400 × 500 `top 8 · bottom 492 · 맨 아래 닿음`, 600 × 500 가로 레일 메뉴 `r 592`, 대화 추가 360 · 420 가로 스크롤 없음, 오른쪽 끝 좁은 상자 뒤 넓은 상자 `w 398 · r 1392`.
  이 PC headless 는 겹치는 스크롤바라 페이지 · 상자 스크롤바 폭이 생기는 경우(리뷰어 측정)는 재현하지 못했다 — 코드는 그 폭을 빼는 기준으로 바꿈.

## 다음 단계

- 적대적 평가 → 종결 → squash push · release 빌드 · 서명(사용자) · 게시.
