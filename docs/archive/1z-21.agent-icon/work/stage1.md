# stage1 — 데이터 · API · 자산

## 목표

[plan](../plan.md) stage 1 — 에셋 30개 저장, 에이전트 아이콘 열(스키마 31 · 무작위 배정), 등록 · PATCH API `icon`, 실행 파일 정적 경로 `/agent-icons/`(A1 · A2 · A4 · A5).

## 산출 파일

- `crates/app/web/agent-icons/` — Kenney Animal Pack Remastered `PNG/Round` 30개(이름 그대로) + `License.txt`(CC0 원문).
- `crates/core/src/agents.rs` — `ICONS` · `Agent.icon` · `pick_icon` · `set_icon`, `add_with` 가 무작위 아이콘.
- `crates/core/src/db.rs` — 스키마 31.
- `crates/app/src/chat_api/agent.rs` — `NewAgent.icon` · `AgentPatch.icon`(밖 400) · `agent_json.icon`.
- `crates/app/src/server.rs` — `AGENT_ICONS` 표 · `/agent-icons/{file}` · `is_public`.
- 시험: `crates/core/tests/paths.rs`(`schema31_agent_icon` · `agent_icon_keeps_uid` · 스키마 번호 31), `crates/app/tests/chat_api.rs`(`agent_icon_api`),
  `web_assets.rs`(`agent_icons_match_keys_and_files`), `web_auth.rs`(`agent_icons_public_and_cached`), `crates/agent/tests/*.rs` 6개(`Agent` 리터럴 `icon`).

## 설계 결정

- 무작위 = SQLite `random()`(새 의존 없음). `pick_icon` 은 가장 적게 쓰인 열쇠들 가운데 하나 — 마이그레이션 · 새 등록이 같은 함수(결정 3 · 4).
- 등록 때 `icon` 을 주면 `add_with` 뒤 `set_icon`(`add_with` 인자 불변 — 호출자 5곳 그대로).
- 라이선스 파일도 글꼴처럼 같은 표로 공개(`text/plain`).

## 테스트 결과

- `W:\` 에서 `cargo test -p an-core --test paths` 24 passed · `cargo test -p coworkagent-app --test chat_api --test web_assets --test web_auth agent_icon` 1 · 1 · 1 passed.
- `cargo test --workspace --no-fail-fast`: 실패 1 — `an-core --test hardening` `existing_and_new_children_follow_root`
  (임시 폴더 파일 ACL 에 `CodexSandboxUsers (RX)` 항목 — 이 PC 의 Codex 샌드박스 환경, 이번 변경과 무관 [추론: 손대지 않은 파일 · ACL 단정]). 나머지 전부 통과.
- `cargo clippy --workspace --all-targets -- -D warnings` rc 0 · `python tools/check_code_tidy.py` PASS.
- 환경: 한글 경로에서 RC.EXE 실패 → `subst W:` 로 빌드.

## 다음 단계

stage 2 — 피어 프로토콜 `Agents.icons`.
