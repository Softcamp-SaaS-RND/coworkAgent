# plan — 1z-27.float-scroll

의도 · 결정 정본은 [intent](intent.md)(승인 2026-12-07 — 위임, 결정 1 ~ 3). 유형 = 장애(재현 → 원인 → 그 원인만 고침). 버전 1.4.12 그대로 · DB 스키마 36 그대로.

## 목표

떠 있는 상자 `#float` 가 화면보다 길어도 화면 안에 들고 상자 안에서 스크롤되게 한다. 그 뒤 1.4.12 를 main 에 병합하고 정식 릴리스로 게시한다.

### 성공 기준(intent 사본)

- A1: 화면보다 긴 떠 있는 메뉴(필터 25개 · 높이 500px)가 화면 안(위 · 아래 8px 여백)에 들고, 상자 안 스크롤로 맨 아래 항목까지 누를 수 있다. 항목 높이는 줄지 않는다.
- A2: 짧은 메뉴 · 머리 북마크 / 요청 목록(60vh) · 다른 상자의 모양 · 위치는 그대로(회귀 없음 — 워크스페이스 시험 · 웹 시험 · 경고 0).
- A3: 1.4.12 가 main(origin) 에 병합되고 정식 릴리스(Windows exe, 회사 서명)로 게시된다.

## 실측(plan 작성 시 — 기준 `a543811`)

- 근본 원인: `crates/app/web/app.css:747` `.float { position: fixed; …; display: flex; flex-direction: column; }` — 높이 제한 · 스크롤 없음.
  `crates/app/web/js/core/float.js:22` `openFloat` 는 `top = max(8, min(top, innerHeight - h - 8))` 로 위만 맞추고, 상자가 화면보다 높으면 아래가 넘친다.
  `.float:has(.head-list-item) { max-height: 60vh; overflow-y: auto; }`(app.css:759)만 예외로 스크롤된다.
- 같은 결함 자리: 모든 `openFloat` 상자(타일 메뉴 · "필터로 옮기기 ▸" · 대화 ⋯ 메뉴의 펼침 '글자색 ▸' · 기록 삭제 ▸ — `js/conv-menu.js` `expandable` 도 위로만 올린다) — 한 규칙으로 함께 고친다.
- 재현(수정 전, scratchpad `menu-check.mjs` — 디버그 빌드 · 임시 데이터 폴더 · Edge headless 1400 × 500 · 필터 25개):
  `{"top":8,"bottom":935,"vh":500,"scrollH":925,"clientH":925,"oy":"visible","items":25,"lastInView":false,"fits":false}`

## 설계

- `app.css` `.float` 에 `max-height: calc(100vh - 16px); overflow-y: auto;` + `.float > * { flex-shrink: 0; }`(스크롤 대신 항목이 줄지 않게). 머리 목록 60vh 규칙은 더 좁으니 그대로 이긴다.
- 위치 계산은 그대로 — `openFloat` 의 `offsetHeight` 가 제한된 높이를 돌려주므로 위 8px · 아래 8px 안에 든다.

## Stage

1. **수정 · 시험 · 문서 · 배포** — CSS · ux_literals literal · 사용자 가이드 · web-ui 매뉴얼, 재현 스크립트로 전 / 후 확인, 그 뒤 squash push · release 빌드 · 서명(사용자) · 게시.

## 영향 범위 · 위험

- 모든 떠 있는 상자 — 짧은 상자는 높이 제한에 닿지 않아 그대로. 펼침 메뉴는 넘치면 스크롤바가 생긴다.
- `overflow-y: auto` 가 상자 밖으로 나가던 장식(초점 테두리 · 그림자)을 자를 수 있다 — 화면 사진으로 확인.

## 평가 항목

- [ ] E1: A1 상자 높이 제한 · 스크롤 · 항목 안 줄어듦 literal
  CHECK: cargo test -p coworkagent-app --test ux_literals --test css_tokens
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E2: A1 실 화면 재현 — 필터 25개 · 1400 × 500 에서 상자가 화면 안 · 맨 아래 항목에 닿음(수동 — headless 재현 스크립트 수정 후 출력)
  EVIDENCE: pending
- [ ] E3: A2 회귀 없음 — 워크스페이스 시험 전부(환경 의존 1건 제외)
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E4: A2 웹 시험 · 경고 0 · 코드 정리
  CHECK: node --test --test-reporter=tap "crates/app/web/*.test.mjs" && cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py
  EXPECT: PASS
  EVIDENCE: pending
- [ ] E5: A3 병합 · 게시 — origin/main 트리 = 종결 트리, 릴리스 v1.4.12 Latest · exe 서명 Valid(SOFTCAMP CO.,LTD.) · 파일 버전 1.4.12(수동)
  EVIDENCE: pending
