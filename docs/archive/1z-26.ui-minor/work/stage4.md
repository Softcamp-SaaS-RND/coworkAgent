# stage4 — 문서 · 버전 · 실 화면

## 목표

plan "stage 4" — 1.4.12 · 사용자 가이드 · 매뉴얼 · README, 실 화면(E9 — 사용자 확인 전 자동 화면 점검), 회귀(E7 · E8).

## 산출 파일

- 버전 1.4.12 — `crates/{agent,app,core,net}/Cargo.toml` · `Cargo.lock` · `README.md`(1.4.12 줄)
- 사용자 가이드 [user-guide](../../../manual/user/user-guide.md)(레일 필터 · 폭 · 처음 흰색 · 줄 머리 · 세부정보 순서 · 북마크 / 요청 목록 · 글자색 · 해제 상대 삭제)
- 개발 매뉴얼 [an_core](../../../manual/dev/an_core.md) · [an_agent](../../../manual/dev/an_agent.md) · [an_app](../../../manual/dev/an_app.md) · [web-ui](../../../manual/dev/web-ui.md)
- advisor 지적 반영(커밋 `80551c9` 뒤):
  - `crates/agent/src/chat/lifecycle.rs` `forget_unpaired` — 지우기 전에 대화마다 `chat::leave`(대기 글 취소 · 기다리던 글 닫기) · 관람자(다른 상대)마다 `share::remove` + `ShareEnd` 보낼 행 · 깨우기.
    이전엔 core `delete_conversation` 만 불러 다른 상대에게 공유한 대화의 관람자 사본이 끝나지 않았다.
  - `crates/app/tests/ui_minor_api.rs` — `forget_unpaired_running_and_watchers`(실행 중 409 · 거절이면 그대로 · 관람자 `share_end` 1행) · 필터 연필 상자 꼴(같은 이름 + 색 PATCH = 200).
  - `web/js/logic/peer.js` `forgetAsk` — "{이름} 와의" → "{이름}와(과)의"(조사 띄어쓰기).

## 실 화면 자동 점검(사용자 E9 전)

디버그 빌드 + 임시 `COWORKAGENT_DATA_DIR`(시드: 페어링 상대 1 · 해제 상대 대화 1 · 보낸 / 받은 대화 · 요청 2 · 북마크 2 · 내 에이전트 1) + Edge headless(playwright-core). 31 항목:
개요 미리보기 · 목록 '삭제', 개요 목록 글자색, 사이드바 줄 머리(보낸 = 에이전트 타일 · 받은 = 내 에이전트 `peer-2` — 에이전트 응답 목록), 글자색, 보낸 대화 머리 사람 아이콘 없음 · 받은 대화 로봇,
머리 북마크 2 · 요청 2 목록 → `#c/1/m/1` 이동, 세부정보 진행 처음 접힘 · 요약 "응답 받음" · 펼치면 이 PC 실행 읽음, ⋯ 글자색 ▸ 색 2 → 제목 `tc-peer-1`,
필터 만들기 · filter 아이콘 · hover 연필 · 색 peer-4 저장, 레일 끌기 219px 그대로 저장 · 다시 열어도 219 · 700px 화면 가로 레일(높이 114) · ← = 72,
에이전트 저장 상태 줄 "에이전트 review을(를) 저장했습니다." · alert 0, 해제 상대 삭제 확인 1회 → 그 대화 없음 — 모두 PASS.
콘솔: 꺼진 상대 `GET /api/peers/1/agents` 502 5건(그때는 사이드바가 10초마다 다시 물었다 — 라운드 1 R1-2 로 고쳐 페이지 열 때 1회) 외 오류 0. 이후 라운드 1 · 2 수정 뒤 다시 돌린 결과는 [eval](../eval.md) '적대적 평가' 절.
다크 테마 · 폭 64 / 119 / 120 / 360 · 필터 끌기 등 E9 나머지는 사용자 확인.

## plan 과 다른 점

- 필터 연필 자리: 설계 5 "필터 타일 오른쪽" → 아이콘 왼쪽 위(작게 모양 = 아이콘 바깥 왼쪽) — 라운드 1 · 2 지적(배지 · 폭 손잡이 · 스크롤바와 겹침, 아이콘 덮음)으로.
- 사이드바 상대 에이전트 목록 다시 묻기: plan 위험 "꺼진 상대는 재시도 간격" → 처음 한 번 뒤로는 방금 통신한 상대만(라운드 1 R1-2). 상대가 다시 통신하면(`seen_at` 갱신 → `presence` online) 다음 그리기에서 다시 묻는다.

- `forget_unpaired` 가 관람자에게 `ShareEnd` 를 보낸다 — 설계 6 은 "보낼 행 없음"이었으나 그것은 해제 상대 앞 행을 말하며, 다른 상대(관람자) 사본이 영영 살아 있는 결함을 막으려 넣었다.

## 테스트 결과

- `cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root` → 실패 0
- clippy 경고 0 · 웹 `# pass 207` `# fail 0` · `check_code_tidy` PASS(126개 · 최대 925줄) · `check_crates` violations=0 · `check_readme` ok

## 다음 단계

gate 측정(eval) · 적대적 평가 라운드 1/2 · E9 실 화면(사용자).
