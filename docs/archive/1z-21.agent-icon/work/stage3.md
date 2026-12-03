# stage3 — 웹 화면

## 목표

[plan](../plan.md) stage 3 — 에이전트 얼굴(설정 · 사이드바 · 검색 타일, 말풍선 아바타)에 동물 아이콘, 설정 상세 · 등록 폼 아이콘 고르기(A3 · A6).

## 산출 파일

- `crates/app/web/js/logic/agent.js` — `AGENT_ICONS` · `agentIconUrl` · `peerIconMap` · `msgAgentName` · `msgAgentIcon`, `agentPatch` 가 바꾼 `icon` 만 싣는다.
- `crates/app/web/js/core/widgets.js` — `agentTile(color, cls, icon)` · `agentFace(icon)`(세트 안 열쇠만 `<img>`, 밖은 로봇).
- `crates/app/web/js/core/state.js` · `rail.js` — `state.peerAgentIcons`(받지 못해도 지난 값 유지), 목록이 오면 열린 대화를 다시 읽어 서명이 바뀌면 그림.
- `crates/app/web/js/conv.js` — 말풍선 아바타 = 그 에이전트 아이콘(내 에이전트는 고른 색 바탕), `messagesSig` 에 아이콘, 상대 에이전트 글이 있는 대화는 목록을 한 번 묻는다.
- `crates/app/web/js/agents.js` · `search.js` · `sidebar.js` · `settings/agents.js` — 타일에 아이콘, 상대 에이전트 줄 · 검색은 받은 아이콘(기본 색), 설정 상세 '아이콘' 격자 · 등록 폼 '무작위' + 격자.
- `crates/app/web/index.html` — 등록 폼 `#agent_icons`. `crates/app/web/app.css` — 그림 크기 · 말풍선 바탕 색 · 고르기 격자.
- 시험: `crates/app/web/view.test.mjs`(`agent_icon` 4건), `crates/app/tests/ux_literals.rs`(바뀐 literal 4줄 · 새 literal 2줄).

## 설계 결정

- 말풍선 에이전트 이름 규칙 — 멘션 `m.agent` 가 먼저, 없으면 글 쪽(`m.mine`)과 대화 방향으로 `conv.agent`(받은 대화의 내 쪽 · 보낸 대화의 상대 쪽) 또는 `conv.relay_agent`(반대쪽 자동 왕복 에이전트) — 받은 쪽 자동 왕복은 `mark_relayed` 가 상대 에이전트 이름을 `relay_agent` 에 둔다(`crates/agent/src/chat/inbound.rs:216`).
- 상대 에이전트 줄 — 아이콘을 받았을 때만 타일, 모르면(이전 버전 상대) 지금처럼 점.
- 말풍선 아바타 색 클래스는 `.avatar` 뒤에 `.avatar.agent-av.{색}` 규칙으로 — `.peer-n` 기본 규칙이 `.avatar` 보다 앞에 있어 덮이므로.

## 테스트 결과

- `node --test --test-name-pattern=agent_icon crates/app/web/view.test.mjs` pass 4 · 전체 `crates/app/web/*.test.mjs` pass 185 fail 0.
- `W:\` 에서 clippy rc 0 · `check_code_tidy.py` PASS · `check_crates.py` violations=0 · ux_literals 5 passed · web_assets 4 passed.
- `cargo test --workspace --no-fail-fast`: 실패 2 — `an-core hardening existing_and_new_children_follow_root`(환경 — `%TEMP%` ACL 에 `CodexSandboxUsers` 상속 항목 [확인: `icacls %TEMP%`]), `an-agent capacity peer_run_cap_defers_overflow`(단독 재실행 8 passed — 간헐, masterPlan 후보 "시험 간헐 실패" 류 [추정]).
- 실 화면(격리 데이터 폴더 `COWORKAGENT_DATA_DIR` 의 디버그 빌드 + Edge 헤드리스 스크린샷): 설정 상세 아이콘 격자 · 등록 폼 무작위 + 격자 · 등록된 에이전트 줄 · 말풍선 아바타(고른 색 바탕 위 올빼미) 확인, 콘솔 오류 0.
  상대 PC 쪽(A6)은 두 PC 수동 gate E8.

## 다음 단계

stage 4 — 매뉴얼 · PRODUCT · 버전.
