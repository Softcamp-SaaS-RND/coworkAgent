# report — 1z-21.agent-icon

종결: 2026-12-03 · 브랜치 `tskimS/Agent아이콘-추가`(Orca worktree) — 버전 1.4.6 · DB 스키마 31.

## 결과

에이전트마다 동물 아이콘(Kenney Animal Pack Remastered `PNG/Round` 30종 · CC0)을 두고, 그 에이전트를 가리키는 얼굴(설정 · 등록된 에이전트 · 사이드바 · 검색 타일, 대화 말풍선 아바타)에
보인다. 있던 에이전트는 스키마 31 에서 겹치지 않게 무작위로, 새 에이전트는 등록 때 무작위(또는 고른 것)로 정해지고 설정 상세에서 바꾼다. 아이콘 열쇠는 피어 에이전트 목록 답으로
상대 PC 에도 보낸다(이전 버전과 호환 · 받는 쪽이 세트 밖을 거름). 아이콘 색(6색)은 바탕 색으로 남는다.

- stage 1 — 에셋 30 + 라이선스 · `agents.icon`(스키마 31 · `pick_icon` · `set_icon`) · 등록 · PATCH `icon` · `/agent-icons/`(토큰 없이 · 1년 캐시).
- stage 2 — `Response::Agents.icons`(빈 배열은 싣지 않음) · `clean_remote_icons` · `/api/peers/{id}/agents` = `{names, icons}`.
- stage 3 — `agentTile` · `agentFace` · `msgAgentIcon` · 설정 상세 아이콘 격자 · 등록 폼 "무작위" + 격자.
- stage 4 — 매뉴얼(사용자 가이드 · an_core · an_app · an_net · web-ui) · PRODUCT · README · 1.4.6.
- 평가 — check_gates 10/11 충족 + E8 ABANDON(D28 — 19 인수), 측정 커밋 `bb3c677`(라운드 2 수정 · 상한 뒤 자체 점검 수정 뒤). Codex 라운드 1/2 지적 2 → 고침(`81e69b8`), 라운드 2/2 지적 2 → 고침(`a841780`, 상한 — 재리뷰 없음). 미조치 지적 2(E8 두 PC · E10 건너뛴 시험 — 조건 대기).

| 성공 기준 | 판정 | 근거 |
|---|---|---|
| A1 스키마 31 뒤 있던 에이전트마다 세트 안 아이콘 | 충족 | E1(12개 겹침 없음 · 30개 다 쓴 뒤 한 바퀴) |
| A2 설정에서 바꾸면 저장 · 다시 읽어도 남음 · 밖 400 | 충족 | E2 |
| A3 말풍선 · 설정 · 사이드바 · 검색 타일이 그 아이콘 | 충족(이 PC) | E7 · 리뷰 R1-1 · R2-1 수정 · 격리 실행 스크린샷(stage3 · eval R2) — 두 PC 는 E8(19 인수) |
| A4 실행 파일 하나에 에셋 · 외부 파일 없이 보임 | 충족 | E3(30 + 라이선스 · 토큰 없이 PNG · 표 밖 401) |
| A5 아이콘 변경이 실행 · 세션 · 세대에 닿지 않음 | 충족 | E4 · E2(PATCH 뒤 `uid` 같음) |
| A6 상대 PC 에 내 아이콘 · 이전 버전 · 모름 = 로봇 | 충족(자동) | E5 · E6(두 노드) · E7 · 리뷰 R1-2 · R2-2 수정(다시 묻기) — 실 두 PC 는 E8(19 인수) |

- 편차 · 한계:
  - 매 stage 사용자 검증을 건너뜀 — 사용자 "의견 수용. 개발 진행." 뒤 stage 1 ~ 4 를 멈추지 않고 진행(stage 별 검증은 시험 · 격리 실행 스크린샷으로 대신).
  - E8(두 PC 실화면)은 D28 로 ABANDON — 19 인수 TC 로 넘김(원장 조건 대기). 라운드 2 수정 · 상한 뒤 자체 점검 수정(받아 둔 이름 목록 유지)은 재리뷰 없이 literal · node 시험만.
  - 브랜치 = Orca worktree 브랜치(PROJECT.md `task/NN-이름` 과 다름 — 사용자 "의견 수용").
  - E10 CHECK 보정 — `an-core hardening existing_and_new_children_follow_root` 건너뜀(`%TEMP%` 상속 ACL `CodexSandboxUsers` — 이 PC 환경, `icacls %TEMP%`). 그 시험은 이 Task 가 손대지 않음.
  - 리포 경로의 한글 때문에 `coworkagent-app` 빌드의 RC.EXE 가 실패 — `subst W:` 로 빌드 · 측정(gate CHECK cwd 만 W:\ 로 옮긴 래퍼). 원인은 `crates/app/build.rs` 의 아이콘 절대 경로(이 Task 밖).
  - 상대 아이콘은 앱을 다시 켜면 그 상대 목록을 다시 받을 때까지 로봇(DB 에 남기지 않음 — plan 가정), 상대가 바꾼 아이콘은 최대 60초 뒤 반영, 공유 사본 말풍선은 로봇.
  - 상대 에이전트의 바탕 색은 기본 색(색은 보내지 않음 — D21 그대로).
  - `capacity` `peer_run_cap_defers_overflow` 전체 실행 1회 실패 · 단독 통과(간헐 — 기존 후보 "시험 간헐 실패" 류).
  - 리뷰 라운드 1 첫 시도는 Codex 훅 확인 화면에서 준비 안 됨(리뷰 미실시), 라운드 2 는 요청문이 제출되지 않아 사용자가 제출.

## 사용자 결정 필요

> **2026-12-03 사용자 결정 — 로컬 종결**(push 없음). report-2 · 3 은 답 없음.

- report-1 — 종결(masterPlan 환류: D21 개정 — 아이콘 열쇠는 상대 PC 에 보냄 · 개정 기록 · 오버플로 종결 목록, state 이관 · archive 이동) 승인.
- report-2 — main 반영(squash push) · 1.4.6 릴리스(서명 · gh release) 여부.
- report-3 — `crates/app/build.rs` 한글 경로 RC.EXE 실패를 별도 Task 로 고칠지(후보 등록 여부) — 우회는 [tech 노트](../../tech/windows-non-ascii-path-rc.md).
