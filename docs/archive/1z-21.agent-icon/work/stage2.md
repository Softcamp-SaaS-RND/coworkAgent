# stage2 — 피어 프로토콜

## 목표

[plan](../plan.md) stage 2 — 에이전트 목록 답(`Response::Agents`)에 이름별 아이콘 열쇠, 받는 쪽 거르기, 로컬 API `/api/peers/{id}/agents` 의 `icons`(A6).

## 산출 파일

- `crates/net/src/proto.rs` — `Response::Agents.icons`(`serde(default, skip_serializing_if = "Vec::is_empty")`) + 시험 `agents_icons_wire_compat`.
- `crates/core/src/agents.rs` — `clean_remote_icons`(길이 불일치 → 전부 빈, 세트 밖 → 그 칸 빈).
- `crates/agent/src/chat/inbound.rs` — 답에 `icons`. `crates/agent/src/chat/send.rs` — `remote_agents` → `(이름들, 거른 열쇠들)`.
- `crates/app/src/chat_api/agent.rs` — `/api/peers/{id}/agents` = `{names, icons}`(`names` 그대로).
- 시험: `crates/core/tests/paths.rs`(`agents_icons_valid_kept` · `agents_icons_unknown_key_blank` · `agents_icons_length_mismatch_blank`), `crates/agent/tests/roundtrip.rs`(`remote_agent_icons` · 기존 조회 `.0`), `crates/app/tests/chat_api.rs`(목록 조회 `icons[0]` 세트 안).

## 설계 결정

- 거르기는 Rust 받는 자리(`remote_agents`) 한 곳 — 웹은 거른 값만 본다(URL · 클래스에 닿기 전).
- 빈 아이콘 배열은 싣지 않는다 — 이전 버전과 바이트까지 같은 꼴.

## 테스트 결과

- `W:\` 에서 `cargo test --workspace --no-fail-fast agents_icons_` rc 0 — an-core paths 3 passed · an-net lib 1 passed.
- `cargo test -p an-agent --test roundtrip` 18 passed(`remote_agent_icons` 포함) · `cargo test -p coworkagent-app --test chat_api` 13 passed.
- 링크 중 PDB 쓰기 오류(LNK1201) 1회 — 다시 돌리니 통과(병렬 빌드 경합 [추정]).

## 다음 단계

stage 3 — 웹 화면(타일 · 말풍선 · 고르기).
