# stage5 — (개정 2) 첫 글 전 세션에서 폴더 보기

## 목표

E9 실 화면 확인 중 발견한 장애([장애 노트](../../../troubleshootings/2026-12-04-폴더보기-첫글전-거절.md)) — 세션 생성 뒤 첫 글 전에는 상대 PC 에 대화가 없어 폴더 보기가 `files_off` 로
거절되고 화면은 "허용하지 않았습니다" 라고 잘못 안내했다. intent 결정 23 · A11 · plan E13.

## 산출 파일

- `crates/net/src/proto.rs` — `Request::Files` · `FileRead` 에 `agent`(`serde(default)`) · `ids_ok` 길이 상한
- `crates/agent/src/chat/files.rs` — `inbound_folder(peer, uuid, asked)`(대화 있음 = 대화 에이전트 · 없음 = 요청 에이전트, 허용만), 거절 원인 info 로그, 보는 쪽이 `agent` 를 싣음
- `crates/agent/src/chat/inbound.rs` — 분기 인자
- 시험 `crates/agent/tests/agent_files.rs` — `session_before_first_message` · `session_conv_agent_wins_and_left_refused` · 기존 요청 리터럴에 `agent`
- 문서 — 매뉴얼 an_agent · an_net, 장애 노트 조치

## 설계 결정

- 대화가 있으면 요청한 이름은 무시하고 대화의 에이전트를 따른다(다른 에이전트로 바꿔 부르기 막음). 보낸 대화 · 공유 사본 · 닫힌 대화는 그대로 거절, 나간 · 지운 대화는 `handle` 의 `left`.
- 대화가 없는 uuid(다른 상대 대화 uuid 포함)는 요청한 에이전트로 — 페어링한 상대가 글 한 줄로 얻을 수 있는 범위와 같다(결정 23 이유).
- 폴더 보기 요청은 상대 PC 에 대화를 만들지 않는다(시험으로 단정).

## 테스트 결과

- 재현(수정 전): 세션 생성 → `conv_files` = `files_off`, 첫 글 뒤 = 정상 — 임시 시험 관측.
- `cargo test -p an-agent --test agent_files` → `ok. 9 passed`
- 워크스페이스 실패 0(환경 실패 1개 건너뜀) · clippy 통과 · tidy PASS · node 198 pass

## 다음 단계

gate 재측정(E13 포함) → 릴리스 빌드 다시 실행 → 사용자 E9(두 PC).

## 개정 3 · 4 (같은 날 사용자 지시 — 작은 변경)

- 트레이 메뉴 순서 열기 · 종료 · 매뉴얼(`crates/app/src/tray.rs` — E14).
- 세부정보 '요청' = 그 대화의 요청 전부(옛 최근 3건 + 더보기 — `js/logic/request.js` `detailReqs`, `detail.js`), 파일 보기 팝업 아래 간격(`app.css` `.viewer` `padding-bottom`) — E15.
- 관측(실 DB 사본 · 이웃 주소 · outbox 무력화한 따로 띄운 인스턴스, headless Chromium): 대화 8(요청 7) 수정 전 3 + 더보기 → 수정 뒤 7 · 대화 9(요청 3) 3, 팝업 아래 끝과 본문 아래 끝 사이 13px(손잡이 자리 — headless 는 겹치는 스크롤바를 그리지 않아 겹침 자체는 사용자 확인).
