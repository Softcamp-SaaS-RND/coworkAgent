# report — 1z-28.ui-themes

종결: 2026-12-14 · 브랜치 `tskimS/dev-coworkAgent` — 버전 1.4.13 · DB 스키마 36(이 Task 변경 없음).

## 결과

라이트 테마 선택 시 검정(`#18181B`)으로 고정되어 있던 좌측 레일 메뉴를 주변 테마와 조화로운 밝은 톤으로 개선하고, coworkAgent 디자인 시스템(Graphite · WCAG AA 4.5:1)에 맞는 추천 화면 테마 3종(`paper` · `slate` · `sage`)을 추가했다 — masterPlan D26 · S4 보강.

- stage 1 — `an_core::run_opts::THEMES` 5종 확장 · `notify.rs` 동적 오류 문구 · `js/logic/settings.js` `THEMES`/`resolveTheme` · `shell.js` `applyTheme` · `index.html` `<select id="ui_theme">` 5종 옵션 · `ux_api` 5종 영속/400 테스트 · 4개 크레이트 버전 `1.4.13` — [stage1](work/stage1.md).
- stage 2 — `app.css` 레일 전용 토큰 4종(`--rail-surface` · `--rail-active` · `--rail-border` · `--rail-outline`) 분리, 라이트 레일 밝은 톤(`#EAEBEF` + 넓은 화면 1px 테두리) 개선, 다크 테마 기존 외형 보존, `paper` · `slate` · `sage` 전체 디자인 토큰 및 `[data-theme]` 블록 추가, `ux_literals.rs` 5종 432쌍 WCAG 대비 검증 및 `view.test.mjs` 테스트 추가 — [stage2](work/stage2.md).
- 적대적 평가 라운드 1/2 · 2/2(Codex `gpt-6.1-sol` · `high`) — 라운드 1 지적 1건(`paper` · `slate` · `sage`의 `'나'` 타일 `--rail-2` 흑연 기본 색 보존 위반 + E5 검증 보강)을 회귀 테스트 RED → 수정 → GREEN으로 반영 후 라운드 2 `approve`(지적 0건) — [eval](eval.md).

| 성공 기준 | 판정 | 근거 |
|---|---|---|
| A1 라이트 레일 밝은 톤 · 가독성 · 테두리 | 충족 | E1 · E3 · E4 · E5 · E8 |
| A2 5종 테마 선택 · 저장 · 재접속 복원 · 일관 적용 | 충족 | E1 · E2 · E4 · E6 · E8 |
| A3 5종 테마 전수 WCAG 4.5:1(카드 테두리 3:1) · `:root` 규약 | 충족 | E1 · E3 |
| A4 다크 외형 · 기본 `light` · 레일 폭 · `'나'` 타일 흑연 · 회귀 없음 | 충족 | E1 · E2 · E4 · E5 · E7 |

- 편차 · 한계:
  - `plan.md` E5 `CHECK`에 라운드 1 리뷰 지적 반영으로 `paper` · `slate` · `sage`의 `--*-rail-2: #27272A;` 검증을 보강했다(`EXPECT`는 무변경).
  - macOS 실 화면 확인은 Windows 개발 환경 제약(D25)으로 이 PC에서 미실시(CSS 표준 토큰 및 `color-scheme` 기반이라 macOS 브라우저에서도 동일하게 동작).
  - 미해소 TODO 목록(프로젝트 전역): [masterPlan.md](../../masterPlan.md) D14 TODO 1건(S8 Task 착수 시 결정 예정, 이 Task 범위 밖).
  - 이번 Task는 로컬 구현 · 검증 · 문서 종결까지 완료했으며 `origin/main` push · GitHub 릴리스 게시는 미실시.

## 사용자 결정 필요

- `origin/main` squash push 및 v1.4.13 릴리스 게시 진행 여부.
