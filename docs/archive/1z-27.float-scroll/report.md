# report — 1z-27.float-scroll

종결: 2026-12-07 · 브랜치 `tskimS/dev-coworkAgent` — 버전 1.4.12(게시 v1.4.12, Windows) · DB 스키마 36(이 Task 변경 없음).

## 결과

1z-25-Q1(원장 `#1z-25 C-R2-2` — 떠 있는 메뉴 높이 제한 없음)을 고치고 1.4.12 를 main 에 병합 · 게시했다 — masterPlan D42 개정(떠 있는 메뉴 자리).

- stage 1 — `.float` 폭 · 높이 = 보이는 칸 − 16px, 넘치면 상자 안 스크롤 · 항목 안 줄어듦, 자리 = `placeFloat`(0 에 두고 제 크기로 잰 뒤 페이지 스크롤바 뺀 칸 안 8px), 좁은 화면 가로 레일 메뉴는 아래로, `.picker` 가로 스크롤바 없음, 펼침 메뉴 다시 두기 — [stage1](work/stage1.md).
- 적대적 평가 라운드 1/2 · 2/2(Antigravity) 지적 6건 모두 사실 · 반영 — [eval](eval.md).
- 배포 — squash `32d6cc2` → 사용자 지시 레일 조정 amend `38173fb`(origin/main), 사용자 서명본으로 `v1.4.12` Latest 게시, 실제 배포처 `update` 시험 2건 통과.

| 성공 기준 | 판정 | 근거 |
|---|---|---|
| A1 긴 메뉴 화면 안 · 스크롤 | 충족 | E1 · E2 |
| A2 회귀 없음 | 충족 | E3 · E4 |
| A3 병합 · 게시 | 충족(Windows 만) | E5 |

- 편차 · 한계:
  - intent 제외 "위치 계산 로직 변경" 을 평가 지적 반영으로 넘어섬(`placeFloat` · 가로 레일 아래로) — 지적이 사실이라 고침.
  - Task 밖 사용자 지시 레일 조정 3건(둥근 판 · 간격 · 레일 메뉴 레일 밖)이 같은 릴리스에 들어감 — E1 ~ E4 는 그 뒤 커밋에서 재측정.
  - 라운드 2 수정은 재리뷰 없음 · 공간을 차지하는 스크롤바 조건은 이 PC 에서 재현 못 함. 실 화면 확인 기록 없음.
  - origin/main 에 올렸던 `3f7b3d2` 를 사용자 지시("--amend")로 강제 push(`--force-with-lease`) 해 `38173fb` 로 바꿈 — 백업 브랜치 `backup/pre-amend-1207-rail`.
  - macOS 자산 없이 게시 — macOS 는 1.4.11 그대로(자산이 없으면 건너뛰기만 함, `update.rs`).

## 사용자 결정 필요

- macOS 1.4.12 자산(`coworkAgent-macos` · `.sig` · `.zip`)을 Mac 에서 만들어 v1.4.12 에 더할지.
